use std::process::Stdio;
use std::time::Duration;

use silentinput_core::keymap::{
    clipboard_read_candidates_for_session, detect_session_capabilities, detect_wayland_env,
    detect_x11_env,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::process::Command;

use super::SystemInputController;

pub const MAX_PULL_CLIPBOARD_BYTES: usize = 256 * 1024;
pub const MAX_BACKUP_CLIPBOARD_BYTES: usize = 8 * 1024 * 1024;
const CLIPBOARD_READ_TIMEOUT_MS: u64 = 500;
pub(super) const CLIPBOARD_BACKUP_READ_TIMEOUT_MS: u64 = 800;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardReadResult {
    Text { content: String, truncated: bool },
    Empty,
    Unavailable,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClipboardBackup {
    Empty,
    Text(String),
    Typed { mime: String, data: Vec<u8> },
}

/// Decodes up to `max_bytes` of UTF-8 text without splitting multi-byte codepoints.
pub fn decode_utf8_prefix_safe(raw: &[u8], max_bytes: usize) -> Option<(String, bool)> {
    if raw.is_empty() || max_bytes == 0 {
        return None;
    }
    let truncated = raw.len() > max_bytes;
    let slice = if truncated { &raw[..max_bytes] } else { raw };
    match std::str::from_utf8(slice) {
        Ok(text) => {
            if text.is_empty() {
                None
            } else {
                Some((text.to_string(), truncated))
            }
        }
        Err(err) => {
            if truncated && err.error_len().is_none() {
                let valid = err.valid_up_to();
                if valid == 0 {
                    return None;
                }
                std::str::from_utf8(&slice[..valid])
                    .ok()
                    .map(|s| (s.to_string(), true))
            } else {
                None
            }
        }
    }
}

pub(super) type ClipboardSessionInfo = (bool, bool, Vec<(String, String)>);

pub(super) fn resolve_clipboard_session() -> Option<ClipboardSessionInfo> {
    let (has_wayland, has_x11) = detect_session_capabilities();
    if !has_wayland && !has_x11 {
        return None;
    }
    let mut env_vars = Vec::new();
    if has_wayland {
        env_vars.extend(detect_wayland_env());
    }
    if has_x11 {
        env_vars.extend(detect_x11_env());
    }
    Some((has_wayland, has_x11, env_vars))
}

impl SystemInputController {
    pub(super) async fn read_clipboard_with_limit(&self, max_bytes: usize) -> ClipboardReadResult {
        let Some((has_wayland, has_x11, env_vars)) = resolve_clipboard_session() else {
            return ClipboardReadResult::Unavailable;
        };
        let timeout_ms = if max_bytes > MAX_PULL_CLIPBOARD_BYTES {
            CLIPBOARD_BACKUP_READ_TIMEOUT_MS
        } else {
            CLIPBOARD_READ_TIMEOUT_MS
        };
        let candidates = clipboard_read_candidates_for_session(has_wayland, has_x11);
        let mut had_tool = false;
        for (bin, args) in &candidates {
            match read_raw_clipboard_bytes_with_tool(bin, args, &env_vars, max_bytes, timeout_ms)
                .await
            {
                RawReadOutcome::Bytes { data, .. } => {
                    match decode_utf8_prefix_safe(&data, max_bytes) {
                        Some((content, truncated)) => {
                            return ClipboardReadResult::Text { content, truncated };
                        }
                        None => {
                            had_tool = true;
                        }
                    }
                }
                RawReadOutcome::Empty => {
                    had_tool = true;
                }
                RawReadOutcome::MissingOrTimedOut => {}
            }
        }
        if had_tool {
            ClipboardReadResult::Empty
        } else {
            ClipboardReadResult::Unavailable
        }
    }
}

pub(super) enum RawReadOutcome {
    Bytes { data: Vec<u8>, truncated: bool },
    Empty,
    MissingOrTimedOut,
}

pub(super) enum ListTypesOutcome {
    Offered(Vec<String>),
    Empty,
    Unavailable,
}

pub(super) async fn list_clipboard_types_with_tools(
    candidates: &[(&'static str, Vec<&'static str>)],
    env_vars: &[(String, String)],
) -> ListTypesOutcome {
    let mut had_tool = false;
    for (bin, args) in candidates {
        match read_raw_clipboard_bytes_with_tool(bin, args, env_vars, 64 * 1024, CLIPBOARD_READ_TIMEOUT_MS)
            .await
        {
            RawReadOutcome::Bytes { data, .. } => {
                let text = String::from_utf8_lossy(&data);
                let types: Vec<String> = text
                    .lines()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(ToOwned::to_owned)
                    .collect();
                if types.is_empty() {
                    had_tool = true;
                } else {
                    return ListTypesOutcome::Offered(types);
                }
            }
            RawReadOutcome::Empty => {
                had_tool = true;
            }
            RawReadOutcome::MissingOrTimedOut => {}
        }
    }
    if had_tool {
        ListTypesOutcome::Empty
    } else {
        ListTypesOutcome::Unavailable
    }
}

pub(super) async fn read_raw_clipboard_bytes_with_tool(
    bin: &str,
    args: &[&str],
    env_vars: &[(String, String)],
    max_bytes: usize,
    timeout_ms: u64,
) -> RawReadOutcome {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    for (k, v) in env_vars {
        cmd.env(k, v);
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(_) => return RawReadOutcome::MissingOrTimedOut,
    };
    let Some(stdout) = child.stdout.take() else {
        return RawReadOutcome::Empty;
    };

    let read_fut = async {
        let mut buf = Vec::new();
        let mut limited = stdout.take((max_bytes + 1) as u64);
        if limited.read_to_end(&mut buf).await.is_err() {
            return RawReadOutcome::Empty;
        }
        drop(limited);
        let truncated = buf.len() > max_bytes;
        if truncated {
            let _ = child.kill().await;
            let _ = child.wait().await;
            buf.truncate(max_bytes);
        } else {
            let Ok(status) = child.wait().await else {
                return RawReadOutcome::Empty;
            };
            if !status.success() {
                return RawReadOutcome::Empty;
            }
        }
        if buf.is_empty() {
            RawReadOutcome::Empty
        } else {
            RawReadOutcome::Bytes {
                data: buf,
                truncated,
            }
        }
    };

    match tokio::time::timeout(Duration::from_millis(timeout_ms), read_fut).await {
        Ok(res) => res,
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            RawReadOutcome::MissingOrTimedOut
        }
    }
}

pub(super) async fn write_clipboard_bytes_with_tool(
    bin: &str,
    args: &[&str],
    env_vars: &[(String, String)],
    bytes: Option<&[u8]>,
) -> bool {
    let mut cmd = Command::new(bin);
    cmd.args(args)
        .stdin(if bytes.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    for (k, v) in env_vars {
        cmd.env(k, v);
    }

    let mut child = match cmd.spawn() {
        Ok(c) => c,
        Err(err) => {
            if err.kind() != std::io::ErrorKind::NotFound {
                eprintln!("[SilentInput] Error spawning clipboard tool '{bin}': {err}");
            }
            return false;
        }
    };

    if let (Some(payload), Some(mut stdin)) = (bytes, child.stdin.take()) {
        if let Err(err) = stdin.write_all(payload).await {
            eprintln!("[SilentInput] Error writing to '{bin}' stdin: {err}");
            let _ = child.kill().await;
            return false;
        }
        let _ = stdin.shutdown().await;
        drop(stdin);
    }

    match tokio::time::timeout(Duration::from_secs(2), child.wait()).await {
        Ok(Ok(status)) if status.success() => true,
        Ok(Ok(status)) => {
            eprintln!("[SilentInput] Clipboard tool '{bin}' exited with {status}");
            false
        }
        Ok(Err(err)) => {
            eprintln!("[SilentInput] Error waiting for '{bin}': {err}");
            false
        }
        Err(_) => {
            let _ = child.kill().await;
            let _ = child.wait().await;
            eprintln!("[SilentInput] Clipboard tool '{bin}' timed out");
            false
        }
    }
}

