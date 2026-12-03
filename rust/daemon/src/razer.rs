//! Razer mice directly over hidraw – no OpenRazer driver or daemon, no kernel module.
//!
//! Razer mice are configured with 90-byte HID feature reports on their control interface (the one whose report
//! descriptor declares a 90-byte vendor feature report). Layout of a report:
//!   [0] status  [1] transaction id  [2..4] remaining packets  [4] protocol  [5] data size
//!   [6] command class  [7] command id  [8..88] arguments  [88] XOR of bytes 2..88  [89] reserved
//! The host sends it with HIDIOCSFEATURE and reads the answer with HIDIOCGFEATURE; status 0x02 = success.
//! Access to /dev/hidraw* is granted to the logged-in user by a udev rule (TAG+="uaccess", see README).
//! Commands are only ever sent to the control interface of a mouse from the model database – other interfaces
//! (keyboard/macro endpoints) reset the device when they get feature requests they do not understand.

use std::collections::HashMap;
use std::fs::{self, File, OpenOptions};
use std::io;
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::thread::sleep;
use std::time::Duration;

pub const MIN_DPI: u32 = 100;
pub const MAX_STAGES: usize = 5;

const RAZER_VID: u32 = 0x1532;
const REPORT_LEN: usize = 90;
/// Transaction ids used by Razer mice (newer models 0x1F, older 0xFF, a few 0x3F).
const TRANSACTION_IDS: [u8; 3] = [0x1F, 0xFF, 0x3F];
const VARSTORE: u8 = 0x01;
/// HyperPolling (0x00/0x40) argument per rate; models up to 1000 Hz use the older 0x00/0x05 command.
const POLL_V2: [(u32, u8); 7] = [(8000, 0x01), (4000, 0x02), (2000, 0x04), (1000, 0x08), (500, 0x10), (250, 0x20), (125, 0x40)];
const POLL_V1: [(u32, u8); 3] = [(1000, 0x01), (500, 0x02), (125, 0x08)];

#[derive(Clone, Debug, Default)]
pub struct DeviceInfo {
    pub serial: String,
    pub name: String,
    pub firmware: String,
    pub image: String,
    pub pid: Option<u32>,
    pub supported: bool,
}

#[derive(Clone, Debug, Default)]
pub struct HwState {
    pub poll_rate: Option<u32>,
    pub supported_poll_rates: Vec<u32>,
    pub max_dpi: Option<u32>,
    pub dpi: Option<u32>,
    pub stages: Vec<u32>,
    pub active_stage: Option<usize>,
}

#[derive(Clone, Copy, PartialEq)]
enum PollCmd {
    V1,
    V2,
}

struct Dev {
    pid: u32,
    product: String,
    /// /dev/hidrawN of the control interface, if the device has one
    control: Option<PathBuf>,
    tid: Option<u8>,
    poll: Option<PollCmd>,
}

pub struct Razer {
    /// key ("<pid>-<usb port path>", used as the device id) -> device
    devs: HashMap<String, Dev>,
    /// hidraw nodes seen by the last scan – to notice plugging / unplugging
    seen: Vec<String>,
    pub error: String,
}

// ---------------------------------------------------------------------------------------------- low level

const fn ioc(dir: u64, nr: u64, size: u64) -> u64 {
    (dir << 30) | (size << 16) | ((b'H' as u64) << 8) | nr
}
const HIDIOCSFEATURE: u64 = ioc(3, 0x06, (REPORT_LEN + 1) as u64);
const HIDIOCGFEATURE: u64 = ioc(3, 0x07, (REPORT_LEN + 1) as u64);

fn packet(tid: u8, class: u8, id: u8, size: u8, args: &[u8]) -> [u8; REPORT_LEN] {
    let mut r = [0u8; REPORT_LEN];
    r[1] = tid;
    r[5] = size;
    r[6] = class;
    r[7] = id;
    r[8..8 + args.len()].copy_from_slice(args);
    r[88] = r[2..88].iter().fold(0, |a, b| a ^ b);
    r
}

