use std::collections::{HashMap, HashSet};
use std::fs;
use std::os::unix::fs::PermissionsExt;
use std::path::Path;
use std::sync::{Arc, Mutex};

use silentinput_core::acl::{
    is_localhost_ip, is_valid_bluetooth_mac, normalize_bluetooth_mac, normalize_ip_str,
};
use silentinput_core::config::unix_timestamp_secs;
use silentinput_core::control::{ActiveClientInfo, DaemonControlRequest, DaemonControlResponse};
use silentinput_core::paths::SilentInputPaths;
use silentinput_core::touchpad::TouchpadTelemetry;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::net::{UnixListener, UnixStream};
use tokio::sync::watch;

struct TrackedConnection {
    id: u64,
    transport: String,
    peer: String,
    authenticated: bool,
    connected_at: f64,
    disconnect_tx: watch::Sender<bool>,
}

#[derive(Default)]
pub struct ConnectionRegistry {
    inner: Mutex<HashMap<u64, TrackedConnection>>,
    blocked_ips: Mutex<HashSet<String>>,
    blocked_bt_devices: Mutex<HashSet<String>>,
    touchpad_telemetry: Arc<TouchpadTelemetry>,
}

pub struct ConnectionGuard {
    registry: Arc<ConnectionRegistry>,
    conn_id: u64,
}

impl Drop for ConnectionGuard {
    fn drop(&mut self) {
        self.registry.unregister(self.conn_id);
    }
}

impl ConnectionRegistry {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    pub fn touchpad_telemetry(&self) -> Arc<TouchpadTelemetry> {
        Arc::clone(&self.touchpad_telemetry)
    }

    pub fn register(
        self: &Arc<Self>,
        conn_id: u64,
        transport: impl Into<String>,
        peer: impl Into<String>,
        authenticated: bool,
    ) -> (ConnectionGuard, watch::Receiver<bool>) {
        let (disconnect_tx, disconnect_rx) = watch::channel(false);
        let entry = TrackedConnection {
            id: conn_id,
            transport: transport.into(),
            peer: peer.into(),
            authenticated,
            connected_at: unix_timestamp_secs(),
            disconnect_tx,
        };
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.insert(conn_id, entry);
        drop(guard);
        (
            ConnectionGuard {
                registry: Arc::clone(self),
                conn_id,
            },
            disconnect_rx,
        )
    }

