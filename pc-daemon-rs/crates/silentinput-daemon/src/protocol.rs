use std::collections::VecDeque;
use std::sync::Arc;
use std::time::Duration;

use evdev::{EventType, InputEvent, Key, RelativeAxisType};
use serde_json::{json, Map, Value};
use silentinput_core::acl::is_localhost_ip;
use silentinput_core::config::{constant_time_token_eq, unix_timestamp_secs, SilentInputConfig};
use silentinput_core::keymap::{lookup_char, normalize_line_endings};

use crate::auth_limiter::{AuthRateLimiter, AUTH_LOCKOUT_SECS};
use crate::input::{
    ClipboardBackup, ClipboardReadResult, InputController, TouchContact, TOUCHPAD_MAX_SLOTS,
    TOUCHPAD_MAX_X,
};
use crate::touchpad_pacer::TouchpadPacer;
use crate::udp_mouse::UdpSessionRegistry;

pub const DAEMON_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const MAX_PENDING_PASTE_TASKS: usize = 16;

struct PasteJob {
    input: Arc<dyn InputController>,
    content: String,
    paste_mode: String,
    enter_after: bool,
    restore_clipboard: bool,
}

#[derive(Default)]
struct PasteQueueInner {
    queue: VecDeque<PasteJob>,
    in_flight: usize,
    worker_running: bool,
}

/// Strictly FIFO bounded queue for text injection & coalesced clipboard backup/restore across bursts.
pub struct PasteCoordinator {
    max_pending: usize,
    state: std::sync::Mutex<PasteQueueInner>,
}

impl PasteCoordinator {
    pub fn new() -> Arc<Self> {
        Self::with_capacity(MAX_PENDING_PASTE_TASKS)
    }

    pub fn with_capacity(max_pending: usize) -> Arc<Self> {
        Arc::new(Self {
            max_pending,
            state: std::sync::Mutex::new(PasteQueueInner::default()),
        })
    }

    fn try_enqueue(self: &Arc<Self>, job: PasteJob) -> bool {
        let should_spawn = {
            let mut inner = self.state.lock().unwrap_or_else(|e| e.into_inner());
            if inner.in_flight + inner.queue.len() >= self.max_pending {
                return false;
            }
            inner.queue.push_back(job);
            if inner.worker_running {
                false
            } else {
                inner.worker_running = true;
                true
            }
        };
        if should_spawn {
            let coord = Arc::clone(self);
            tokio::spawn(run_paste_worker(coord));
        }
        true
    }
}