/// Send one command and return the 80 argument bytes of the answer.
fn transfer(file: &File, tid: u8, class: u8, id: u8, size: u8, args: &[u8]) -> io::Result<[u8; 80]> {
    let fd = file.as_raw_fd();
    let mut out = [0u8; REPORT_LEN + 1]; // [0] = report id 0
    out[1..].copy_from_slice(&packet(tid, class, id, size, args));
    if unsafe { libc::ioctl(fd, HIDIOCSFEATURE as _, out.as_mut_ptr()) } < 0 {
        return Err(io::Error::last_os_error());
    }
    for _ in 0..10 {
        sleep(Duration::from_millis(8));
        let mut inp = [0u8; REPORT_LEN + 1];
        if unsafe { libc::ioctl(fd, HIDIOCGFEATURE as _, inp.as_mut_ptr()) } < 0 {
            return Err(io::Error::last_os_error());
        }
        let r = &inp[1..];
        match r[0] {
            0x01 => continue, // busy
            0x02 if r[6] == class && r[7] == id => {
                let mut a = [0u8; 80];
                a.copy_from_slice(&r[8..88]);
                return Ok(a);
            }
            0x02 => continue, // answer to an older request
            0x05 => return Err(io::Error::new(io::ErrorKind::Unsupported, "command not supported")),
            s => return Err(io::Error::other(format!("mouse answered status {s:#04x}"))),
        }
    }
    Err(io::Error::new(io::ErrorKind::TimedOut, "mouse did not answer"))
}

fn read_trim(p: &Path) -> String {
    fs::read_to_string(p).map(|s| s.trim().to_string()).unwrap_or_default()
}

/// Does this report descriptor declare the 90-byte vendor feature report of the Razer protocol?
fn has_control_report(desc: &[u8]) -> bool {
    desc.windows(2).enumerate().any(|(i, w)| {
        // Report Count (90) – 1-byte or 2-byte form – followed shortly by a Feature item
        let after = match w {
            [0x95, 0x5a] => i + 2,
            [0x96, 0x5a] if desc.get(i + 2) == Some(&0) => i + 3,
            _ => return false,
        };
        desc.iter().skip(after).take(4).any(|b| b & 0xfc == 0xb0)
    })
}

impl Razer {
    pub fn new() -> Self {
        Razer { devs: HashMap::new(), seen: vec![], error: String::new() }
    }

    fn hidraw_nodes() -> Vec<String> {
        let mut v: Vec<String> = fs::read_dir("/sys/class/hidraw")
            .map(|d| d.flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect())
            .unwrap_or_default();
        v.sort();
        v
    }

    /// A hidraw node appeared or disappeared since the last scan (mouse plugged in, unplugged or re-enumerated).
    pub fn changed(&self) -> bool {
        Self::hidraw_nodes() != self.seen
    }

    /// Ids of all Razer USB devices; sets `error` when a mouse is present but cannot be opened.
    pub fn scan(&mut self, t: impl Fn(&str) -> String) -> Vec<String> {
        self.seen = Self::hidraw_nodes();
        let mut found: HashMap<String, Dev> = HashMap::new();
        let mut order: Vec<String> = vec![];
        for node in &self.seen {
            let sys = Path::new("/sys/class/hidraw").join(node).join("device");
            let uevent = read_trim(&sys.join("uevent"));
            // HID_ID=0003:00001532:000000B2  (bus 3 = USB)
            let Some(id) = uevent.lines().find_map(|l| l.strip_prefix("HID_ID=")) else { continue };
            let parts: Vec<u32> = id.split(':').filter_map(|p| u32::from_str_radix(p, 16).ok()).collect();
            let [bus, vid, pid] = parts[..] else { continue };
            if bus != 3 || vid != RAZER_VID {
                continue;
            }
            // .../usb5/5-2/5-2:1.0/0003:1532:00B2.0008  ->  interface dir "5-2:1.0", USB device dir ".../5-2"
            let Ok(hid) = fs::canonicalize(&sys) else { continue };
            let Some(usb) = hid.parent().and_then(|p| p.parent()) else { continue };
            let port = usb.file_name().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
            let key = format!("{pid:04x}-{port}");
            let dev = found.entry(key.clone()).or_insert_with(|| {
                order.push(key.clone());
                let product = read_trim(&usb.join("product"));
                // keep what we learned about the protocol while the device stays plugged in
                let old = self.devs.get(&key);
                Dev { pid, product, control: None, tid: old.and_then(|o| o.tid), poll: old.and_then(|o| o.poll) }
            });
            if dev.control.is_none() && has_control_report(&fs::read(sys.join("report_descriptor")).unwrap_or_default()) {
                dev.control = Some(Path::new("/dev").join(node));
            }
        }
        self.error.clear();
        for d in found.values() {
            if let Some(c) = &d.control {
                if let Err(e) = OpenOptions::new().read(true).write(true).open(c) {
                    let hint = if e.kind() == io::ErrorKind::PermissionDenied {
                        " – the udev rule for Razer devices is missing (README, step 1)".to_string()
                    } else {
                        String::new()
                    };
                    self.error = t(&format!("{}: {e}{hint}", c.display()));
                }
            }
        }
        self.devs = found;
        order
    }

