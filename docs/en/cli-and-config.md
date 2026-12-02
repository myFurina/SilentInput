**English** | [简体中文](../zh-CN/cli-and-config.md) · [Back to README](../../README.md)

# CLI & Configuration Reference

Beyond the desktop Control Center (`silentinput gui`), all service lifecycle, pairing, access control, and telemetry features are available via the `silentinput` CLI (automatically localized in Simplified Chinese, Traditional Chinese, English, or Polish).

---

## 1. CLI Subcommands

### Service Lifecycle

| Command | Alias | Description |
| :--- | :--- | :--- |
| `silentinput` (no args) | — | Print daemon status and command help |
| `silentinput start` | `up` | Start `silentinput.service` |
| `silentinput stop` | `down` | Stop the daemon |
| `silentinput restart` | `reload` | Restart the daemon |
| `silentinput status` | `info` | Show service PID, access mode, host IPs, token expiry, USB devices, active clients, and temporary blocks |
| `silentinput logs` | — | Follow daemon logs |
| `silentinput gui` | — | Launch the desktop Control Center (`silentinput-gui`) |
| `silentinput autostart [on\|off]` | — | Inspect or toggle `systemd --user` autostart |
| `silentinput version` | `v` | Print CLI/daemon version |

### Pairing, TLS & Transports

| Command | Description | Example |
| :--- | :--- | :--- |
| `silentinput qr` | Print LAN QR pairing code in the terminal | `silentinput qr` |
| `silentinput token` | Show current pairing token and remaining lifetime | `silentinput token` |
| `silentinput token --reset` | Generate a new 256-bit pairing token immediately | `silentinput token --reset` |
| `silentinput token --expire <MODE>` | Set rotation interval (`1h`, `24h`, `7d`, `never`) | `silentinput token --expire 7d` |
| `silentinput token --qr` | Print both token details and QR code | `silentinput token --qr` |
| `silentinput tls [on\|off]` | Inspect or toggle WSS TLS encryption | `silentinput tls on` |
| `silentinput udp [on\|off]` | Inspect or toggle `53318/udp` mouse channel | `silentinput udp on` |
| `silentinput bluetooth` (`bt`) | Show Bluetooth adapter status and paired devices | `silentinput bt` |

### Connections & IP Blocking

| Command | Description | Example |
| :--- | :--- | :--- |
| `silentinput kick <ID\|all>` | Disconnect a specific client ID (see `silentinput status`) or all clients | `silentinput kick 3` |
| `silentinput block <IP>` | Temporarily block an IP and kick active sessions (clears on restart) | `silentinput block 192.168.1.50` |
| `silentinput block -p <IP>` | Add IP to permanent `blacklist` (`--permanent`) and kick active sessions | `silentinput block -p 192.168.1.50` |
| `silentinput unblock <IP\|all>` | Remove one or all temporary IP blocks | `silentinput unblock all` |
| `silentinput unblock -p <IP\|all>` | Remove an IP from permanent `blacklist` or clear all permanent entries | `silentinput unblock -p 192.168.1.50` |

### Touchpad Telemetry & Replay

| Command | Description | Example |
| :--- | :--- | :--- |
| `silentinput stats` | Show frame intervals, p50/p95/p99 latency, jitter, and dropped frames | `silentinput stats` |
| `silentinput stats --reset` | Print metrics and reset counters | `silentinput stats --reset` |
| `silentinput stats --json` | Emit telemetry snapshot as JSON | `silentinput stats --json` |
| `silentinput stats --record <PATH>` | Record raw/resampled touchpad trace to file | `silentinput stats --record /tmp/trace.jsonl` |
| `silentinput stats --stop-record` | Stop trace recording | `silentinput stats --stop-record` |
| `silentinput stats --replay <PATH>` | Replay a recorded trace offline to compare raw vs. resampled metrics | `silentinput stats --replay /tmp/trace.jsonl` |

### Maintenance

| Command | Description |
| :--- | :--- |
| `silentinput install` | Install/repair the `systemd --user` unit and local setup |
| `silentinput reset` | Reset configuration to defaults (`localhost_only`, `1h` expiry, new token, default whitelist) and restart |
| `silentinput uninstall` | Uninstall user install (or print package-manager removal command) |

---

## 2. Configuration File (`~/.config/silentinput/config.json`)

Stored with `0600` permissions via atomic writes (unknown fields are preserved cleanly):

| Key | Type | Default | Description |
| :--- | :--- | :--- | :--- |
| `port` | `u16` | `53318` | Port used for TCP/WSS and UDP mouse channel |
| `auth_token` | `string` | Auto-generated `si_...` | 256-bit pairing token |
| `token_created_at` | `f64` | Creation timestamp | Unix timestamp (seconds) when token was issued |
| `token_expire_mode` | `string` | `"1h"` | Token rotation policy: `1h`, `24h`, `7d`, `never` |
| `enable_tls` | `bool` | `true` | Enable WSS TLS encryption |
| `allow_usb_unauthenticated` | `bool` | `true` | Allow localhost USB forwarding without token prompt |
| `restore_clipboard` | `bool` | `true` | Restore host clipboard contents after App-mode paste |
| `allow_clipboard_read` | `bool` | `true` | Allow connected phones to read host clipboard |
| `enable_udp_mouse` | `bool` | `true` | Enable `53318/udp` encrypted mouse channel (TCP-only when false) |
| `access_control_mode` | `string` | `"localhost_only"` | `localhost_only`, `whitelist`, `blacklist`, or `all` |
| `whitelist` | `string[]` | `["127.0.0.1", "10.*", "192.168.*", "100.64.0.0/10", "172.16.0.0/12"]` | Allowed IPs/wildcards/CIDRs in `whitelist` mode |
| `blacklist` | `string[]` | `[]` | Permanent IP blacklist (always takes precedence over whitelist/all) |
| `blocked_bluetooth_devices` | `string[]` | `[]` | Permanent Bluetooth MAC blocklist (e.g. `["AA:BB:CC:DD:EE:FF"]`, independent of IP mode) |
| `gui_language` | `string` | `"system"` | UI language: `system`, `zh`, `zh-hant`, `en`, `pl` |
| `gui_theme` | `string` | `"system"` | Appearance mode: `system`, `light`, `dark` |
| `gui_light_theme_preset` | `string` | `"default_light"` | 7 light presets (`default_light`, `legacy_light`, `catppuccin`, `everforest`, `gruvbox_material`, `one_light`, `solarized_light`) |
| `gui_dark_theme_preset` | `string` | `"default_dark"` | 12 dark presets (`default_dark`, `legacy_dark`, `catppuccin`, `dracula`, `everforest`, `gruvbox_material`, `monokai`, `nord`, `one_dark_pro`, `tokyo_night`, `solarized_dark`, `vesper`) |

---

## 3. Key Filesystem Paths

| Purpose | Path |
| :--- | :--- |
| Config & credentials | `~/.config/silentinput/config.json` |
| TLS certificate & key | `~/.config/silentinput/cert.pem`, `~/.config/silentinput/key.pem` |
| Local control socket | `~/.config/silentinput/control.sock` |
| Service logs | `~/.config/silentinput/silentinput.log`, `silentinput.log.1` |
| Daemon PID file | `~/.config/silentinput/silentinput.pid` |
| systemd user service | `~/.config/systemd/user/silentinput.service` |
| `/dev/uinput` udev rule | `/etc/udev/rules.d/60-silentinput-uinput.rules` |