async fn run_paste_worker(coord: Arc<PasteCoordinator>) {
    let mut active_backup: Option<ClipboardBackup> = None;
    let mut backup_taken = false;
    let mut clipboard_dirty = false;
    let mut last_copied_content: Option<String> = None;

    loop {
        let maybe_job = {
            let mut inner = coord.state.lock().unwrap_or_else(|e| e.into_inner());
            if let Some(job) = inner.queue.pop_front() {
                inner.in_flight = 1;
                Some(job)
            } else {
                inner.in_flight = 0;
                inner.worker_running = false;
                None
            }
        };
        let Some(job) = maybe_job else {
            break;
        };

        if job.paste_mode == "keys" {
            let normalized = normalize_line_endings(&job.content);
            println!(
                "[SilentInput] Direct typing {} chars via virtual hardware keyboard",
                normalized.chars().count()
            );
            let ends_with_unicode = normalized
                .chars()
                .last()
                .is_some_and(|ch| lookup_char(ch).is_none() && job.input.is_graphical_session());
            job.input.type_text(&normalized).await;
            if job.enter_after {
                tokio::time::sleep(Duration::from_millis(if ends_with_unicode {
                    40
                } else {
                    15
                }))
                .await;
                job.input.emit_key_combination("enter").await;
            }
            continue;
        }

        println!(
            "[SilentInput] Injecting {} chars via clipboard (mode: {}, enter: {})",
            job.content.chars().count(),
            job.paste_mode,
            job.enter_after
        );
        if job.restore_clipboard {
            if !backup_taken {
                active_backup = job.input.backup_clipboard().await;
                backup_taken = true;
            }
        } else {
            active_backup = None;
            backup_taken = false;
        }

        if job.input.copy_clipboard(&job.content).await {
            clipboard_dirty = true;
            last_copied_content = Some(job.content.clone());
            tokio::time::sleep(Duration::from_millis(60)).await;
            if job.paste_mode == "gui" {
                job.input.emit_key_combination("ctrl+v").await;
            } else {
                job.input.emit_key_combination("ctrl+shift+v").await;
            }
            if job.enter_after {
                tokio::time::sleep(Duration::from_millis(40)).await;
                job.input.emit_key_combination("enter").await;
            }
        } else {
            eprintln!("[SilentInput] Aborting paste shortcut because clipboard write failed.");
        }

        if backup_taken {
            tokio::time::sleep(Duration::from_millis(300)).await;
            let burst_continues = {
                let inner = coord.state.lock().unwrap_or_else(|e| e.into_inner());
                inner
                    .queue
                    .front()
                    .is_some_and(|next| next.paste_mode != "keys" && next.restore_clipboard)
            };
            if burst_continues {
                continue;
            }
            if clipboard_dirty {
                if let Some(prev) = active_backup.take() {
                    let unchanged_text = matches!(
                        &prev,
                        ClipboardBackup::Text(s) if last_copied_content.as_deref() == Some(s.as_str())
                    );
                    if !unchanged_text {
                        let _ = job.input.restore_clipboard_backup(&prev).await;
                    }
                }
            }
            backup_taken = false;
            clipboard_dirty = false;
            last_copied_content = None;
        } else {
            let another_clipboard_queued = {
                let inner = coord.state.lock().unwrap_or_else(|e| e.into_inner());
                inner
                    .queue
                    .front()
                    .is_some_and(|next| next.paste_mode != "keys")
            };
            if another_clipboard_queued && clipboard_dirty {
                tokio::time::sleep(Duration::from_millis(220)).await;
            }
        }
    }
}

pub fn message_needs_config_refresh(msg: &str) -> bool {
    msg.contains("get_clipboard")
        || msg.contains("\"paste\"")
        || msg.contains("\"text\"")
        || (msg.contains("\"type\"")
            && !msg.contains("\"touchpad\"")
            && !msg.contains("\"mouse\"")
            && !msg.contains("\"ping\"")
            && !msg.contains("\"key\""))
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProcessOutcome {
    pub authenticated: bool,
    pub should_close: bool,
    pub reply: Option<String>,
    pub udp_session_id: Option<u64>,
}

impl ProcessOutcome {
    fn plain(authenticated: bool, should_close: bool, reply: Option<String>) -> Self {
        Self {
            authenticated,
            should_close,
            reply,
            udp_session_id: None,
        }
    }
}

pub fn safe_round_int(value: Option<&Value>) -> i32 {
    let Some(v) = value else {
        return 0;
    };
    if v.is_null() || v.is_boolean() {
        return 0;
    }
    let num = if let Some(n) = v.as_f64() {
        n
    } else if let Some(s) = v.as_str() {
        match s.trim().parse::<f64>() {
            Ok(parsed) => parsed,
            Err(_) => return 0,
        }
    } else {
        return 0;
    };

    if !num.is_finite() {
        return 0;
    }
    let rounded = num.round();
    if rounded >= i32::MAX as f64 {
        i32::MAX
    } else if rounded <= i32::MIN as f64 {
        i32::MIN
    } else {
        rounded as i32
    }
}

pub fn json_truthy(value: Option<&Value>) -> bool {
    let Some(v) = value else {
        return false;
    };
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().is_some_and(|x| x != 0.0 && !x.is_nan()),
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(m) => !m.is_empty(),
    }
}

