**English** | [简体中文](README.zh-CN.md)

Remote input tool for **Linux (Wayland / X11 / headless TTY)** consisting of a **Rust** PC daemon with an **Iced** desktop Control Center (no Python or GTK runtime dependencies) and an **Android (Jetpack Compose)** client for text transmission, multi-touch trackpad control, and keyboard input.

> [!NOTE]
> SilentInput is open-source software licensed under **GNU GPL-3.0**. Official builds are published only on this repository's [Releases](https://github.com/myFurina/SilentInput/releases) page.

---

## Screenshots

### Android Client

<table>
  <tr>
    <td align="center"><img src="docs/images/android-text.png" width="190" alt="Text Tab" /><br /><sub><b>Text Sender & Inline Trackpad</b></sub></td>
    <td align="center"><img src="docs/images/android-trackpad.png" width="190" alt="Trackpad Tab" /><br /><sub><b>Trackpad & Ctrl/Shift Hold</b></sub></td>
    <td align="center"><img src="docs/images/android-trackpad-tuning.png" width="190" alt="Tuning Deck" /><br /><sub><b>18-Parameter Tuning Deck</b></sub></td>
    <td align="center"><img src="docs/images/android-keyboard.png" width="190" alt="Keyboard Tab" /><br /><sub><b>Keyboard & Mini QWERTY</b></sub></td>
  </tr>
</table>

<table>
  <tr>
    <td align="center"><img src="docs/images/android-settings.png" width="190" alt="Android Settings" /><br /><sub><b>Connections & Appearance</b></sub></td>
    <td align="center"><img src="docs/images/android-keyboard-landscape.png" width="460" alt="Landscape Full Keyboard" /><br /><sub><b>Landscape Full Keyboard</b></sub></td>
  </tr>
</table>

### Linux Desktop Control Center (Iced)

<table>
  <tr>
    <td align="center"><img src="docs/images/pc-home.png" width="260" alt="Desktop Home" /><br /><sub><b>QR Pairing & Live Sessions</b></sub></td>
    <td align="center"><img src="docs/images/pc-settings.png" width="260" alt="Desktop Settings" /><br /><sub><b>Access Control & Appearance</b></sub></td>
    <td align="center"><img src="docs/images/pc-more-settings.png" width="260" alt="Desktop More Settings" /><br /><sub><b>Security, USB, Clipboard & Maint.</b></sub></td>
  </tr>
</table>

---

## Documentation

| Guide | Overview |
| :--- | :--- |
| [Quick Start](docs/en/quick-start.md) | First-time setup over USB (`adb reverse`), Wi-Fi LAN / Tailscale, or Bluetooth, plus a mobile app tour |
| [Networking, Firewalls & Access Control](docs/en/networking-and-access.md) | Port `53318`, `firewalld`/`ufw` rules, Tailscale setup, IP allowlist/blocklist precedence, and Bluetooth blocking |
| [Troubleshooting](docs/en/troubleshooting.md) | `/dev/uinput` permissions, clipboard utilities, LAN/USB/Bluetooth diagnostics, and TOFU certificate prompts |
| [Security & Privacy Architecture](docs/en/security.md) | Local-only architecture, 256-bit token rotation, WSS TLS + TOFU pinning, UDP AEAD, and Password Mode |
| [CLI & Configuration Reference](docs/en/cli-and-config.md) | Complete `silentinput` CLI reference, `config.json` schema, and filesystem paths |
| [Building & Testing from Source](docs/en/building.md) | Compiling and testing the Rust workspace and Android APK locally |

---

## Features

- **Three Connection Modes**:
  - **USB (`adb reverse`)**: Zero-config local connection forwarded via `adb reverse tcp:53318 tcp:53318` with automatic ADB device tracking. Persistent custom `ANDROID_ADB_SERVER_PORT` values under `systemd --user` can be placed in `~/.config/environment.d/adb.conf`.
  - **LAN / Tailscale (`WebSocket / WSS` + `UDP`)**: `53318/tcp` carries control, auth, and text frames; `53318/udp` carries optional AES-256-GCM encrypted pointer, wheel, and multi-touch packets (with 2-frame FEC recovery and automatic `TCP_NODELAY` WebSocket fallback). Includes QR pairing (`silentinput qr` or the desktop GUI), saved hosts, Android Keystore token storage, TOFU certificate fingerprint pinning, and toggleable TLS encryption.
  - **Bluetooth (`RFCOMM`)**: Connects directly after one-time system Bluetooth pairing without requiring Bluetooth tethering.

- **Desktop Control Center & Session Governance**:
  - Inspect live clients (USB, LAN · UDP, LAN · TCP, Bluetooth) and session duration, then **Disconnect**, **Disconnect & Temporarily/Permanently Block** (LAN IPs and Bluetooth MACs managed independently), or **Disconnect & Rotate Key**.
  - Clean grouped Settings & More Settings subpage for key expiration, clipboard privacy gates, `UDP Mouse Channel`, one-click Host IP copy, and daemon lifecycle actions.