    pub fn set_authenticated(&self, conn_id: u64, authenticated: bool) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.get_mut(&conn_id) {
            entry.authenticated = authenticated;
        }
    }

    pub fn set_transport(&self, conn_id: u64, transport: impl Into<String>) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.get_mut(&conn_id) {
            entry.transport = transport.into();
        }
    }

    fn unregister(&self, conn_id: u64) {
        let mut guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        guard.remove(&conn_id);
    }

    pub fn list(&self) -> Vec<ActiveClientInfo> {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut out: Vec<ActiveClientInfo> = guard
            .values()
            .map(|c| ActiveClientInfo {
                id: c.id,
                transport: c.transport.clone(),
                peer: c.peer.clone(),
                authenticated: c.authenticated,
                connected_at: c.connected_at,
            })
            .collect();
        out.sort_by(|a, b| {
            a.connected_at
                .total_cmp(&b.connected_at)
                .then_with(|| a.id.cmp(&b.id))
        });
        out
    }

    pub fn disconnect(&self, conn_id: u64) -> usize {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(entry) = guard.get(&conn_id) {
            let _ = entry.disconnect_tx.send(true);
            1
        } else {
            0
        }
    }

    pub fn disconnect_all(&self) -> usize {
        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut count = 0;
        for entry in guard.values() {
            let _ = entry.disconnect_tx.send(true);
            count += 1;
        }
        count
    }

    pub fn is_ip_blocked(&self, ip: &str) -> bool {
        let normalized = normalize_ip_str(ip);
        if normalized.is_empty() || is_localhost_ip(&normalized) {
            return false;
        }
        self.blocked_ips
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&normalized)
    }

    pub fn block_ip(&self, ip: &str) -> Result<usize, &'static str> {
        let normalized = normalize_ip_str(ip);
        if normalized.is_empty() {
            return Err("IP cannot be empty");
        }
        if is_localhost_ip(&normalized) {
            return Err("Cannot block localhost USB interface");
        }
        self.blocked_ips
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(normalized.clone());

        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut disconnected = 0;
        for entry in guard.values() {
            if normalize_ip_str(&entry.peer) == normalized {
                let _ = entry.disconnect_tx.send(true);
                disconnected += 1;
            }
        }
        Ok(disconnected)
    }

    pub fn unblock_ip(&self, ip: &str) -> bool {
        let normalized = normalize_ip_str(ip);
        self.blocked_ips
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&normalized)
    }

    pub fn unblock_all_ips(&self) -> usize {
        let mut guard = self.blocked_ips.lock().unwrap_or_else(|e| e.into_inner());
        let count = guard.len();
        guard.clear();
        count
    }

    pub fn blocked_ips(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .blocked_ips
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .cloned()
            .collect();
        list.sort();
        list
    }

    pub fn is_bt_blocked(&self, mac: &str) -> bool {
        let normalized = normalize_bluetooth_mac(mac);
        if normalized.is_empty() {
            return false;
        }
        self.blocked_bt_devices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .contains(&normalized)
    }

    pub fn block_bt_device(&self, mac: &str) -> Result<usize, &'static str> {
        let normalized = normalize_bluetooth_mac(mac);
        if !is_valid_bluetooth_mac(&normalized) {
            return Err("Invalid Bluetooth MAC address");
        }
        self.blocked_bt_devices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .insert(normalized.clone());

        let guard = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let mut disconnected = 0;
        for entry in guard.values() {
            if entry.transport == "bluetooth"
                && normalize_bluetooth_mac(&entry.peer) == normalized
            {
                let _ = entry.disconnect_tx.send(true);
                disconnected += 1;
            }
        }
        Ok(disconnected)
    }

    pub fn unblock_bt_device(&self, mac: &str) -> bool {
        let normalized = normalize_bluetooth_mac(mac);
        self.blocked_bt_devices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .remove(&normalized)
    }

    pub fn unblock_all_bt_devices(&self) -> usize {
        let mut guard = self
            .blocked_bt_devices
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        let count = guard.len();
        guard.clear();
        count
    }

    pub fn blocked_bt_devices(&self) -> Vec<String> {
        let mut list: Vec<String> = self
            .blocked_bt_devices
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .iter()
            .cloned()
            .collect();
        list.sort();
        list
    }
}

pub fn format_bluetooth_peer(peer_name: &str) -> String {
    let trimmed = peer_name.trim();
    let candidate = trimmed
        .strip_prefix("Bluetooth(")
        .and_then(|s| s.strip_suffix(')'))
        .unwrap_or(trimmed);
    if let Some(idx) = candidate.rfind("/dev_") {
        let raw_mac = &candidate[idx + 5..];
        let mac = raw_mac.replace('_', ":");
        if mac.len() == 17 {
            return mac;
        }
    }
    candidate.to_string()
}

