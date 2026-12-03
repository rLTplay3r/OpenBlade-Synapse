<p align="center">
  <img src="app/assets/logo-full.png" alt="OpenBlade" width="420">
</p>

<h1 align="center">OpenBlade-Synapse</h1>

<p align="center">
  A Razer Synapse–style configurator for Razer mice on Linux. Talks to the mouse directly – no driver, no kernel module.<br>
  DPI, polling rate, profiles, button remapping and macros – in a neon UI, written in Rust.
</p>

<p align="center">
  <a href="https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.2.0-usb-hid"><b>Download</b></a> ·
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

| | **USB HID** – this branch (`usb-hid`) | **OpenRazer** – branch [`main`](https://github.com/rLTplay3r/OpenBlade-Synapse/tree/main) |
|---|---|---|
| Talks to the mouse | directly over USB HID (`/dev/hidraw`) | through the OpenRazer driver and daemon |
| Kernel module | none | `razermouse` (built with DKMS) |
| Secure Boot | nothing to sign | the module must be signed (MOK key) |
| Anti-cheat (EAC) | works – no self-enrolled MOK key | games that reject self-enrolled MOK keys may refuse to run |
| Setup | one udev rule | OpenRazer packages + `plugdev` group + reboot |
| Download | [v0.2.0 – USB HID](https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.2.0-usb-hid) | [v0.1.0 – OpenRazer](https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.1.0) |

Both have the same window, profiles, button remapping and macros. **Use one of them, not both** – if OpenRazer is
installed, its driver also talks to the mouse.

## Features

| | |
|---|---|
| **No driver** | Settings go straight to the mouse over USB HID (`/dev/hidraw`) and are stored in the mouse. No kernel module, nothing to sign for Secure Boot, no conflict with anti-cheat (EAC). |
| **86 mouse models** | 113 USB variants – every mouse in [OpenRazer's device list](https://openrazer.github.io/#devices). Product images, max DPI and settable polling rates come from that list. |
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

### 1. Dependencies + mouse access (copy & paste for your distribution)

No driver is needed: OpenBlade-Synapse talks to the mouse directly over USB HID (`/dev/hidraw`), so nothing is built
for your kernel, there is no kernel module to sign for **Secure Boot**, and it works next to anti-cheat systems that
refuse self-enrolled MOK keys (EAC). One block per distribution. It installs the **Qt 6 / Qt Quick** libraries the
window needs and `fuse3` (to start the AppImage), and adds one udev rule,
[`70-openblade-synapse.rules`](app/devices/70-openblade-synapse.rules), that gives the logged-in user access to
**Razer mice only** (settings over hidraw, button remapping over input/uinput – the same kind of rule Steam uses for
controllers). Unplug and replug the mouse afterwards (or reboot).

<details open>
<summary><b>Fedora / Nobara</b> (41 and newer)</summary>

```bash
sudo dnf install -y qt6-qtdeclarative fuse3 && \
sudo curl -fsSL -o /etc/udev/rules.d/70-openblade-synapse.rules https://raw.githubusercontent.com/rLTplay3r/OpenBlade-Synapse/main/app/devices/70-openblade-synapse.rules && \
sudo udevadm control --reload && sudo udevadm trigger
```
</details>

<details>
<summary><b>Arch Linux / Manjaro / EndeavourOS</b></summary>

```bash
sudo pacman -S --needed qt6-declarative fuse3 && \
sudo curl -fsSL -o /etc/udev/rules.d/70-openblade-synapse.rules https://raw.githubusercontent.com/rLTplay3r/OpenBlade-Synapse/main/app/devices/70-openblade-synapse.rules && \
sudo udevadm control --reload && sudo udevadm trigger
```
</details>

<details>
<summary><b>Ubuntu / Kubuntu / Linux Mint / Pop!_OS / Zorin / elementary</b></summary>

```bash
sudo apt install -y fuse3 curl && \
sudo curl -fsSL -o /etc/udev/rules.d/70-openblade-synapse.rules https://raw.githubusercontent.com/rLTplay3r/OpenBlade-Synapse/main/app/devices/70-openblade-synapse.rules && \
sudo udevadm control --reload && sudo udevadm trigger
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
sudo apt install -y fuse3 curl qml6-module-qtquick qml6-module-qtquick-controls qml6-module-qtquick-dialogs \
  qml6-module-qtquick-effects qml6-module-qtquick-shapes qml6-module-qtquick-layouts qml6-module-qtquick-window \
  qml6-module-qtquick-templates qml6-module-qtqml-workerscript && \
sudo curl -fsSL -o /etc/udev/rules.d/70-openblade-synapse.rules https://raw.githubusercontent.com/rLTplay3r/OpenBlade-Synapse/main/app/devices/70-openblade-synapse.rules && \
sudo udevadm control --reload && sudo udevadm trigger
```
Debian 12 has Qt 6.4 – use the [AppImage](#appimage).
</details>

<details>
<summary><b>openSUSE Tumbleweed</b></summary>

```bash
sudo zypper install qt6-declarative-imports fuse3 && \
sudo curl -fsSL -o /etc/udev/rules.d/70-openblade-synapse.rules https://raw.githubusercontent.com/rLTplay3r/OpenBlade-Synapse/main/app/devices/70-openblade-synapse.rules && \
sudo udevadm control --reload && sudo udevadm trigger
```
</details>

<details>
<summary>Other distributions</summary>

Install your distribution's Qt 6 Qt Quick (QML) packages, version 6.6 or newer (or use the [AppImage](#appimage)),
and copy [`70-openblade-synapse.rules`](app/devices/70-openblade-synapse.rules) to `/etc/udev/rules.d/`
(it is also inside the release folder, in `devices/`). On NixOS add its lines to `services.udev.extraRules`.
</details>

> **Coming from OpenRazer?** It is no longer needed. If you keep it installed, its driver and daemon also talk to the
> mouse – remove it (`openrazer-meta` / `openrazer-daemon`) to avoid the two fighting over the settings.

### 2. OpenBlade-Synapse

<a id="appimage"></a>
#### AppImage (recommended)

A single file that brings its own Qt 6.11, so it also runs on older distributions (glibc ≥ 2.35: Ubuntu 22.04+,
Linux Mint 21+, Pop!_OS 22.04+, Debian 12+, …).

1. Download `OpenBlade-Synapse-<version>-usb-hid-x86_64.AppImage` from the [**USB HID release**](https://github.com/rLTplay3r/OpenBlade-Synapse/releases/tag/v0.2.0-usb-hid).
2. Make it executable: right-click → *Properties* → *Executable*, or `chmod +x OpenBlade-Synapse-*.AppImage`.
3. Double-click it. On its first start it adds itself to the application menu.

If nothing happens on double-click, start it from a terminal (`./OpenBlade-Synapse-*.AppImage`) to see the error –
usually “No suitable fusermount binary found”, which means `fuse3` is missing (it is part of the commands in step 1).

To remove it, delete the file (and `~/.local/share/applications/openblade-synapse.desktop`).

#### Folder build

The USB HID variant is released as an AppImage only. For a plain folder that uses your system's Qt, build it from
source (`./build.sh --install`, see [Build from source](#build-from-source)); it needs glibc ≥ 2.39 and
**Qt ≥ 6.6** with Qt Quick (the Qt packages from step 1).

Either way, settings live in `~/.config/openblade-synapse/`. The tray icon uses StatusNotifierItem (works out of the box
on KDE; on GNOME you need the AppIndicator extension).

## Troubleshooting

### The mouse is not found

1. Did you add the udev rule from step 1 and replug the mouse? Check with
   `getfacl /dev/hidraw* 2>/dev/null | grep -B3 "user:$USER"` – the mouse's hidraw devices must list your user.
2. *Settings → Mouse access* shows *“Cannot access the mouse: … permission denied”* → the rule is missing or the mouse
   was not replugged after adding it.
3. Is your mouse in the [list of supported devices](https://openrazer.github.io/#devices)? The mouse database comes
   from OpenRazer's device list.

### Other problems

| Problem | Fix |
|---|---|
| Nothing happens when I double-click the AppImage | Start it from a terminal (`./OpenBlade-Synapse-*.AppImage`) to see the error. “No suitable fusermount binary found” → install `fuse3` (it is in the commands of step 1). |
| No tray icon on GNOME | Install the AppIndicator extension (Fedora: `sudo dnf install gnome-shell-extension-appindicator`, then log out and in and enable it in *Extensions*). Ubuntu has it already. |
| Button remapping / macros do not work, the app reports no access to `/dev/uinput` or `/dev/input/event…` | Add the udev rule from step 1, then replug the mouse (for `/dev/uinput` reboot). |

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
packaging/appimage/make-appimage.sh   # -> dist/OpenBlade-Synapse-v<version>-usb-hid-x86_64.AppImage
```

## How it works

```
 ┌──────────────────────────────┐  Unix socket   ┌───────────────────────────────────────┐
 │ openblade-synapse-gui        │  (JSON lines)  │ OpenBlade-Synapse  (daemon, no Qt)    │
 │ Rust + Qt Quick (CXX-Qt)     │ ◄────────────► │ profiles · tray (StatusNotifierItem)  │
 │ app/qml – the UI             │                │ button remapping + macros             │
 │ runs only while it is open   │                │ always running, ~8 MB                 │
 └──────────────────────────────┘                └──────────────┬────────────────────────┘
                                                                │ HID feature reports (/dev/hidraw)
                                                 ┌──────────────▼────────────────────────┐
                                                 │ the mouse (settings stored on board)  │
                                                 └───────────────────────────────────────┘
```

- **`OpenBlade-Synapse`** is what you start. It is a single instance: starting it again just opens the window.
  It owns the settings, talks to the mouse and shows the tray icon.
- **`openblade-synapse-gui`** is the window. Closing it ends the process – nothing of the UI stays in memory.
- **Button remapping:** only when the active profile changes a button, the daemon grabs the mouse (`EVIOCGRAB`) and
  forwards every event through a virtual mouse (`/dev/uinput`) with the same name, so your desktop's pointer settings
  still apply. With no remapped buttons the mouse is never grabbed. The left button cannot be remapped (so you never
  lose clicking). The DPI button under the mouse is handled by the mouse firmware.
- **Talking to the mouse** ([`rust/daemon/src/razer.rs`](rust/daemon/src/razer.rs)): Razer mice take 90-byte HID
  feature reports on their control interface (found by its report descriptor; commands are never sent to the mouse's
  other interfaces). DPI, DPI stages and polling rate (including HyperPolling up to 8000 Hz) are written to the mouse's
  own memory, so they also stay when it is used on another PC.
- **Access** ([`70-openblade-synapse.rules`](app/devices/70-openblade-synapse.rules), generated by
  [`tools/gen_udev_rules.py`](tools/gen_udev_rules.py)): `TAG+="uaccess"` for the hidraw and input devices of the mice
  in the database, so the logged-in user can use them without root.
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
| `app/devices`, `app/assets` | mouse database, udev rule, images, fonts |
| `packaging/` | `install.sh` / `uninstall.sh` of the release folder, the AppImage recipe |
| `tools/` | maintenance scripts for the mouse database and artwork (Python) |

## Known limitations

- Only mice for now (no keyboards, headsets or mouse mats).
- Button callout positions are exact for the DeathAdder V3; other mice use a generic layout.
- Naga side keypads are not remappable (only left / right / middle / back / forward).
- Wired USB and USB receivers only – Bluetooth connections cannot be configured.
- Tested on Fedora 45, KDE Plasma (Wayland) with a Razer DeathAdder V3; the other mice use the same protocol (as
  documented by OpenRazer) but were not tested on real hardware by the authors.

## Credits

- [OpenRazer](https://openrazer.github.io/) – its device list and protocol documentation made this possible.
- [CXX-Qt](https://github.com/KDAB/cxx-qt), [ksni](https://github.com/iovxw/ksni).
- Fonts: [Saira Semi Condensed](https://fonts.google.com/specimen/Saira+Semi+Condensed) and
  [Roboto Condensed](https://fonts.google.com/specimen/Roboto+Condensed) (SIL Open Font License).

## License

[MIT](LICENSE) · 2026 · LT ([rLTplay3r](https://github.com/rLTplay3r)) & Claude
