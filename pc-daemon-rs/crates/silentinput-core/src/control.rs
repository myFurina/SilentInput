use std::io::{BufRead, BufReader, Read, Write};
use std::os::unix::net::UnixStream;
use std::time::Duration;

use serde::{Deserialize, Serialize};

use crate::i18n::{ltxt, Locale};
use crate::paths::SilentInputPaths;
use crate::touchpad::TouchpadMetricsSnapshot;

const CONTROL_TIMEOUT: Duration = Duration::from_millis(500);
const MAX_CONTROL_RESPONSE_BYTES: u64 = 256 * 1024;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ActiveClientInfo {
    pub id: u64,
    pub transport: String,
    pub peer: String,
    pub authenticated: bool,
    pub connected_at: f64,
}

#[derive(Debug, Clone, Default, PartialEq)]
pub struct DaemonControlSnapshot {
    pub clients: Vec<ActiveClientInfo>,
    pub blocked_ips: Vec<String>,
    pub blocked_bt_devices: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum DaemonControlRequest {
    List,
    Disconnect { id: u64 },
    DisconnectAll,
    BlockIp { ip: String },
    UnblockIp { ip: String },
    UnblockAll,
    BlockBt { mac: String },
    UnblockBt { mac: String },
    UnblockAllBt,
    TouchpadStats {
        #[serde(default)]
        reset: bool,
    },
    TraceControl {
        path: Option<String>,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct DaemonControlResponse {
    pub ok: bool,
    #[serde(default)]
    pub clients: Vec<ActiveClientInfo>,
    #[serde(default)]
    pub blocked_ips: Vec<String>,
    #[serde(default)]
    pub blocked_bt_devices: Vec<String>,
    #[serde(default)]
    pub disconnected: usize,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub touchpad_stats: Option<TouchpadMetricsSnapshot>,
}

pub fn format_elapsed_duration(elapsed_secs: u64, locale: Locale) -> String {
    let hours = elapsed_secs / 3600;
    let mins = (elapsed_secs % 3600) / 60;
    let secs = elapsed_secs % 60;
    if hours > 0 {
        ltxt("{0}小时{1}分", "{0}小時{1}分", "{0}h {1}m", "{0} godz. {1} min")
            .fmt2(locale, &hours, &mins)
    } else if mins > 0 {
        ltxt("{0}分{1}秒", "{0}分{1}秒", "{0}m {1}s", "{0} min {1} s")
            .fmt2(locale, &mins, &secs)
    } else {
        ltxt("{0}秒", "{0}秒", "{0}s", "{0} s").fmt1(locale, &secs)
    }
}

pub fn send_control_request_at(
    paths: &SilentInputPaths,
    req: &DaemonControlRequest,
) -> Option<DaemonControlResponse> {
    let sock_path = paths.control_socket_file();
    let mut stream = UnixStream::connect(sock_path).ok()?;
    let _ = stream.set_read_timeout(Some(CONTROL_TIMEOUT));
    let _ = stream.set_write_timeout(Some(CONTROL_TIMEOUT));

    let mut line = serde_json::to_string(req).ok()?;
    line.push('\n');
    stream.write_all(line.as_bytes()).ok()?;
    stream.flush().ok()?;

    let mut reader = BufReader::new(stream.take(MAX_CONTROL_RESPONSE_BYTES));
    let mut resp_line = String::new();
    let n = reader.read_line(&mut resp_line).ok()?;
    if n == 0 {
        return None;
    }
    serde_json::from_str::<DaemonControlResponse>(resp_line.trim()).ok()
}

pub fn query_daemon_state_at(paths: &SilentInputPaths) -> Option<DaemonControlSnapshot> {
    let resp = send_control_request_at(paths, &DaemonControlRequest::List)?;
    if resp.ok {
        Some(DaemonControlSnapshot {
            clients: resp.clients,
            blocked_ips: resp.blocked_ips,
            blocked_bt_devices: resp.blocked_bt_devices,
        })
    } else {
        None
    }
}

pub fn query_active_clients_at(paths: &SilentInputPaths) -> Option<Vec<ActiveClientInfo>> {
    query_daemon_state_at(paths).map(|s| s.clients)
}

pub fn disconnect_client_at(paths: &SilentInputPaths, id: u64) -> Option<usize> {
    let resp = send_control_request_at(paths, &DaemonControlRequest::Disconnect { id })?;
    if resp.ok {
        Some(resp.disconnected)
    } else {
        None
    }
}

pub fn disconnect_all_clients_at(paths: &SilentInputPaths) -> Option<usize> {
    let resp = send_control_request_at(paths, &DaemonControlRequest::DisconnectAll)?;
    if resp.ok {
        Some(resp.disconnected)
    } else {
        None
    }
}

pub fn block_ip_at(paths: &SilentInputPaths, ip: &str) -> Result<usize, String> {
    let resp = send_control_request_at(
        paths,
        &DaemonControlRequest::BlockIp { ip: ip.to_string() },
    )
    .ok_or_else(|| "Control socket unavailable".to_string())?;
    if resp.ok {
        Ok(resp.disconnected)
    } else {
        Err(resp.error.unwrap_or_else(|| "Failed to block IP".to_string()))
    }
}

pub fn unblock_ip_at(paths: &SilentInputPaths, ip: &str) -> Option<usize> {
    let resp = send_control_request_at(
        paths,
        &DaemonControlRequest::UnblockIp { ip: ip.to_string() },
    )?;
    if resp.ok {
        Some(resp.disconnected)
    } else {
        None
    }
}

pub fn unblock_all_ips_at(paths: &SilentInputPaths) -> Option<usize> {
    let resp = send_control_request_at(paths, &DaemonControlRequest::UnblockAll)?;
    if resp.ok {
        Some(resp.disconnected)
    } else {
        None
    }
}

pub fn query_daemon_state() -> Option<DaemonControlSnapshot> {
    query_daemon_state_at(&SilentInputPaths::system())
}

pub fn query_active_clients() -> Option<Vec<ActiveClientInfo>> {
    query_active_clients_at(&SilentInputPaths::system())
}

pub fn disconnect_client(id: u64) -> Option<usize> {
    disconnect_client_at(&SilentInputPaths::system(), id)
}

pub fn disconnect_all_clients() -> Option<usize> {
    disconnect_all_clients_at(&SilentInputPaths::system())
}

pub fn block_ip(ip: &str) -> Result<usize, String> {
    block_ip_at(&SilentInputPaths::system(), ip)
}

pub fn unblock_ip(ip: &str) -> Option<usize> {
    unblock_ip_at(&SilentInputPaths::system(), ip)
}

pub fn unblock_all_ips() -> Option<usize> {
    unblock_all_ips_at(&SilentInputPaths::system())
}

pub fn block_bt_device_at(paths: &SilentInputPaths, mac: &str) -> Result<usize, String> {
    let resp = send_control_request_at(
        paths,
        &DaemonControlRequest::BlockBt {
            mac: mac.to_string(),
        },
    )
    .ok_or_else(|| "Control socket unavailable".to_string())?;
    if resp.ok {
        Ok(resp.disconnected)
    } else {
        Err(resp
            .error
            .unwrap_or_else(|| "Failed to block Bluetooth device".to_string()))
    }
}

pub fn unblock_bt_device_at(paths: &SilentInputPaths, mac: &str) -> Option<usize> {
    let resp = send_control_request_at(
        paths,
        &DaemonControlRequest::UnblockBt {
            mac: mac.to_string(),
        },
    )?;
    if resp.ok {
        Some(resp.disconnected)
    } else {
        None
    }
}

pub fn unblock_all_bt_devices_at(paths: &SilentInputPaths) -> Option<usize> {
    let resp = send_control_request_at(paths, &DaemonControlRequest::UnblockAllBt)?;
    if resp.ok {
        Some(resp.disconnected)
    } else {
        None
    }
}

pub fn block_bt_device(mac: &str) -> Result<usize, String> {
    block_bt_device_at(&SilentInputPaths::system(), mac)
}

pub fn unblock_bt_device(mac: &str) -> Option<usize> {
    unblock_bt_device_at(&SilentInputPaths::system(), mac)
}

pub fn unblock_all_bt_devices() -> Option<usize> {
    unblock_all_bt_devices_at(&SilentInputPaths::system())
}

pub fn query_touchpad_stats_at(
    paths: &SilentInputPaths,
    reset: bool,
) -> Option<TouchpadMetricsSnapshot> {
    let resp = send_control_request_at(paths, &DaemonControlRequest::TouchpadStats { reset })?;
    if resp.ok {
        resp.touchpad_stats
    } else {
        None
    }
}

pub fn query_touchpad_stats(reset: bool) -> Option<TouchpadMetricsSnapshot> {
    query_touchpad_stats_at(&SilentInputPaths::system(), reset)
}

pub fn set_touchpad_trace_at(
    paths: &SilentInputPaths,
    path: Option<&str>,
    locale: Locale,
) -> Result<TouchpadMetricsSnapshot, String> {
    let resp = send_control_request_at(
        paths,
        &DaemonControlRequest::TraceControl {
            path: path.map(str::to_string),
        },
    )
    .ok_or_else(|| {
        ltxt(
            "无法连接后台服务控制通道，请确认服务是否运行中",
            "無法連線背景服務控制通道，請確認服務是否執行中",
            "Cannot connect to background service control channel. Is daemon running?",
            "Nie można połączyć z kanałem sterowania usługi w tle. Sprawdź, czy usługa działa.",
        )
        .get(locale)
        .to_string()
    })?;
    if resp.ok {
        resp.touchpad_stats.ok_or_else(|| {
            ltxt(
                "后台未返回统计信息",
                "背景服務未回傳統計資訊",
                "Daemon did not return metrics",
                "Usługa w tle nie zwróciła statystyk",
            )
            .get(locale)
            .to_string()
        })
    } else {
        Err(resp.error.unwrap_or_else(|| {
            ltxt(
                "控制请求失败",
                "控制請求失敗",
                "Control request failed",
                "Żądanie sterowania nie powiodło się",
            )
            .get(locale)
            .to_string()
        }))
    }
}

pub fn set_touchpad_trace(
    path: Option<&str>,
    locale: Locale,
) -> Result<TouchpadMetricsSnapshot, String> {
    set_touchpad_trace_at(&SilentInputPaths::system(), path, locale)
}