    fn open(&self, key: &str) -> io::Result<(&Dev, File)> {
        let dev = self.devs.get(key).ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "device not found"))?;
        let node = dev.control.as_ref().ok_or_else(|| io::Error::new(io::ErrorKind::Unsupported, "no control interface"))?;
        let f = OpenOptions::new().read(true).write(true).open(node)?;
        Ok((dev, f))
    }

    /// Run a command, finding the transaction id the device answers to on first use.
    fn cmd(&mut self, key: &str, class: u8, id: u8, size: u8, args: &[u8]) -> io::Result<[u8; 80]> {
        let (dev, f) = self.open(key)?;
        if let Some(tid) = dev.tid {
            return transfer(&f, tid, class, id, size, args);
        }
        let mut last = io::Error::new(io::ErrorKind::TimedOut, "mouse did not answer");
        for tid in TRANSACTION_IDS {
            // firmware version: harmless and answered by every Razer mouse
            match transfer(&f, tid, 0x00, 0x81, 0x02, &[]) {
                Ok(_) => {
                    if let Some(d) = self.devs.get_mut(key) {
                        d.tid = Some(tid);
                    }
                    return transfer(&f, tid, class, id, size, args);
                }
                Err(e) => last = e,
            }
        }
        Err(last)
    }

    fn poll_cmd(&mut self, key: &str) -> Option<PollCmd> {
        if let Some(p) = self.devs.get(key).and_then(|d| d.poll) {
            return Some(p);
        }
        let p = if self.cmd(key, 0x00, 0xC0, 0x01, &[]).is_ok() {
            PollCmd::V2
        } else if self.cmd(key, 0x00, 0x85, 0x01, &[]).is_ok() {
            PollCmd::V1
        } else {
            return None;
        };
        if let Some(d) = self.devs.get_mut(key) {
            d.poll = Some(p);
        }
        Some(p)
    }

    pub fn describe(&mut self, key: &str, is_mouse_pid: impl Fn(u32) -> bool) -> DeviceInfo {
        let Some(dev) = self.devs.get(key) else { return DeviceInfo { serial: key.into(), ..Default::default() } };
        let mut name = if dev.product.is_empty() { "Razer device".to_string() } else { dev.product.clone() };
        if !name.starts_with("Razer") {
            name = format!("Razer {name}");
        }
        let mouse = is_mouse_pid(dev.pid);
        let mut info = DeviceInfo {
            serial: key.into(),
            name,
            pid: Some(dev.pid),
            // keyboards, headsets, ... are listed but never sent a command
            supported: mouse && dev.control.is_some(),
            ..Default::default()
        };
        if info.supported {
            if let Ok(a) = self.cmd(key, 0x00, 0x81, 0x02, &[]) {
                info.firmware = format!("v{}.{}", a[0], a[1]);
            }
        }
        info
    }

    pub fn read_state(&mut self, key: &str) -> HwState {
        let mut st = HwState::default();
        if !self.devs.get(key).is_some_and(|d| d.control.is_some()) {
            return st;
        }
        st.poll_rate = match self.poll_cmd(key) {
            Some(PollCmd::V2) => self.cmd(key, 0x00, 0xC0, 0x01, &[]).ok()
                .and_then(|a| POLL_V2.iter().find(|(_, v)| *v == a[1]).map(|(hz, _)| *hz)),
            Some(PollCmd::V1) => self.cmd(key, 0x00, 0x85, 0x01, &[]).ok()
                .and_then(|a| POLL_V1.iter().find(|(_, v)| *v == a[0]).map(|(hz, _)| *hz)),
            None => None,
        };
        st.supported_poll_rates = match self.devs.get(key).and_then(|d| d.poll) {
            Some(PollCmd::V2) => POLL_V2.iter().map(|(hz, _)| *hz).collect(),
            _ => POLL_V1.iter().map(|(hz, _)| *hz).collect(),
        };
        st.supported_poll_rates.sort_unstable();
        if let Ok(a) = self.cmd(key, 0x04, 0x85, 0x07, &[VARSTORE]) {
            st.dpi = Some(u16::from_be_bytes([a[1], a[2]]) as u32);
        }
        if let Ok(a) = self.cmd(key, 0x04, 0x86, 0x26, &[VARSTORE]) {
            // [varstore, active (1-based), count, then per stage: id, x hi, x lo, y hi, y lo, 0, 0]
            let count = (a[2] as usize).min(MAX_STAGES);
            st.stages = (0..count).map(|i| u16::from_be_bytes([a[4 + i * 7], a[5 + i * 7]]) as u32).collect();
            if count > 0 {
                st.active_stage = Some((a[1] as usize).saturating_sub(1).min(count - 1));
            }
        }
        st
    }

    pub fn set_poll_rate(&mut self, key: &str, hz: u32) -> io::Result<()> {
        let unsupported = || io::Error::new(io::ErrorKind::Unsupported, format!("{hz} Hz not supported"));
        match self.poll_cmd(key) {
            Some(PollCmd::V2) => {
                let v = POLL_V2.iter().find(|(h, _)| *h == hz).ok_or_else(unsupported)?.1;
                // argument 0x01 = the stored rate (otherwise the next DPI-stage write restores the old one),
                // 0x00 = the rate in use right now
                let stored = self.cmd(key, 0x00, 0x40, 0x02, &[0x01, v]);
                let current = self.cmd(key, 0x00, 0x40, 0x02, &[0x00, v]);
                if stored.is_err() {
                    current?;
                }
            }
            Some(PollCmd::V1) => {
                let v = POLL_V1.iter().find(|(h, _)| *h == hz).ok_or_else(unsupported)?.1;
                self.cmd(key, 0x00, 0x05, 0x01, &[v])?;
            }
            None => return Err(unsupported()),
        }
        Ok(())
    }

    pub fn set_dpi(&mut self, key: &str, dpi: u32) -> io::Result<()> {
        let [hi, lo] = (dpi.min(u16::MAX as u32) as u16).to_be_bytes();
        self.cmd(key, 0x04, 0x05, 0x07, &[VARSTORE, hi, lo, hi, lo, 0, 0]).map(|_| ())
    }

    pub fn set_stages(&mut self, key: &str, stages: &[u32], active: usize) -> io::Result<()> {
        let stages = &stages[..stages.len().min(MAX_STAGES)];
        if stages.is_empty() {
            return Ok(());
        }
        let mut args = vec![VARSTORE, (active.min(stages.len() - 1) + 1) as u8, stages.len() as u8];
        for (i, s) in stages.iter().enumerate() {
            let [hi, lo] = ((*s).min(u16::MAX as u32) as u16).to_be_bytes();
            args.extend_from_slice(&[(i + 1) as u8, hi, lo, hi, lo, 0, 0]);
        }
        self.cmd(key, 0x04, 0x06, 0x26, &args).map(|_| ())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn deathadder_v3_descriptors() {
        // interface 0 (mouse + control) and interface 2 (keyboard) of a DeathAdder V3
        let control = [0x06, 0x00, 0xff, 0x09, 0x02, 0x15, 0x00, 0x25, 0x01, 0x75, 0x08, 0x95, 0x5a, 0xb1, 0x01, 0xc0];
        let keyboard = [0x05, 0x01, 0x09, 0x06, 0xa1, 0x01, 0x75, 0x08, 0x95, 0x06, 0x81, 0x00, 0x91, 0x02, 0xc0];
        assert!(has_control_report(&control));
        assert!(!has_control_report(&keyboard));
    }

    #[test]
    fn packet_crc() {
        let p = packet(0x1F, 0x04, 0x85, 0x07, &[0x01]);
        assert_eq!(p[88], 0x07 ^ 0x04 ^ 0x85 ^ 0x01);
    }
}