pub async fn handle_control_connection(
    stream: UnixStream,
    registry: Arc<ConnectionRegistry>,
) {
    let (read_half, mut write_half) = stream.into_split();
    let mut reader = BufReader::new(read_half.take(4096));
    let mut line = String::new();
    let Ok(n) = reader.read_line(&mut line).await else {
        return;
    };
    if n == 0 {
        return;
    }

    let resp = match serde_json::from_str::<DaemonControlRequest>(line.trim()) {
        Ok(DaemonControlRequest::List) => DaemonControlResponse {
            ok: true,
            clients: registry.list(),
            blocked_ips: registry.blocked_ips(),
            blocked_bt_devices: registry.blocked_bt_devices(),
            disconnected: 0,
            error: None,
            touchpad_stats: None,
        },
        Ok(DaemonControlRequest::Disconnect { id }) => DaemonControlResponse {
            ok: true,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: registry.disconnect(id),
            error: None,
            touchpad_stats: None,
        },
        Ok(DaemonControlRequest::DisconnectAll) => DaemonControlResponse {
            ok: true,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: registry.disconnect_all(),
            error: None,
            touchpad_stats: None,
        },
        Ok(DaemonControlRequest::BlockIp { ip }) => match registry.block_ip(&ip) {
            Ok(disconnected) => DaemonControlResponse {
                ok: true,
                clients: Vec::new(),
                blocked_ips: Vec::new(),
                blocked_bt_devices: Vec::new(),
                disconnected,
                error: None,
                touchpad_stats: None,
            },
            Err(err) => DaemonControlResponse {
                ok: false,
                clients: Vec::new(),
                blocked_ips: Vec::new(),
                blocked_bt_devices: Vec::new(),
                disconnected: 0,
                error: Some(err.to_string()),
                touchpad_stats: None,
            },
        },
        Ok(DaemonControlRequest::UnblockIp { ip }) => DaemonControlResponse {
            ok: true,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: usize::from(registry.unblock_ip(&ip)),
            error: None,
            touchpad_stats: None,
        },
        Ok(DaemonControlRequest::UnblockAll) => DaemonControlResponse {
            ok: true,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: registry.unblock_all_ips(),
            error: None,
            touchpad_stats: None,
        },
        Ok(DaemonControlRequest::BlockBt { mac }) => match registry.block_bt_device(&mac) {
            Ok(disconnected) => DaemonControlResponse {
                ok: true,
                clients: Vec::new(),
                blocked_ips: Vec::new(),
                blocked_bt_devices: Vec::new(),
                disconnected,
                error: None,
                touchpad_stats: None,
            },
            Err(err) => DaemonControlResponse {
                ok: false,
                clients: Vec::new(),
                blocked_ips: Vec::new(),
                blocked_bt_devices: Vec::new(),
                disconnected: 0,
                error: Some(err.to_string()),
                touchpad_stats: None,
            },
        },
        Ok(DaemonControlRequest::UnblockBt { mac }) => DaemonControlResponse {
            ok: true,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: usize::from(registry.unblock_bt_device(&mac)),
            error: None,
            touchpad_stats: None,
        },
        Ok(DaemonControlRequest::UnblockAllBt) => DaemonControlResponse {
            ok: true,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: registry.unblock_all_bt_devices(),
            error: None,
            touchpad_stats: None,
        },
        Ok(DaemonControlRequest::TouchpadStats { reset }) => DaemonControlResponse {
            ok: true,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: 0,
            error: None,
            touchpad_stats: Some(registry.touchpad_telemetry.snapshot(reset)),
        },
        Ok(DaemonControlRequest::TraceControl { path }) => match path {
            Some(p) => match registry.touchpad_telemetry.start_recording(Path::new(&p)) {
                Ok(snap) => DaemonControlResponse {
                    ok: true,
                    clients: Vec::new(),
                    blocked_ips: Vec::new(),
                    blocked_bt_devices: Vec::new(),
                    disconnected: 0,
                    error: None,
                    touchpad_stats: Some(snap),
                },
                Err(err) => DaemonControlResponse {
                    ok: false,
                    clients: Vec::new(),
                    blocked_ips: Vec::new(),
                    blocked_bt_devices: Vec::new(),
                    disconnected: 0,
                    error: Some(err),
                    touchpad_stats: None,
                },
            },
            None => DaemonControlResponse {
                ok: true,
                clients: Vec::new(),
                blocked_ips: Vec::new(),
                blocked_bt_devices: Vec::new(),
                disconnected: 0,
                error: None,
                touchpad_stats: Some(registry.touchpad_telemetry.stop_recording()),
            },
        },
        Err(err) => DaemonControlResponse {
            ok: false,
            clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            disconnected: 0,
            error: Some(format!("Invalid control request: {err}")),
            touchpad_stats: None,
        },
    };

    if let Ok(mut encoded) = serde_json::to_string(&resp) {
        encoded.push('\n');
        let _ = write_half.write_all(encoded.as_bytes()).await;
        let _ = write_half.flush().await;
    }
}

pub async fn run_control_server(paths: SilentInputPaths, registry: Arc<ConnectionRegistry>) {
    let sock_path = paths.control_socket_file();
    let _ = fs::remove_file(&sock_path);
    let listener = match UnixListener::bind(&sock_path) {
        Ok(l) => l,
        Err(err) => {
            eprintln!(
                "[SilentInput] Warning: failed to bind control socket {}: {err}",
                sock_path.display()
            );
            return;
        }
    };
    let _ = fs::set_permissions(&sock_path, fs::Permissions::from_mode(0o600));

    loop {
        match listener.accept().await {
            Ok((stream, _)) => {
                let reg = Arc::clone(&registry);
                tokio::spawn(async move {
                    handle_control_connection(stream, reg).await;
                });
            }
            Err(err) => {
                eprintln!("[SilentInput] Control socket accept error: {err}");
                tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            }
        }
    }
}