pub struct SessionContext<'a> {
    pub authenticated: bool,
    pub config: &'a SilentInputConfig,
    pub peer_ip: &'a str,
    pub conn_id: u64,
    pub auth_limiter: &'a AuthRateLimiter,
    pub input: Arc<dyn InputController>,
    pub paste_coordinator: Arc<PasteCoordinator>,
    pub udp_registry: Option<&'a UdpSessionRegistry>,
    pub udp_session_id: Option<u64>,
    pub touchpad_pacer: Option<&'a TouchpadPacer>,
}

pub async fn process_message(msg_str: &str, ctx: SessionContext<'_>) -> ProcessOutcome {
    let trimmed = msg_str.trim();
    if trimmed.is_empty() || !trimmed.starts_with('{') {
        return ProcessOutcome::plain(ctx.authenticated, false, None);
    }

    let Ok(Value::Object(map)) = serde_json::from_str::<Value>(trimmed) else {
        return ProcessOutcome::plain(ctx.authenticated, false, None);
    };

    let Some(msg_type) = map.get("type").and_then(|v| v.as_str()) else {
        return ProcessOutcome::plain(ctx.authenticated, false, None);
    };

    if msg_type == "ping" {
        let mut resp = Map::new();
        resp.insert("type".to_string(), json!("pong"));
        resp.insert("time".to_string(), json!(unix_timestamp_secs()));
        if let Some(t_val) = map.get("t") {
            resp.insert("t".to_string(), t_val.clone());
        }
        return ProcessOutcome::plain(ctx.authenticated, false, Some(Value::Object(resp).to_string()));
    }

    if msg_type == "get_status" {
        let reply = json!({
            "type": "status",
            "version": DAEMON_VERSION,
            "authenticated": ctx.authenticated,
            "access_control_mode": ctx.config.access_control_mode,
            "unicode_direct_typing": ctx.input.is_graphical_session(),
            "hi_res_wheel": true,
            "native_touchpad": ctx.input.has_touchpad_device(),
            "touchpad_max": TOUCHPAD_MAX_X,
        });
        return ProcessOutcome::plain(ctx.authenticated, false, Some(reply.to_string()));
    }

    if msg_type == "auth" {
        if ctx.authenticated {
            let reply = json!({
                "type": "auth_result",
                "status": "ok",
                "message": "Authenticated",
                "unicode_direct_typing": ctx.input.is_graphical_session(),
                "hi_res_wheel": true,
                "native_touchpad": ctx.input.has_touchpad_device(),
                "touchpad_max": TOUCHPAD_MAX_X,
            });
            return ProcessOutcome::plain(true, false, Some(reply.to_string()));
        }

        if ctx.auth_limiter.is_locked(ctx.peer_ip) {
            let reply = json!({
                "type": "auth_result",
                "status": "fail",
                "message": "Too many failed attempts. Try again later.",
            });
            return ProcessOutcome::plain(false, true, Some(reply.to_string()));
        }

        let token = map.get("token").and_then(|v| v.as_str()).unwrap_or("");
        if silentinput_core::config::is_valid_strong_token(token)
            && silentinput_core::config::is_valid_strong_token(&ctx.config.auth_token)
            && constant_time_token_eq(token, &ctx.config.auth_token)
        {
            ctx.auth_limiter.clear(ctx.peer_ip);
            println!("[SilentInput] Authentication SUCCESS via auth token");
            let mut reply = json!({
                "type": "auth_result",
                "status": "ok",
                "message": "Authenticated",
                "unicode_direct_typing": ctx.input.is_graphical_session(),
                "hi_res_wheel": true,
                "native_touchpad": ctx.input.has_touchpad_device(),
                "touchpad_max": TOUCHPAD_MAX_X,
            });
            let mut created_udp_id = None;
            if !is_localhost_ip(ctx.peer_ip) {
                if let Some(creds) = ctx
                    .udp_registry
                    .and_then(|r| r.create_session(ctx.peer_ip, ctx.conn_id))
                {
                    if let Some(obj) = reply.as_object_mut() {
                        obj.insert("udp_port".to_string(), json!(creds.port));
                        obj.insert("udp_session_id".to_string(), json!(creds.session_id_hex));
                        obj.insert("udp_key".to_string(), json!(creds.key_b64));
                    }
                    created_udp_id = Some(creds.session_id);
                }
            }
            return ProcessOutcome {
                authenticated: true,
                should_close: false,
                reply: Some(reply.to_string()),
                udp_session_id: created_udp_id,
            };
        }

        let locked_now = ctx.auth_limiter.record_failure(ctx.peer_ip);
        let peer_display = if ctx.peer_ip.is_empty() {
            "unknown"
        } else {
            ctx.peer_ip
        };
        if locked_now {
            println!(
                "[SilentInput] Authentication FAILED from {peer_display} (rate-limited for {AUTH_LOCKOUT_SECS}s)"
            );
        } else {
            println!("[SilentInput] Authentication FAILED from {peer_display}");
        }
        let reply_msg = if locked_now {
            "Too many failed attempts. Try again later."
        } else {
            "Invalid token"
        };
        let reply = json!({
            "type": "auth_result",
            "status": "fail",
            "message": reply_msg,
        });
        return ProcessOutcome::plain(false, locked_now, Some(reply.to_string()));
    }

    if !ctx.authenticated {
        println!("[SilentInput] Blocked unauthenticated command '{msg_type}'");
        let reply = json!({
            "type": "auth_required",
            "status": "unauthorized",
            "message": "Authentication required. Please send token.",
        });
        return ProcessOutcome::plain(false, false, Some(reply.to_string()));
    }

    match msg_type {
        "paste" | "text" | "type" => {
            let Some(content) = map.get("content").and_then(|v| v.as_str()) else {
                return ProcessOutcome::plain(true, false, None);
            };
            let content = content.to_string();
            let enter_after = json_truthy(map.get("enter"));
            let mode = map
                .get("mode")
                .and_then(|v| v.as_str())
                .unwrap_or("terminal");
            let paste_mode = map
                .get("paste_mode")
                .and_then(|v| v.as_str())
                .unwrap_or(mode)
                .to_string();

            let job = PasteJob {
                input: Arc::clone(&ctx.input),
                content,
                paste_mode,
                enter_after,
                restore_clipboard: ctx.config.restore_clipboard,
            };
            if !ctx.paste_coordinator.try_enqueue(job) {
                eprintln!(
                    "[SilentInput] Dropping paste/type command: background input queue is full."
                );
                let reply = json!({
                    "type": "paste_result",
                    "status": "busy",
                    "message": "Input queue full, please slow down.",
                });
                return ProcessOutcome::plain(true, false, Some(reply.to_string()));
            }
        }
        "get_clipboard" => {
            if !ctx.config.allow_clipboard_read {
                let reply = json!({
                    "type": "clipboard_content",
                    "status": "disabled",
                    "message": "Clipboard sharing is disabled on PC",
                });
                return ProcessOutcome::plain(true, false, Some(reply.to_string()));
            }
            let reply = match ctx.input.read_clipboard_for_pull().await {
                ClipboardReadResult::Text { content, truncated } => json!({
                    "type": "clipboard_content",
                    "status": "ok",
                    "content": content,
                    "truncated": truncated,
                }),
                ClipboardReadResult::Empty => json!({
                    "type": "clipboard_content",
                    "status": "empty",
                    "message": "PC clipboard is empty or non-text",
                }),
                ClipboardReadResult::Unavailable => json!({
                    "type": "clipboard_content",
                    "status": "unavailable",
                    "message": "Clipboard tool unavailable on PC",
                }),
            };
            return ProcessOutcome::plain(true, false, Some(reply.to_string()));
        }
        "key" => {
            if let Some(key_str) = map.get("key").and_then(|v| v.as_str()) {
                if !key_str.is_empty() {
                    // Never log literal key strings so password keystrokes stay out of journald.
                    let action = map.get("action").and_then(|v| v.as_str()).unwrap_or("tap");
                    match action {
                        "down" => ctx.input.set_key_hold(key_str, true, ctx.conn_id).await,
                        "up" => ctx.input.set_key_hold(key_str, false, ctx.conn_id).await,
                        _ => ctx.input.emit_key_combination(key_str).await,
                    }
                }
            }
        }
        "mouse" if ctx.input.ensure_ready(false) => {
            let action = map.get("action").and_then(|v| v.as_str()).unwrap_or("");
            if matches!(
                action,
                "click_left" | "click_right" | "down_left" | "up_left" | "down_right" | "up_right"
            ) {
                let udp_seq = map.get("udp_seq").and_then(|v| v.as_u64()).unwrap_or(0);
                if udp_seq > 0 {
                    if let (Some(reg), Some(sid)) = (ctx.udp_registry, ctx.udp_session_id) {
                        reg.wait_for_applied_seq(sid, udp_seq, Duration::from_millis(25))
                            .await;
                    }
                }
            }
            match action {
                "click_left" => {
                    let btn = Key::BTN_LEFT.code();
                    if ctx
                        .input
                        .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 1)])
                    {
                        ctx.input.track_mouse_button(btn, true, ctx.conn_id);
                        tokio::time::sleep(Duration::from_millis(8)).await;
                        ctx.input
                            .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 0)]);
                    }
                    ctx.input.track_mouse_button(btn, false, ctx.conn_id);
                }
                "click_right" => {
                    let btn = Key::BTN_RIGHT.code();
                    if ctx
                        .input
                        .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 1)])
                    {
                        ctx.input.track_mouse_button(btn, true, ctx.conn_id);
                        tokio::time::sleep(Duration::from_millis(8)).await;
                        ctx.input
                            .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 0)]);
                    }
                    ctx.input.track_mouse_button(btn, false, ctx.conn_id);
                }
                "down_left" => {
                    let btn = Key::BTN_LEFT.code();
                    if ctx
                        .input
                        .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 1)])
                    {
                        ctx.input.track_mouse_button(btn, true, ctx.conn_id);
                    }
                }
                "up_left" => {
                    let btn = Key::BTN_LEFT.code();
                    ctx.input
                        .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 0)]);
                    ctx.input.track_mouse_button(btn, false, ctx.conn_id);
                }
                "down_right" => {
                    let btn = Key::BTN_RIGHT.code();
                    if ctx
                        .input
                        .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 1)])
                    {
                        ctx.input.track_mouse_button(btn, true, ctx.conn_id);
                    }
                }
                "up_right" => {
                    let btn = Key::BTN_RIGHT.code();
                    ctx.input
                        .emit_uinput_events(&[InputEvent::new(EventType::KEY, btn, 0)]);
                    ctx.input.track_mouse_button(btn, false, ctx.conn_id);
                }
                _ => {
                    let mut events = Vec::new();
                    let mut btn_updates: Vec<(u16, bool)> = Vec::new();
                    let vx = safe_round_int(map.get("dx"));
                    let vy = safe_round_int(map.get("dy"));
                    let vw_hi = safe_round_int(map.get("wheel_hi"));
                    let vw = safe_round_int(map.get("wheel"));
                    let vhw_hi = safe_round_int(map.get("hwheel_hi"));
                    let vhw = safe_round_int(map.get("hwheel"));

                    if vx != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_X.0,
                            vx,
                        ));
                    }
                    if vy != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_Y.0,
                            vy,
                        ));
                    }
                    if vw_hi != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_WHEEL_HI_RES.0,
                            vw_hi,
                        ));
                        let detents = ctx.input.take_wheel_detents(ctx.conn_id, vw_hi);
                        if detents != 0 {
                            events.push(InputEvent::new(
                                EventType::RELATIVE,
                                RelativeAxisType::REL_WHEEL.0,
                                detents,
                            ));
                        }
                    } else if vw != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_WHEEL.0,
                            vw,
                        ));
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_WHEEL_HI_RES.0,
                            vw.saturating_mul(120),
                        ));
                    }
                    if vhw_hi != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_HWHEEL_HI_RES.0,
                            vhw_hi,
                        ));
                        let detents = ctx.input.take_hwheel_detents(ctx.conn_id, vhw_hi);
                        if detents != 0 {
                            events.push(InputEvent::new(
                                EventType::RELATIVE,
                                RelativeAxisType::REL_HWHEEL.0,
                                detents,
                            ));
                        }
                    } else if vhw != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_HWHEEL.0,
                            vhw,
                        ));
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_HWHEEL_HI_RES.0,
                            vhw.saturating_mul(120),
                        ));
                    }
                    if let Some(val) = map.get("btn_left") {
                        let pressed = json_truthy(Some(val));
                        let btn = Key::BTN_LEFT.code();
                        events.push(InputEvent::new(
                            EventType::KEY,
                            btn,
                            if pressed { 1 } else { 0 },
                        ));
                        btn_updates.push((btn, pressed));
                    }
                    if let Some(val) = map.get("btn_right") {
                        let pressed = json_truthy(Some(val));
                        let btn = Key::BTN_RIGHT.code();
                        events.push(InputEvent::new(
                            EventType::KEY,
                            btn,
                            if pressed { 1 } else { 0 },
                        ));
                        btn_updates.push((btn, pressed));
                    }
                    if !events.is_empty() {
                        let emitted = ctx.input.emit_uinput_events(&events);
                        for (btn, is_pressed) in btn_updates {
                            if is_pressed {
                                if emitted {
                                    ctx.input.track_mouse_button(btn, true, ctx.conn_id);
                                }
                            } else {
                                ctx.input.track_mouse_button(btn, false, ctx.conn_id);
                            }
                        }
                    }
                }
            }
        }
        "touchpad" => {
            if let Some(arr) = map.get("c").and_then(|v| v.as_array()) {
                let mut contacts = Vec::with_capacity(arr.len().min(TOUCHPAD_MAX_SLOTS));
                for entry in arr.iter().take(TOUCHPAD_MAX_SLOTS) {
                    if let Some(tuple) = entry.as_array() {
                        if tuple.len() >= 3 {
                            let id = safe_round_int(tuple.first()).clamp(0, u16::MAX as i32) as u16;
                            let x = safe_round_int(tuple.get(1)).clamp(0, u16::MAX as i32) as u16;
                            let y = safe_round_int(tuple.get(2)).clamp(0, u16::MAX as i32) as u16;
                            contacts.push(TouchContact {
                                pointer_id: id,
                                x,
                                y,
                            });
                        }
                    }
                }
                let client_ts_us = map.get("t").and_then(|v| v.as_u64()).map(|v| v as u32);
                let is_bt = ctx.peer_ip.starts_with("Bluetooth");
                let is_usb = !is_bt && is_localhost_ip(ctx.peer_ip);
                if let Some(pacer) = ctx.touchpad_pacer {
                    let now_us = crate::touchpad_pacer::monotonic_us();
                    if is_usb || is_bt {
                        let transport = if is_bt { "bluetooth" } else { "usb" };
                        pacer.telemetry().record_rx(
                            transport,
                            ctx.conn_id,
                            0,
                            client_ts_us,
                            now_us,
                            &contacts,
                        );
                        pacer.telemetry().record_tx(ctx.conn_id, now_us, &contacts);
                        ctx.input.apply_touchpad_frame(ctx.conn_id, &contacts);
                    } else {
                        pacer.telemetry().record_rx(
                            "lan_tcp",
                            ctx.conn_id,
                            0,
                            client_ts_us,
                            now_us,
                            &contacts,
                        );
                        pacer.push_frame(ctx.conn_id, contacts, client_ts_us);
                    }
                } else {
                    ctx.input.apply_touchpad_frame(ctx.conn_id, &contacts);
                }
            }
        }
        _ => {}
    }

    ProcessOutcome::plain(ctx.authenticated, false, None)
}
