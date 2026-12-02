**English** | [简体中文](../zh-CN/troubleshooting.md) · [Back to README](../../README.md)

# Troubleshooting

Start any diagnosis by checking live daemon status and logs:

```bash
silentinput status
silentinput logs
```

---

## 1. Trackpad or Shortcuts Have No Effect (`/dev/uinput` Permissions)

### Symptom
The app connects, but cursor movement, clicks, scrolling, or shortcuts do nothing and logs mention `/dev/uinput` permission errors.

### Fix
Linux requires read/write access on `/dev/uinput` for your user to create virtual input devices:

1. Check current permissions:
   ```bash
   ls -l /dev/uinput
   ```
2. Install or restore the udev rule (matches `pc-daemon/packaging/60-silentinput-uinput.rules`):
   ```bash
   echo 'KERNEL=="uinput", MODE="0660", GROUP="input", TAG+="uaccess"' | sudo tee /etc/udev/rules.d/60-silentinput-uinput.rules
   sudo udevadm control --reload-rules
   sudo udevadm trigger /dev/uinput
   ```
3. On headless TTY sessions where `uaccess` does not apply automatically, add your user to the `input` group and re-login:
   ```bash
   sudo usermod -aG input "$USER"
   ```
4. Restart the daemon:
   ```bash
   silentinput restart
   ```

---

## 2. Text Send Does Not Paste or Clipboard Read Fails

### Checks
1. **Verify host clipboard utilities**:
   - **Wayland**: Install `wl-clipboard` (`wl-copy` / `wl-paste`).
   - **X11**: Install `xclip`.
2. **TTY or apps that ignore paste shortcuts**:
   Switch the Text tab mode on Android to **Direct Typing** to inject characters as key events without touching the clipboard.
3. **Allow Mobile Clipboard Read**:
   On the desktop Control Center, open **Settings → More Settings → Clipboard & USB** and make sure **Allow Mobile Clipboard Read** is enabled.
4. **Clipboard restoration**:
   In **App** mode with **Restore Clipboard After Paste** enabled, the daemon backs up existing host clipboard contents (preserving MIME types such as images) and restores them ~250–400ms after pasting.

---

## 3. LAN / Tailscale QR Pairing or Connection Times Out

1. **Check Access Mode**: New installs default to **`Localhost Only`**, which does not listen on LAN interfaces. Switch to **`Whitelist`** in desktop Settings.
2. **Check firewall port `53318`**: Allow `53318/tcp` and `53318/udp`. See [Networking, Firewalls & Access Control](networking-and-access.md).
3. **Verify host IP & whitelist**: Open **Settings → More Settings → Host IPs** on PC to inspect active IPv4 addresses, and verify the phone's IP matches your whitelist.
4. **Check blocklists**: Run `silentinput status` to confirm your phone's IP wasn't temporarily or permanently blocked.

---

## 4. Occasional Pointer Stutter or UDP Fallback to TCP

- If `53318/udp` is dropped by a router or firewall, the client automatically falls back to `TCP_NODELAY` WebSocket without dropping the session.
- If a network severely throttles UDP, disable UDP explicitly via `silentinput udp off` (or desktop **Settings → More Settings → UDP Mouse Channel**), and re-enable later with `silentinput udp on`.
- Inspect live frame intervals, jitter, and packet loss with:
  ```bash
  silentinput stats
  ```

---

## 5. USB Wired Connection Fails

1. Ensure **USB Debugging** is enabled and `adb devices` lists your phone as **`device`** (approve the RSA prompt if it says `unauthorized`).
2. Confirm **USB Direct Connect** is enabled under desktop **Settings → More Settings → Clipboard & USB**.
3. **Custom `ANDROID_ADB_SERVER_PORT` under `systemd --user`**:
   Shell `export` variables are not inherited by user systemd units. Persist custom ports in `~/.config/environment.d/`:
   ```bash
   mkdir -p ~/.config/environment.d
   echo 'ANDROID_ADB_SERVER_PORT=5037' > ~/.config/environment.d/adb.conf
   systemctl --user daemon-reload
   silentinput restart
   ```

---

## 6. Bluetooth Fails to Connect

1. Pair the phone and PC at the OS Bluetooth level first and confirm `bluetooth.service` is active.
2. Run `silentinput bluetooth` to inspect adapter status and paired devices.
3. Grant **Nearby Devices (`BLUETOOTH_CONNECT`)** permission in Android Settings when prompted.
4. Check desktop Home's **Temporarily Blocked** card and **Settings → Blocked Bluetooth Devices** to ensure the device MAC isn't blocked.

---

## 7. "TLS Certificate Fingerprint Changed" Warning

SilentInput pins the host certificate SHA-256 fingerprint on first trust (TOFU). This warning appears if the server presents a different certificate for a previously trusted IP.

- **Expected causes**: Deleting `~/.config/silentinput/cert.pem`, running `silentinput reset`, or reassigning the same IP to another computer.
- **Action**: Verify the new short fingerprint against `silentinput status` on your PC, then tap **Trust New Certificate** on Android (**Settings → LAN**) to update the pinned fingerprint.
