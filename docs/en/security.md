**English** | [简体中文](../zh-CN/security.md) · [Back to README](../../README.md)

# Security & Privacy Architecture

Controlling a desktop keyboard, pointer, and clipboard grants high local privilege. SilentInput is built around **local-only operation, minimal default exposure, authenticated encryption, and strict session control**—with zero cloud relays or telemetry.

---

## 1. Zero Cloud, Localhost by Default

- **Direct peer-to-peer**: All input, text, and clipboard payloads flow directly between your phone and your Linux PC.
- **Minimal initial surface**: Fresh installs default to **`localhost_only`**, binding strictly to `127.0.0.1:53318` for local `adb reverse` USB forwarding. LAN interfaces are only exposed when you explicitly switch Access Mode (for example to `whitelist`).

---

## 2. Token Authentication & Rate Limiting

- **256-bit Pairing Token**: Generated with the `si_` prefix (46 characters total) and stored with `0600` file permissions in `~/.config/silentinput/config.json`.
- **Constant-Time Verification**: Tokens are compared using `subtle::ConstantTimeEq` to avoid timing side channels.
- **Auth Rate Limiter**: Repeated failed authentication attempts from an IP are rate-limited automatically by `AuthRateLimiter`.
- **Automatic Rotation**: Keys expire after **`1 hour`** by default (configurable to `1h`, `24h`, `7d`, or `never`), rotating automatically when expired and idle/reconnecting—or on demand via `silentinput token --reset`.
- **Hardware-Backed Android Storage**: `SecureCredentialStore` encrypts saved host tokens using Android Keystore rather than plaintext preferences.

---

## 3. Transport Encryption (WSS TLS, TOFU & UDP AEAD)

1. **WebSocket over TLS (`WSS`)**:
   - The daemon generates a local X.509 certificate pair (`cert.pem` / `key.pem` with `0600` private key permissions).
   - Enabled by default; if toggled off for troubleshooting, both endpoints indicate unencrypted `WS`.
2. **TOFU Fingerprint Pinning**:
   - QR pairing and initial connections pin the host's SHA-256 certificate fingerprint on Android.
   - Any unexpected fingerprint mismatch blocks reconnection and shows an old-vs-new comparison prompt.
3. **Encrypted UDP Mouse Channel**:
   - High-frequency pointer/wheel/touchpad datagrams on `53318/udp` use **AES-256-GCM** with session keys provisioned over the authenticated TCP/WSS channel.
   - Each packet carries a strictly monotonic sequence counter validated through a sliding anti-replay window and bound to the authenticated client IP.

---

## 4. Channel Isolation & Active Host Controls

- **USB Boundary**: Unauthenticated bypass applies strictly to `127.0.0.1` / `::1` when `allow_usb_unauthenticated` is enabled; LAN peers always authenticate with the pairing token.
- **Bluetooth Verification**: Incoming BlueZ RFCOMM connections are checked via D-Bus (`Paired == true`) and against both temporary and permanent `blocked_bluetooth_devices` lists before reading any protocol frame.
- **Live Session Control**: From the desktop Control Center or CLI (`silentinput kick`, `silentinput block`), you can view every connected client's IP/MAC, transport, and auth state, and immediately kick, temporarily/permanently block an IP or Bluetooth MAC, or rotate keys.

---

## 5. Clipboard & Screen Privacy

- **Clipboard Read Gate**: Mobile clipboard pulls can be disabled anytime via **Allow Mobile Clipboard Read** (`allow_clipboard_read`), hot-reloaded on clipboard requests.
- **Clipboard Backup & Restore**: **App** paste mode preserves existing desktop clipboard MIME types (including images) and restores them shortly after pasting.
- **Android Password Mode (`FLAG_SECURE`)**: Tapping the lock icon on the mobile **Text** tab enables `FLAG_SECURE` to block screenshots/recents previews and prevents the draft from persisting to disk.

---

## 6. Local File Permissions

| Path | Mode | Contents |
| :--- | :--- | :--- |
| `~/.config/silentinput/` | `0700` | Private user configuration directory |
| `~/.config/silentinput/config.json` | `0600` | Pairing token, IP/Bluetooth blocklists, GUI settings (atomic writes) |
| `~/.config/silentinput/key.pem` | `0600` | Local TLS private key |
| `~/.config/silentinput/control.sock` | `0600` | Local CLI/GUI-to-daemon Unix control socket |
