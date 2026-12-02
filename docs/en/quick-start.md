**English** | [简体中文](../zh-CN/quick-start.md) · [Back to README](../../README.md)

# Quick Start

This guide walks through your first connection between the **Linux PC daemon** and the **Android app**.

---

## 1. Requirements

| Component | Minimum Requirement |
| :--- | :--- |
| **Linux PC** | Wayland, X11, or headless TTY with `/dev/uinput` support |
| **Android Phone** | Android 9 (API 28) or newer |
| **Clipboard tools (optional)** | `wl-clipboard` (Wayland) or `xclip` (X11) for clipboard-based Terminal / App text modes |

Install packages or binaries from [README installation instructions](../../README.md#android-app-installation). Once installed, the Linux daemon runs as a `systemd --user` service and can be managed from `silentinput gui` or `silentinput`.

---

## 2. Choose a Connection Route

SilentInput supports **USB (`adb reverse`)**, **Wi-Fi LAN / Tailscale**, and **Bluetooth (`RFCOMM`)**. You can switch between them at any time.

### Option A: USB Wired (Recommended First Try — Zero Config)

USB local forwarding is allowed out of the box with no firewall or pairing-key steps.

1. Enable **Developer Options → USB Debugging** on your Android phone.
2. Plug the phone into your Linux PC via USB and approve the USB debugging prompt.
3. Ensure the daemon is running (`silentinput status` or check the Control Center pill).
4. Open SilentInput on Android, tap the top-right status pill (or **Settings → USB Wired → Connect**), and the app automatically connects over `adb reverse tcp:53318 tcp:53318`.

> [!TIP]
> If you only connect via USB, leave Access Mode set to the default **`Localhost Only`**. The daemon binds exclusively to `127.0.0.1:53318` with no LAN exposure.

---

### Option B: Wi-Fi LAN or Tailscale

Ideal for everyday wireless input on your local network or remotely across a **Tailscale** tailnet.

1. **Allow LAN access on the PC**:
   Open the desktop Control Center (`silentinput gui`) → **Settings** → change **Access Mode** from `Localhost Only` to **`Whitelist`**.
   - The default whitelist already covers private LAN subnets and Tailscale CGNAT addresses (`100.64.0.0/10`).
2. **Allow firewall ports** (if your distro enables a firewall):
   Open `53318/tcp` (control/auth/text) and optionally `53318/udp` (encrypted low-latency pointer channel). See [Networking, Firewalls & Access Control](networking-and-access.md).
3. **Scan QR to pair**:
   - View the QR code on the desktop Control Center home screen (or run `silentinput qr`).
   - In the Android app, open **Settings → LAN → Scan QR** and scan it. The app probes reachable host IPs, saves the 256-bit pairing token in Android Keystore, and pins the TLS certificate fingerprint.
4. Tap **Connect**.

<table>
  <tr>
    <td align="center"><img src="../images/pc-home.png" width="250" alt="Desktop QR Code" /><br /><sub>Desktop Control Center QR</sub></td>
    <td align="center"><img src="../images/pc-settings.png" width="250" alt="Desktop Whitelist Setting" /><br /><sub>Switch Access Mode to Whitelist</sub></td>
    <td align="center"><img src="../images/android-settings.png" width="170" alt="Android LAN Pairing" /><br /><sub>Android Settings → LAN → Scan QR</sub></td>
  </tr>
</table>

---

### Option C: Bluetooth (`RFCOMM`)

Best when neither Wi-Fi nor a USB cable is handy.

1. Pair your phone and Linux PC once in your OS Bluetooth settings.
2. Make sure Bluetooth is powered on and `silentinput` is running (verify with `silentinput bluetooth`).
3. On Android, open **Settings → Bluetooth**, grant nearby-device permission if prompted, and tap your PC name to connect.

> [!NOTE]
> SilentInput uses Bluetooth SPP (`RFCOMM`) between system-paired devices and does not require Bluetooth tethering.

---

## 3. Mobile App Overview

| Tab | Best For | Highlights |
| :--- | :--- | :--- |
| **Text** | Commands, code, and paragraphs without host IME glitches | **Terminal** (`Ctrl+Shift+V`), **App** (`Ctrl+V` with clipboard backup/restore), and **Direct Typing** (keycode injection); customizable quick-edit bar & snippets; optional inline touchpad; **Password Mode** lock toggle (`FLAG_SECURE`) |
| **Trackpad** | Pointer movement, two-finger scroll, pinch-to-zoom, and desktop gestures | Toolbar with **`Ctrl` / `Shift` hold** for multi-select, box-drag select, screenshot, and 18-parameter tuning deck; auto-negotiated virtual multi-touch touchpad with `125Hz` pacing; optional **360° Auto-Tilt Rotation** |
| **Keyboard** | Shortcuts, arrow keys, terminal combos, and full-layout typing | Sticky modifiers (`Ctrl` / `Alt` / `Shift` / `Win`), configurable PC IME switch shortcut, arrow cluster, collapsible mini keyboard, and **Landscape Full Keyboard** |

---

## Next Steps

- Configure `firewalld` / `ufw` / Tailscale and understand IP/Bluetooth blocking → [Networking, Firewalls & Access Control](networking-and-access.md)
- Fix `/dev/uinput`, clipboard, USB `adb`, or certificate prompts → [Troubleshooting](troubleshooting.md)
- Review encryption, token rotation, and privacy safeguards → [Security & Privacy Architecture](security.md)
