<p align="center">
  <img src="app/assets/logo-full.png" alt="OpenBlade" width="420">
</p>

<h1 align="center">OpenBlade-Synapse</h1>

<p align="center">
  A Razer Synapse–style configurator for Razer mice on Linux, built on top of <a href="https://openrazer.github.io/">OpenRazer</a>.<br>
  DPI, polling rate, profiles, button remapping and macros – in a neon UI, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.1.0"><b>Download</b></a> ·
  <a href="#two-variants">Two variants</a> ·
  <a href="#install">Install</a> ·
  <a href="#troubleshooting">Troubleshooting</a> ·
  <a href="#build-from-source">Build from source</a> ·
  <a href="#how-it-works">How it works</a>
</p>

![OpenBlade-Synapse](docs/screenshots/main.png)

> **Unofficial.** OpenBlade-Synapse is not affiliated with, endorsed by or a product of Razer Inc.
> “Razer”, “Synapse” and product names are trademarks of Razer Inc.

## Two variants

| | **OpenRazer** – this branch (`main`) | **USB HID** – branch [`usb-hid`](https://github.com/rLTplay3r/OpenBlade-Synapse/tree/usb-hid) |
|---|---|---|
| Talks to the mouse | through the OpenRazer driver and daemon | directly over USB HID (`/dev/hidraw`) |
| Kernel module | `razermouse` (built with DKMS) | none |
| Secure Boot | the module must be signed (MOK key) | nothing to sign |
| Anti-cheat (EAC) | games that reject self-enrolled MOK keys may refuse to run | works – no self-enrolled MOK key |
| Setup | OpenRazer packages + `plugdev` group + reboot | one udev rule |
| Download | [v0.1.0 – OpenRazer](https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.1.0) | [v0.2.0 – USB HID](https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.2.0-usb-hid) |

Both have the same window, profiles, button remapping and macros. **Use one of them, not both.**
If you use Secure Boot or play games with Easy Anti-Cheat, the **USB HID** variant is the easier choice – see its
[README](https://github.com/rLTplay3r/OpenBlade-Synapse/tree/usb-hid#install).

## Features

| | |
|---|---|
| **All OpenRazer mice** | 86 models / 113 USB variants – every mouse [OpenRazer supports](https://openrazer.github.io/#devices). Product images, max DPI and settable polling rates come from OpenRazer. |
| **Polling rate** | Exactly the rates your mouse supports (125 – 8000 Hz). |
| **Sensitivity stages** | The model's **factory DPI stages**, researched per model from official Razer sources (master guides, razer.com, Razer support). Click to switch; the DPI button under the mouse keeps working. |
| **Custom sensitivity** | One free DPI value (100 – max DPI) instead of the stages, with a slider or typed in. |
| **Profiles** | *Default* (factory settings) + your own profiles; switch from the window or the tray. Reset a profile or everything to factory values. |
| **Programmable buttons** | Right / middle / back / forward → another mouse button, a key or shortcut, a macro, DPI up/down/cycle, next profile, scroll up/down, or disabled. |
| **Macros** | Record from the keyboard (with delays), insert and edit steps, play once / while held / toggle, import & export (JSON). |
| **Tray** | Profile, DPI stage / custom sensitivity and polling rate right from the system tray. |
| **9 languages** | English, Slovenčina, Čeština, Polski, Deutsch, Español, Русский, 中文, 日本語 – switch live in Settings. |
| **Lightweight** | Native Rust. When the window is closed only a small service stays running (~8 MB RAM, 0 % CPU idle). |

<p align="center">
  <img src="docs/screenshots/performance.png" width="49%" alt="Profiles and button mapping">
  <img src="docs/screenshots/button-assign.png" width="49%" alt="Assign a function to a button">
</p>
<p align="center">
  <img src="docs/screenshots/macros.png" width="70%" alt="Macro editor">
</p>

## Install

### 1. OpenRazer + dependencies (copy & paste for your distribution)

One block per distribution. It installs the **OpenRazer** driver and daemon and the **Qt 6 / Qt Quick** libraries the
window needs, `fuse3` (to start the AppImage), allows button remapping (access to `/dev/uinput` for the logged-in user – the same rule Steam and
KDE Connect use) and adds you to the `plugdev` group. OpenRazer commands are taken from
[openrazer.github.io](https://openrazer.github.io/#download). **Reboot afterwards** (driver, group and rule take effect).

> **Before you start:** update your system and reboot (`sudo dnf upgrade`, `sudo apt update && sudo apt full-upgrade`,
> `sudo pacman -Syu`, `sudo zypper dup`) – the driver is built for the running kernel.
> If your PC uses **Secure Boot** (most new laptops do), read [Secure Boot](#secure-boot) first.

<details open>
<summary><b>Fedora / Nobara</b> (41 and newer)</summary>

```bash
sudo dnf install -y kernel-devel qt6-qtdeclarative fuse3 && \
sudo dnf config-manager addrepo --from-repofile=https://openrazer.github.io/hardware:razer.repo && \
sudo dnf install -y openrazer-meta && \
echo 'KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"' | sudo tee /etc/udev/rules.d/70-openblade-uinput.rules >/dev/null && \
sudo gpasswd -a $USER plugdev
```
With **Secure Boot** enabled, run [`install-openrazer.sh`](install-openrazer.sh) first – it also enrolls the module
signing key – and then this block (see [Secure Boot](#secure-boot)).
</details>

<details>
<summary><b>Arch Linux / Manjaro / EndeavourOS</b></summary>

```bash
sudo pacman -S --needed linux-headers openrazer-daemon qt6-declarative fuse3 && \
echo 'KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"' | sudo tee /etc/udev/rules.d/70-openblade-uinput.rules >/dev/null && \
sudo gpasswd -a $USER plugdev
```
Use the headers package matching your kernel (`linux-lts-headers`, `linux-zen-headers`, …).
</details>

<details>
<summary><b>Ubuntu / Kubuntu / Linux Mint / Pop!_OS / Zorin / elementary</b></summary>

```bash
sudo add-apt-repository -y ppa:openrazer/stable && sudo apt update && \
sudo apt install -y openrazer-meta fuse3 && \
echo 'KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"' | sudo tee /etc/udev/rules.d/70-openblade-uinput.rules >/dev/null && \
sudo gpasswd -a $USER plugdev
```
Ubuntu **25.04 and newer** – also the Qt libraries for the prebuilt folder:
```bash
sudo apt install -y qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-dialogs \
  qml6-module-qtquick-effects qml6-module-qtquick-shapes qml6-module-qtquick-layouts qml6-module-qtquick-window \
  qml6-module-qtquick-templates qml6-module-qtqml-workerscript
```
Ubuntu **22.04 / 24.04** and the distributions based on them (Linux Mint 21/22, Pop!_OS 22.04/24.04, Zorin 17,
elementary 7/8) ship Qt 6.2 / 6.4, which is too old for the prebuilt folder (Qt ≥ 6.6 is needed).
Use the [AppImage](#appimage) there – it brings its own Qt, so the Qt packages are not needed.
</details>

<details>
<summary><b>Debian</b> (13 “trixie” and newer)</summary>

```bash
sudo apt install -y openrazer-meta fuse3 qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-dialogs \
  qml6-module-qtquick-effects qml6-module-qtquick-shapes qml6-module-qtquick-layouts qml6-module-qtquick-window \
  qml6-module-qtquick-templates qml6-module-qtqml-workerscript && \
echo 'KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"' | sudo tee /etc/udev/rules.d/70-openblade-uinput.rules >/dev/null && \
sudo gpasswd -a $USER plugdev
```
Debian 12 has Qt 6.4 – use the [AppImage](#appimage).
</details>

<details>
<summary><b>openSUSE Tumbleweed</b></summary>

```bash
sudo zypper addrepo https://download.opensuse.org/repositories/hardware:razer/openSUSE_Tumbleweed/hardware:razer.repo && \
sudo zypper refresh && sudo zypper install openrazer-meta qt6-declarative-imports fuse3 && \
sudo systemctl enable --now dkms.service && \
echo 'KERNEL=="uinput", SUBSYSTEM=="misc", TAG+="uaccess", OPTIONS+="static_node=uinput"' | sudo tee /etc/udev/rules.d/70-openblade-uinput.rules >/dev/null && \
sudo gpasswd -a $USER plugdev
```
</details>

<details>
<summary>Other distributions</summary>

Install OpenRazer as described on [openrazer.github.io](https://openrazer.github.io/#download)
(Gentoo, NixOS, Solus, Void, Alpine, …) plus your distribution's Qt 6 Qt Quick (QML) packages, version 6.6 or newer
(or use the [AppImage](#appimage)). For button remapping add the `uinput` rule from the blocks above.
On NixOS the group is `openrazer` instead of `plugdev`.
</details>

### 2. OpenBlade-Synapse

<a id="appimage"></a>
#### AppImage (recommended)

A single file that brings its own Qt 6.11, so it also runs on older distributions (glibc ≥ 2.35: Ubuntu 22.04+,
Linux Mint 21+, Pop!_OS 22.04+, Debian 12+, …).

1. Download `OpenBlade-Synapse-<version>-x86_64.AppImage` from the [**v0.1.0 release**](https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.1.0).
2. Make it executable: right-click → *Properties* → *Executable*, or `chmod +x OpenBlade-Synapse-*.AppImage`.
3. Double-click it. On its first start it adds itself to the application menu.

If nothing happens on double-click, start it from a terminal (`./OpenBlade-Synapse-*.AppImage`) to see the error –
usually “No suitable fusermount binary found”, which means `fuse3` is missing (it is part of the commands in step 1).

To remove it, delete the file (and `~/.local/share/applications/openblade-synapse.desktop`).

#### Classic download (folder)

If you prefer a plain folder, the same release also has `OpenBlade-Synapse-<version>-linux-x86_64.tar.gz`:

1. Download it from the [**v0.1.0 release**](https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.1.0) and extract it anywhere (e.g. `~/Applications`).
2. Run `install.sh` in the extracted folder once – it adds **OpenBlade-Synapse** to your application menu
   (no root needed; the program stays in that folder). Or just double-click `OpenBlade-Synapse`.

`uninstall.sh` removes the menu and autostart entries; delete the folder to remove the program.
The folder uses the system's Qt: it needs glibc ≥ 2.39 and **Qt ≥ 6.6** with Qt Quick (the Qt packages from step 1).
It is built and tested with Qt 6.11 on Fedora 45 / KDE Plasma; on older distributions use the AppImage.

Either way, settings live in `~/.config/openblade-synapse/`. The tray icon uses StatusNotifierItem (works out of the box
on KDE; on GNOME you need the AppIndicator extension).

## Troubleshooting

### Secure Boot

With Secure Boot on, Linux only loads signed kernel modules. The OpenRazer driver is built on your PC, so it has to be
signed with your own key, and that key has to be enrolled **once** in a blue screen after a reboot. If this step is
missed, the app says *“Mouse is not connected”* even though everything is installed.

Check whether it applies to you:
```bash
mokutil --sb-state          # "SecureBoot enabled"  -> continue below
lsmod | grep razermouse     # no output             -> the driver is not loaded
```

**Ubuntu, Linux Mint, Pop!_OS, Zorin, elementary, Debian** – during the installation a text screen
*“Configuring Secure Boot”* asks you to choose a password (8–16 characters, write it down). If you missed it, run:
```bash
sudo update-secureboot-policy --enroll-key            # Ubuntu-based
sudo mokutil --import /var/lib/dkms/mok.pub           # Debian (and if the line above does not exist)
```

**Fedora / Nobara** – run [`install-openrazer.sh`](install-openrazer.sh); it asks you to choose the password.
On **openSUSE** use `sudo mokutil --import /var/lib/dkms/mok.pub` as well.

**Then reboot. A blue screen “Perform MOK management” appears – press a key quickly** (it waits only ~10 s), then:
**Enroll MOK → Continue → Yes →** type the password **→ Reboot**. That's it – it is needed only once.

**Arch and others without a signing setup:** sign the module yourself (see the
[ArchWiki](https://wiki.archlinux.org/title/Unified_Extensible_Firmware_Interface/Secure_Boot)), or turn
Secure Boot off in your PC's UEFI/BIOS settings.

### The mouse is not found

1. Did you reboot after step 1? (Driver, group and rule only take effect after a reboot.)
2. `lsmod | grep razermouse` prints nothing → the driver is not loaded: see [Secure Boot](#secure-boot); on Fedora/Arch also
   make sure the system was updated before the installation, then reinstall the OpenRazer packages and reboot.
3. `groups` does not list `plugdev` → run `sudo gpasswd -a $USER plugdev` and reboot.
4. The app says *“The OpenRazer daemon is not available”* → `systemctl --user enable --now openrazer-daemon`.
5. Is your mouse in the [list of supported devices](https://openrazer.github.io/#devices)?

### Other problems

| Problem | Fix |
|---|---|
| Nothing happens when I double-click the AppImage | Start it from a terminal (`./OpenBlade-Synapse-*.AppImage`) to see the error. “No suitable fusermount binary found” → install `fuse3` (it is in the commands of step 1). |
| No tray icon on GNOME | Install the AppIndicator extension (Fedora: `sudo dnf install gnome-shell-extension-appindicator`, then log out and in and enable it in *Extensions*). Ubuntu has it already. |
| Button remapping / macros do not work, the app reports no access to `/dev/uinput` | Run the `uinput` line from your block in step 1 and reboot. |

## Build from source

You need Rust, a C++ compiler and the Qt 6 development files (the window uses [CXX-Qt](https://github.com/KDAB/cxx-qt)).

| Distribution | Packages |
|---|---|
| Fedora | `sudo dnf install gcc-c++ qt6-qtbase-devel qt6-qtdeclarative-devel` (or run [`install-rust-deps.sh`](install-rust-deps.sh)) |
| Arch | `sudo pacman -S base-devel qt6-base qt6-declarative` |
| Debian / Ubuntu | `sudo apt install build-essential qt6-base-dev qt6-declarative-dev` |
| Rust | [rustup.rs](https://rustup.rs) |

```bash
git clone https://github.com/rLTplay3r/OpenBlade-Synapse.git
cd OpenBlade-Synapse
./build.sh             # -> dist/OpenBlade-Synapse/ (self-contained folder)
./build.sh --install   # ... and add it to the application menu
```

Tests: `cd rust && cargo test`.

To build the **AppImage** yourself you need **podman** or **docker**; the build runs in an Ubuntu 22.04 container
([`packaging/appimage/`](packaging/appimage)), the first run downloads the build environment (a few GB):
```bash
packaging/appimage/make-appimage.sh   # -> dist/OpenBlade-Synapse-v<version>-x86_64.AppImage
```

## How it works

```
 ┌──────────────────────────────┐  Unix socket   ┌───────────────────────────────────────┐
 │ openblade-synapse-gui        │  (JSON lines)  │ OpenBlade-Synapse  (daemon, no Qt)    │
 │ Rust + Qt Quick (CXX-Qt)     │ ◄────────────► │ profiles · tray (StatusNotifierItem)  │
 │ app/qml – the UI             │                │ button remapping + macros             │
 │ runs only while it is open   │                │ always running, ~8 MB                 │
 └──────────────────────────────┘                └──────────────┬────────────────────────┘
                                                                │ D-Bus (org.razer)
                                                 ┌──────────────▼────────────────────────┐
                                                 │ OpenRazer daemon + kernel driver      │
                                                 └───────────────────────────────────────┘
```

- **`OpenBlade-Synapse`** is what you start. It is a single instance: starting it again just opens the window.
  It owns the settings, talks to the OpenRazer daemon over D-Bus and shows the tray icon.
- **`openblade-synapse-gui`** is the window. Closing it ends the process – nothing of the UI stays in memory.
- **Button remapping:** only when the active profile changes a button, the daemon grabs the mouse (`EVIOCGRAB`) and
  forwards every event through a virtual mouse (`/dev/uinput`) with the same name, so your desktop's pointer settings
  still apply. With no remapped buttons the mouse is never grabbed. The left button cannot be remapped (so you never
  lose clicking). The DPI button under the mouse is handled by the mouse firmware.
- **Mouse database** (`app/devices/`): `openrazer_mice.json` is generated from OpenRazer
  ([`tools/extract_openrazer_mice.py`](tools/extract_openrazer_mice.py)); `factory.json` holds factory DPI stages and
  defaults with their sources (built from [`tools/research/`](tools/research) by
  [`tools/build_factory.py`](tools/build_factory.py)). Where Razer never published a model's stages, the stages the
  mouse reports are used; an undocumented default stage is shown with “?”.
- Product images are downloaded on first use from Razer's CDN (the same URLs OpenRazer uses) and cached in
  `~/.cache/openblade-synapse`.

### Repository layout

| Path | |
|---|---|
| `rust/obcore` | shared code: key names, mouse database, translations |
| `rust/daemon` | `OpenBlade-Synapse` – the service |
| `rust/gui` | `openblade-synapse-gui` – the window (Rust + Qt) |
| `app/qml`, `app/qml-rust` | the QML UI and its binding to the daemon |
| `app/i18n` | translations (one JSON per language, English is the fallback) |
| `app/devices`, `app/assets` | mouse database, images, fonts |
| `packaging/` | `install.sh` / `uninstall.sh` of the release folder, the AppImage recipe |
| `tools/` | maintenance scripts for the mouse database and artwork (Python) |

## Known limitations

- Only mice for now (no keyboards, headsets or mouse mats).
- Button callout positions are exact for the DeathAdder V3; other mice use a generic layout.
- Naga side keypads are not remappable (only left / right / middle / back / forward).
- Higher polling rates that need a separately sold HyperPolling dongle are only offered where OpenRazer can set them.
- Tested on Fedora 45, KDE Plasma (Wayland) with a Razer DeathAdder V3; other mice are supported through OpenRazer but
  not tested on real hardware by the authors.

## Credits

- [OpenRazer](https://openrazer.github.io/) – the driver and daemon that make this possible.
- [CXX-Qt](https://github.com/KDAB/cxx-qt), [zbus](https://github.com/dbus2/zbus), [ksni](https://github.com/iovxw/ksni).
- Fonts: [Saira Semi Condensed](https://fonts.google.com/specimen/Saira+Semi+Condensed) and
  [Roboto Condensed](https://fonts.google.com/specimen/Roboto+Condensed) (SIL Open Font License).

## License

[MIT](LICENSE) · 2026 · LT ([rLTplay3r](https://github.com/rLTplay3r)) & Claude
