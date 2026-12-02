**English** | [简体中文](../zh-CN/networking-and-access.md) · [Back to README](../../README.md)

# Networking, Firewalls & Access Control

SilentInput binds only to localhost by default. This guide explains transport ports, firewall rules, running over Tailscale, and the exact evaluation order of IP and Bluetooth blocklists.

---

## 1. Ports & Protocols

| Channel | Port / Protocol | Purpose | When Active |
| :--- | :--- | :--- | :--- |
| **WebSocket / WSS** | `53318/tcp` | Auth handshake, text delivery, keyboard events, clipboard, screenshots, latency probes, and TCP mouse fallback | Binds `127.0.0.1` in `localhost_only`; `0.0.0.0` in other modes |
| **UDP Mouse Channel** | `53318/udp` | Optional AES-256-GCM encrypted binary pointer, wheel, and touchpad stream (with 2-frame FEC) | Active when not `localhost_only` and `UDP Mouse Channel` is enabled |
| **USB Forward** | `127.0.0.1:53318` | Managed automatically via `adb reverse tcp:53318 tcp:53318` | Whenever USB-debugged devices are attached |
| **Bluetooth** | RFCOMM SPP | System-paired serial channel (UUID `00001101-0000-1000-8000-00805f9b34fb`) | Active whenever OS BlueZ is running |

---

## 2. Firewall Configuration

If LAN QR pairing times out, port `53318` is usually blocked by the host firewall.

### Fedora / RHEL (`firewalld`)

```bash
sudo firewall-cmd --add-port=53318/tcp --permanent
sudo firewall-cmd --add-port=53318/udp --permanent
sudo firewall-cmd --reload
```

### Ubuntu / Debian (`ufw`)

```bash
sudo ufw allow 53318/tcp
sudo ufw allow 53318/udp
```

### Restrict Strictly to the `tailscale0` Interface

If you only want remote wireless control over Tailscale while keeping physical Wi-Fi/LAN ports closed:

```bash
# UFW example
sudo ufw allow in on tailscale0 to any port 53318 proto tcp
sudo ufw allow in on tailscale0 to any port 53318 proto udp

# firewalld example
sudo firewall-cmd --zone=trusted --add-interface=tailscale0 --permanent
sudo firewall-cmd --reload
```

> [!NOTE]
> If a network blocks UDP while allowing TCP, SilentInput seamlessly falls back to `TCP_NODELAY` WebSocket without disconnecting. You can also turn off UDP manually in the desktop GUI (**Settings → More Settings → UDP Mouse Channel**) or with `silentinput udp off`.

---

## 3. Using SilentInput with Tailscale

1. **Default whitelist already includes Tailscale**:
   ```text
   127.0.0.1, 10.*, 192.168.*, 100.64.0.0/10, 172.16.0.0/12
   ```
   `100.64.0.0/10` covers Tailscale's CGNAT IP range, so switching to **Whitelist** works without manual subnet edits.
2. **Multi-IP QR pairing**: The desktop QR payload embeds all non-loopback host IPv4 addresses (including `100.x` Tailscale IPs). When scanned, the Android client probes reachability and lets you pick the best endpoint.
3. **Cross-network operation**: With both devices on the same tailnet, you can control your workstation across subnets or cellular links under 256-bit token authentication, TLS, and AES-256-GCM UDP encryption.

---

## 4. Access Modes & Blocklist Precedence

### 1. Network Access Control Modes

| Mode | Behavior |
| :--- | :--- |
| **`localhost_only` (default)** | Binds `127.0.0.1` only; accepts local `adb reverse` USB connections and rejects all LAN TCP/UDP traffic |
| **`whitelist`** | Allows only IPs matching `whitelist` and not in `blacklist` (supports exact IPs, `*` wildcards like `192.168.*`, and CIDR like `100.64.0.0/10`) |
| **`blacklist`** | Allows all LAN IPs except those matching `blacklist` |
| **`all`** | Allows all reachable IPs except `blacklist` (pairing token and TLS/TOFU checks still apply) |

### 2. Evaluation Order

For every incoming TCP or UDP packet/connection, the daemon checks in strict order:

1. **Temporary IP Blocklist (in memory)**: Any IP added via desktop Home **Kick → Disconnect & Block IP** or `silentinput block <ip>` is rejected until unblocked or daemon restart.
2. **Localhost Exemption**: `127.0.0.1` and `::1` (USB forward interface) are always allowed and cannot be blocked.
3. **Permanent IP Blacklist (`blacklist`) Precedence**: **Always checked before `whitelist` and `all`**.
   - Example: If `whitelist` allows `100.64.0.0/10` and you permanently blacklist `100.118.203.15`, that specific IP is still blocked while the rest of `100.64.0.0/10` remains allowed.
4. **Active Access Mode**: Evaluates `whitelist` in `whitelist` mode, or permits remaining remote IPs in `blacklist` / `all` modes.

### 3. Switching Between `whitelist` and `blacklist`

Both `whitelist` and `blacklist` are stored independently in `~/.config/silentinput/config.json`:

- Permanently blocking an IP while in **Whitelist** mode adds it to `blacklist` and automatically reveals the **"Permanent Blacklist (takes precedence)"** field in desktop Settings;
- Switching to **Blacklist** preserves both lists—your whitelist stays saved (inactive) while the blacklisted IP stays blocked;
- Switching back to **Whitelist** restores all whitelist rules alongside the permanent blacklist.

### 4. Independent Bluetooth Blocking

Bluetooth uses OS-paired RFCOMM sockets rather than IP, so it is **completely independent of IP access modes**:

- **Temporary Bluetooth Block**: Clicking **Kick → Disconnect & Block Bluetooth Device** on desktop Home immediately drops that MAC and blocks reconnects until unblocked on Home or daemon restart.
- **Permanent Bluetooth Block**: Promoting a blocked MAC adds it to `blocked_bluetooth_devices` in `config.json` (`AA:BB:CC:DD:EE:FF`). It remains blocked across `localhost_only` / `whitelist` / `blacklist` / `all` changes until removed in **Settings → Connection & Access → Blocked Bluetooth Devices**.