- **Touchpad & Movement Tuning**:
  - **Auto-Negotiated Virtual Multi-Touch Touchpad (`uinput` MT Protocol B)**: Emulates a `400mm × 400mm` virtual touchpad for two-finger scrolling, pinch-to-zoom, and three-finger desktop gestures with `125Hz` input pacing, falling back seamlessly to relative mouse mode (`REL_WHEEL_HI_RES`, double-tap drag, three-finger shortcuts, and scroll inertia).
  - **Toolbar & Multi-Select**: Includes **`Ctrl` / `Shift` hold toggles** for drag-box/multi-select workflows, box-select drag lock, screenshot action, and tuning deck access (all held modifiers auto-release on disconnect, background, or tab switch).
  - **18-Parameter Tuning Deck**: 4 presets (**Precise**, **Balanced**, **Fast**, **Raw**) across 3 categories (Basic / Curve / Adjust, including Anti-Whip, Scroll Axis Lock, Palm Guard, and Velocity Prediction).
  - **360° Auto-Tilt Rotation** *(optional toggle)*: Uses `TYPE_GRAVITY` (with accelerometer fallback) to rotate coordinates (`-180°` to `+180°`) across single-finger movement, two-finger scroll/pinch, and three-finger swipes.

- **Keyboard Tab**: Common shortcuts, configurable PC IME switch shortcut, lockable modifiers (`Ctrl` / `Alt` / `Shift` / `Win`), repeatable arrow cluster, collapsible mini keyboard (`A–Z`, `0–9`, `F1–F12`, navigation), and landscape full keyboard.

- **Text Tab**: Three input modes — **Terminal** (`Ctrl+Shift+V`), **App** (`Ctrl+V` with automatic host clipboard backup/restore), and **Direct Typing** (keycode injection for Wayland / X11 / headless TTY) — plus PC clipboard pull, customizable quick-edit bar, saved snippets, optional inline touchpad, and **Password Mode** (`FLAG_SECURE`).

- **Localization, Themes & Haptics**: Both desktop and mobile support **English**, **Simplified Chinese**, **Traditional Chinese**, and **Polish**; **Follow System / Light / Dark** appearance; and **19 color palettes** (7 light + 12 dark), with an optional **Haptic Feedback** toggle on Android.

---

## Android App Installation

1. Open [Releases](https://github.com/myFurina/SilentInput/releases).
2. Download and install **`app-release.apk`** (Android 9+, signed with a consistent release key for in-place upgrades).

## Linux PC Daemon Installation

### Option 1: Distribution Packages (`amd64` / `arm64`)

No Python or GTK runtime dependencies required. Download the package matching your distribution from [Releases](https://github.com/myFurina/SilentInput/releases):

* **Debian / Ubuntu**:
  ```bash
  sudo apt install ./silentinput_*.deb
  systemctl --user enable --now silentinput
  # Uninstall: sudo apt remove silentinput
  ```
* **Fedora / RHEL**:
  ```bash
  sudo dnf install ./silentinput-*.rpm
  systemctl --user enable --now silentinput
  # Uninstall: sudo dnf remove silentinput
  ```
* **Arch Linux**:
  ```bash
  sudo pacman -U ./silentinput-*.pkg.tar.zst
  systemctl --user enable --now silentinput
  # Uninstall: sudo pacman -R silentinput
  ```

### Option 2: Install Script (Supports Immutable Distributions such as Bluefin / Silverblue)

Detects your distribution and CPU architecture: installs `.deb` or `.rpm` on Debian/Ubuntu/Fedora, extracts prebuilt `silentinput-linux-*.tar.gz` binaries on `ostree`-based immutable distros or Arch/openSUSE (without requiring Cargo or a reboot), and checks/installs `wl-clipboard`, `xclip`, `adb`, and `uinput` udev rules:

```bash
curl -fsSL https://raw.githubusercontent.com/myFurina/SilentInput/main/pc-daemon/install.sh | bash
```

Or run from a local repository clone:

```bash
cd pc-daemon
bash install.sh
```

---

## CLI Quick Reference

```bash
silentinput status              # Show daemon status, IPs, ports, clients, and blocklists
silentinput qr                  # Print LAN QR pairing code in terminal
silentinput gui                 # Open the desktop Control Center GUI
silentinput bluetooth           # Show local Bluetooth adapter and paired devices
silentinput kick <ID|all>       # Disconnect a specific or all active clients
silentinput block [-p] <IP>     # Temporarily or permanently (-p) block an IP
silentinput unblock [-p] <IP|all> # Unblock a temporary or permanent IP entry
silentinput tls on|off          # Enable or disable WSS TLS encryption
silentinput udp on|off          # Enable or disable the UDP mouse channel
silentinput stats               # View live touchpad pacing, jitter, and packet-loss stats
```

See [CLI & Configuration Reference](docs/en/cli-and-config.md) for the complete reference. To wipe all local configuration, tokens, and TLS certificates, run `rm -rf ~/.config/silentinput`.

## License

Licensed under [GNU General Public License v3.0 (GPL-3.0)](LICENSE).
