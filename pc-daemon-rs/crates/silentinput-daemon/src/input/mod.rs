mod clipboard;
mod touchpad;
#[cfg(test)]
mod tests;

pub use clipboard::{
    decode_utf8_prefix_safe, ClipboardBackup, ClipboardReadResult, MAX_BACKUP_CLIPBOARD_BYTES,
    MAX_PULL_CLIPBOARD_BYTES,
};
use clipboard::{
    list_clipboard_types_with_tools, read_raw_clipboard_bytes_with_tool, resolve_clipboard_session,
    write_clipboard_bytes_with_tool, ListTypesOutcome, RawReadOutcome,
    CLIPBOARD_BACKUP_READ_TIMEOUT_MS,
};
pub use touchpad::{
    TouchContact, TouchpadMtState, TOUCHPAD_MAX_SLOTS, TOUCHPAD_MAX_X, TOUCHPAD_MAX_Y,
    TOUCHPAD_RES,
};

use std::collections::{HashMap, HashSet};
use std::future::Future;
use std::pin::Pin;
use std::process::Stdio;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use evdev::uinput::{VirtualDevice, VirtualDeviceBuilder};
use evdev::{
    AbsInfo, AbsoluteAxisType, AttributeSet, BusType, EventType, InputEvent, InputId, Key,
    PropType, RelativeAxisType, UinputAbsSetup,
};
use silentinput_core::keymap::{
    all_registered_keys, build_wtype_args, build_xdotool_args,
    clipboard_candidates_for_session, clipboard_clear_candidates_for_session,
    clipboard_list_types_candidates_for_session, clipboard_read_typed_candidates_for_session,
    clipboard_write_typed_candidates_for_session, detect_session_capabilities,
    detect_wayland_env, detect_x11_env, has_graphical_session, lookup_char,
    normalize_line_endings, resolve_key_combination, select_clipboard_backup_mime,
    BackupMimeTarget,
};
use tokio::process::Command;

pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

pub trait InputController: Send + Sync {
    fn ensure_ready(&self, log_failure: bool) -> bool;
    fn has_uinput_device(&self) -> bool;
    fn has_touchpad_device(&self) -> bool {
        false
    }
    fn ensure_touchpad_ready(&self, _log_failure: bool) -> bool {
        false
    }
    fn apply_touchpad_frame(&self, _conn_id: u64, _contacts: &[TouchContact]) -> bool {
        false
    }
    fn release_connection_touchpad(&self, _conn_id: u64) {}
    fn is_graphical_session(&self) -> bool;
    fn emit_key_combination<'a>(&'a self, combo: &'a str) -> BoxFuture<'a, ()>;
    fn set_key_hold<'a>(&'a self, combo: &'a str, pressed: bool, conn_id: u64) -> BoxFuture<'a, ()>;
    fn type_text<'a>(&'a self, text: &'a str) -> BoxFuture<'a, bool>;
    fn copy_clipboard<'a>(&'a self, text: &'a str) -> BoxFuture<'a, bool>;
    fn read_clipboard<'a>(&'a self) -> BoxFuture<'a, Option<String>> {
        Box::pin(async { None })
    }
    fn backup_clipboard<'a>(&'a self) -> BoxFuture<'a, Option<ClipboardBackup>> {
        Box::pin(async move { self.read_clipboard().await.map(ClipboardBackup::Text) })
    }
    fn restore_clipboard_backup<'a>(&'a self, backup: &'a ClipboardBackup) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            match backup {
                ClipboardBackup::Text(text) => self.copy_clipboard(text).await,
                ClipboardBackup::Empty | ClipboardBackup::Typed { .. } => true,
            }
        })
    }
    fn read_clipboard_for_pull<'a>(&'a self) -> BoxFuture<'a, ClipboardReadResult> {
        Box::pin(async move {
            match self.read_clipboard().await {
                Some(content) => match decode_utf8_prefix_safe(content.as_bytes(), MAX_PULL_CLIPBOARD_BYTES) {
                    Some((text, truncated)) => ClipboardReadResult::Text {
                        content: text,
                        truncated,
                    },
                    None => ClipboardReadResult::Empty,
                },
                None => ClipboardReadResult::Empty,
            }
        })
    }
    fn emit_uinput_events(&self, events: &[InputEvent]) -> bool;
    fn track_mouse_button(&self, btn_code: u16, pressed: bool, conn_id: u64);
    fn release_connection_buttons(&self, conn_id: u64);
    fn take_wheel_detents(&self, _conn_id: u64, delta_hi: i32) -> i32 {
        delta_hi / 120
    }
    fn take_hwheel_detents(&self, _conn_id: u64, delta_hi: i32) -> i32 {
        delta_hi / 120
    }
}

pub const WHEEL_ACC_RESET_IDLE: Duration = Duration::from_millis(250);

fn push_axis_wheel_events(
    acc: &mut i32,
    raw_hi: i32,
    raw_detent: i32,
    hi_axis: u16,
    detent_axis: u16,
    events: &mut Vec<InputEvent>,
) {
    if raw_hi != 0 {
        events.push(InputEvent::new(EventType::RELATIVE, hi_axis, raw_hi));
        *acc = acc.saturating_add(raw_hi);
        let detents = *acc / 120;
        if detents != 0 {
            *acc -= detents * 120;
            events.push(InputEvent::new(EventType::RELATIVE, detent_axis, detents));
        }
    } else if raw_detent != 0 {
        events.push(InputEvent::new(EventType::RELATIVE, detent_axis, raw_detent));
        events.push(InputEvent::new(
            EventType::RELATIVE,
            hi_axis,
            raw_detent.saturating_mul(120),
        ));
    }
}

#[derive(Default)]
pub struct TimedWheelAcc {
    acc: i32,
    last_at: Option<std::time::Instant>,
}

impl TimedWheelAcc {
    fn reset_if_stale(&mut self, now: std::time::Instant) {
        if self
            .last_at
            .is_some_and(|prev| now.saturating_duration_since(prev) > WHEEL_ACC_RESET_IDLE)
        {
            self.acc = 0;
        }
        self.last_at = Some(now);
    }

    pub fn add_and_take_detents(&mut self, delta_hi: i32, now: std::time::Instant) -> i32 {
        self.reset_if_stale(now);
        self.acc = self.acc.saturating_add(delta_hi);
        let detents = self.acc / 120;
        if detents != 0 {
            self.acc -= detents * 120;
        }
        detents
    }

    pub fn push_wheel_events_at(
        &mut self,
        raw_hi: i32,
        raw_detent: i32,
        is_hwheel: bool,
        now: std::time::Instant,
        events: &mut Vec<InputEvent>,
    ) {
        let (hi_axis, detent_axis) = if is_hwheel {
            (
                RelativeAxisType::REL_HWHEEL_HI_RES.0,
                RelativeAxisType::REL_HWHEEL.0,
            )
        } else {
            (
                RelativeAxisType::REL_WHEEL_HI_RES.0,
                RelativeAxisType::REL_WHEEL.0,
            )
        };
        if raw_hi != 0 {
            self.reset_if_stale(now);
        }
        push_axis_wheel_events(&mut self.acc, raw_hi, raw_detent, hi_axis, detent_axis, events);
    }
}

#[derive(Default)]
struct UinputHolder {
    device: Option<VirtualDevice>,
    warned: bool,
}

#[derive(Default)]
struct TouchpadHolder {
    device: Option<VirtualDevice>,
    warned: bool,
    state: TouchpadMtState,
}

#[derive(Default)]
struct MouseHoldTracker {
    held: HashMap<u16, HashSet<u64>>,
    wheel_acc: HashMap<u64, TimedWheelAcc>,
    hwheel_acc: HashMap<u64, TimedWheelAcc>,
}

impl MouseHoldTracker {
    fn track(&mut self, btn_code: u16, pressed: bool, conn_id: u64) {
        if pressed {
            self.held.entry(btn_code).or_default().insert(conn_id);
        } else if let Some(holders) = self.held.get_mut(&btn_code) {
            holders.remove(&conn_id);
            if holders.is_empty() {
                self.held.remove(&btn_code);
            }
        }
    }

    fn accumulate_wheel(&mut self, conn_id: u64, delta_hi: i32) -> i32 {
        self.wheel_acc
            .entry(conn_id)
            .or_default()
            .add_and_take_detents(delta_hi, std::time::Instant::now())
    }

    fn accumulate_hwheel(&mut self, conn_id: u64, delta_hi: i32) -> i32 {
        self.hwheel_acc
            .entry(conn_id)
            .or_default()
            .add_and_take_detents(delta_hi, std::time::Instant::now())
    }

    fn release_connection(&mut self, conn_id: u64) -> Vec<u16> {
        self.wheel_acc.remove(&conn_id);
        self.hwheel_acc.remove(&conn_id);
        let mut to_release = Vec::new();
        let keys: Vec<u16> = self.held.keys().copied().collect();
        for code in keys {
            if let Some(holders) = self.held.get_mut(&code) {
                if holders.remove(&conn_id) && holders.is_empty() {
                    self.held.remove(&code);
                    to_release.push(code);
                }
            }
        }
        to_release
    }
}

pub struct SystemInputController {
    uinput: Mutex<UinputHolder>,
    touchpad: Mutex<TouchpadHolder>,
    mouse_tracker: Mutex<MouseHoldTracker>,
}

impl SystemInputController {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            uinput: Mutex::new(UinputHolder::default()),
            touchpad: Mutex::new(TouchpadHolder::default()),
            mouse_tracker: Mutex::new(MouseHoldTracker::default()),
        })
    }

    fn build_virtual_touchpad() -> Result<VirtualDevice, String> {
        let mut props = AttributeSet::<PropType>::new();
        props.insert(PropType::POINTER);

        let mut keys = AttributeSet::<Key>::new();
        keys.insert(Key::BTN_LEFT);
        keys.insert(Key::BTN_RIGHT);
        keys.insert(Key::BTN_TOUCH);
        keys.insert(Key::BTN_TOOL_FINGER);
        keys.insert(Key::BTN_TOOL_DOUBLETAP);
        keys.insert(Key::BTN_TOOL_TRIPLETAP);
        keys.insert(Key::BTN_TOOL_QUADTAP);
        keys.insert(Key::BTN_TOOL_QUINTTAP);

        let dev = VirtualDeviceBuilder::new()
            .map_err(|e| format!("Failed to open /dev/uinput: {e}"))?
            .name("SilentInput-Virtual-Touchpad")
            .input_id(InputId::new(BusType::BUS_VIRTUAL, 0x1D6B, 0x5170, 1))
            .with_properties(&props)
            .map_err(|e| format!("with_properties failed: {e}"))?
            .with_keys(&keys)
            .map_err(|e| format!("with_keys failed: {e}"))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisType::ABS_X,
                AbsInfo::new(0, 0, TOUCHPAD_MAX_X, 0, 0, TOUCHPAD_RES),
            ))
            .map_err(|e| format!("with_absolute_axis ABS_X failed: {e}"))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisType::ABS_Y,
                AbsInfo::new(0, 0, TOUCHPAD_MAX_Y, 0, 0, TOUCHPAD_RES),
            ))
            .map_err(|e| format!("with_absolute_axis ABS_Y failed: {e}"))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisType::ABS_MT_SLOT,
                AbsInfo::new(0, 0, (TOUCHPAD_MAX_SLOTS - 1) as i32, 0, 0, 0),
            ))
            .map_err(|e| format!("with_absolute_axis ABS_MT_SLOT failed: {e}"))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisType::ABS_MT_TRACKING_ID,
                AbsInfo::new(0, 0, 65535, 0, 0, 0),
            ))
            .map_err(|e| format!("with_absolute_axis ABS_MT_TRACKING_ID failed: {e}"))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisType::ABS_MT_POSITION_X,
                AbsInfo::new(0, 0, TOUCHPAD_MAX_X, 0, 0, TOUCHPAD_RES),
            ))
            .map_err(|e| format!("with_absolute_axis ABS_MT_POSITION_X failed: {e}"))?
            .with_absolute_axis(&UinputAbsSetup::new(
                AbsoluteAxisType::ABS_MT_POSITION_Y,
                AbsInfo::new(0, 0, TOUCHPAD_MAX_Y, 0, 0, TOUCHPAD_RES),
            ))
            .map_err(|e| format!("with_absolute_axis ABS_MT_POSITION_Y failed: {e}"))?
            .build()
            .map_err(|e| format!("VirtualDeviceBuilder build failed: {e}"))?;

        println!("[SilentInput] Kernel uinput native multi-touch touchpad created successfully.");
        Ok(dev)
    }

    fn emit_touchpad_events(&self, conn_id: u64, contacts: &[TouchContact], release_only: bool) -> bool {
        for attempt in 0..2 {
            let mut guard = self.touchpad.lock().unwrap_or_else(|e| e.into_inner());
            if guard.device.is_none() {
                match Self::build_virtual_touchpad() {
                    Ok(dev) => {
                        guard.device = Some(dev);
                        guard.warned = false;
                        guard.state.reset();
                    }
                    Err(_) => return false,
                }
            }
            let events = if release_only {
                guard.state.release_connection(conn_id)
            } else {
                guard.state.apply_frame(conn_id, contacts)
            };
            if events.is_empty() {
                return true;
            }
            if let Some(dev) = guard.device.as_mut() {
                match dev.emit(&events) {
                    Ok(()) => return true,
                    Err(err) => {
                        eprintln!(
                            "[SilentInput] Warning: touchpad uinput write failed ({err}), resetting virtual touchpad."
                        );
                        guard.device = None;
                        guard.state.reset();
                        if release_only || attempt == 1 {
                            return false;
                        }
                    }
                }
            }
        }
        false
    }

    fn build_virtual_device() -> Result<VirtualDevice, String> {
        let mut keys = AttributeSet::<Key>::new();
        let all_keys = all_registered_keys();
        let key_count = all_keys.len();
        for key in all_keys {
            keys.insert(key);
        }

        let mut rels = AttributeSet::<RelativeAxisType>::new();
        rels.insert(RelativeAxisType::REL_X);
        rels.insert(RelativeAxisType::REL_Y);
        rels.insert(RelativeAxisType::REL_WHEEL);
        rels.insert(RelativeAxisType::REL_WHEEL_HI_RES);
        rels.insert(RelativeAxisType::REL_HWHEEL);
        rels.insert(RelativeAxisType::REL_HWHEEL_HI_RES);

        let dev = VirtualDeviceBuilder::new()
            .map_err(|e| format!("Failed to open /dev/uinput: {e}"))?
            .name("SilentInput-Virtual-Device")
            .with_keys(&keys)
            .map_err(|e| format!("with_keys failed: {e}"))?
            .with_relative_axes(&rels)
            .map_err(|e| format!("with_relative_axes failed: {e}"))?
            .build()
            .map_err(|e| format!("VirtualDeviceBuilder build failed: {e}"))?;

        println!(
            "[SilentInput] Kernel uinput virtual hardware device created successfully ({key_count} keys supported)."
        );
        Ok(dev)
    }

    fn emit_char_sync(&self, key: Key, requires_shift: bool) -> Result<(), ()> {
        let mut press = Vec::with_capacity(2);
        if requires_shift {
            press.push(InputEvent::new(EventType::KEY, Key::KEY_LEFTSHIFT.code(), 1));
        }
        press.push(InputEvent::new(EventType::KEY, key.code(), 1));
        if !self.emit_uinput_events(&press) {
            return Err(());
        }
        Ok(())
    }

    fn release_char_sync(&self, key: Key, requires_shift: bool) -> bool {
        let mut release = Vec::with_capacity(2);
        release.push(InputEvent::new(EventType::KEY, key.code(), 0));
        if requires_shift {
            release.push(InputEvent::new(EventType::KEY, Key::KEY_LEFTSHIFT.code(), 0));
        }
        self.emit_uinput_events(&release)
    }
}

impl InputController for SystemInputController {
    fn ensure_ready(&self, log_failure: bool) -> bool {
        let mut guard = self.uinput.lock().unwrap_or_else(|e| e.into_inner());
        let primary_ready = if guard.device.is_some() {
            true
        } else {
            match Self::build_virtual_device() {
                Ok(dev) => {
                    guard.device = Some(dev);
                    guard.warned = false;
                    true
                }
                Err(err) => {
                    if log_failure && !guard.warned {
                        guard.warned = true;
                        eprintln!(
                            "[SilentInput] Warning: could not initialize kernel uinput ({err}). Will retry automatically."
                        );
                    }
                    false
                }
            }
        };
        drop(guard);
        let _ = self.ensure_touchpad_ready(log_failure);
        primary_ready
    }

    fn has_uinput_device(&self) -> bool {
        self.uinput
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .device
            .is_some()
    }

    fn has_touchpad_device(&self) -> bool {
        self.touchpad
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .device
            .is_some()
    }

    fn ensure_touchpad_ready(&self, log_failure: bool) -> bool {
        let mut guard = self.touchpad.lock().unwrap_or_else(|e| e.into_inner());
        if guard.device.is_some() {
            return true;
        }
        match Self::build_virtual_touchpad() {
            Ok(dev) => {
                guard.device = Some(dev);
                guard.warned = false;
                guard.state.reset();
                true
            }
            Err(err) => {
                if log_failure && !guard.warned {
                    guard.warned = true;
                    eprintln!(
                        "[SilentInput] Warning: could not initialize virtual touchpad ({err}). Native touchpad mode disabled."
                    );
                }
                false
            }
        }
    }

    fn apply_touchpad_frame(&self, conn_id: u64, contacts: &[TouchContact]) -> bool {
        self.emit_touchpad_events(conn_id, contacts, false)
    }

    fn release_connection_touchpad(&self, conn_id: u64) {
        let _ = self.emit_touchpad_events(conn_id, &[], true);
    }

    fn is_graphical_session(&self) -> bool {
        has_graphical_session()
    }

    fn emit_uinput_events(&self, events: &[InputEvent]) -> bool {
        for attempt in 0..2 {
            let mut guard = self.uinput.lock().unwrap_or_else(|e| e.into_inner());
            if guard.device.is_none() {
                match Self::build_virtual_device() {
                    Ok(dev) => {
                        guard.device = Some(dev);
                        guard.warned = false;
                    }
                    Err(_) => return false,
                }
            }
            if let Some(dev) = guard.device.as_mut() {
                match dev.emit(events) {
                    Ok(()) => return true,
                    Err(err) => {
                        eprintln!(
                            "[SilentInput] Warning: uinput write failed ({err}), resetting virtual device."
                        );
                        guard.device = None;
                        drop(guard);
                        self.mouse_tracker
                            .lock()
                            .unwrap_or_else(|e| e.into_inner())
                            .held
                            .clear();
                        if attempt == 0 {
                            continue;
                        }
                        return false;
                    }
                }
            }
        }
        false
    }

    fn emit_key_combination<'a>(&'a self, combo: &'a str) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if self.ensure_ready(false) {
                let Some(codes) = resolve_key_combination(combo) else {
                    eprintln!("[SilentInput] Warning: ignoring unknown key combination '{combo}'.");
                    return;
                };
                let press: Vec<InputEvent> = codes
                    .iter()
                    .map(|k| InputEvent::new(EventType::KEY, k.code(), 1))
                    .collect();
                if self.emit_uinput_events(&press) {
                    tokio::time::sleep(Duration::from_millis(8)).await;
                    let release: Vec<InputEvent> = codes
                        .iter()
                        .rev()
                        .map(|k| InputEvent::new(EventType::KEY, k.code(), 0))
                        .collect();
                    self.emit_uinput_events(&release);
                    return;
                }
            }

            let (has_wayland, has_x11) = detect_session_capabilities();
            let mut env_vars = Vec::new();
            if has_wayland {
                env_vars.extend(detect_wayland_env());
            }
            if has_x11 {
                env_vars.extend(detect_x11_env());
            }

            let mut candidates: Vec<(String, Vec<String>)> = Vec::new();
            if has_wayland || !has_x11 {
                let Some(wtype_args) = build_wtype_args(combo) else {
                    eprintln!("[SilentInput] Warning: ignoring invalid fallback key '{combo}'.");
                    return;
                };
                candidates.push(("wtype".to_string(), wtype_args));
            }
            if has_x11 {
                if let Some(xdotool_args) = build_xdotool_args(combo) {
                    candidates.push(("xdotool".to_string(), xdotool_args));
                }
            }

            if let Some(codes) = resolve_key_combination(combo) {
                let mut ydo_args = vec!["key".to_string()];
                for k in &codes {
                    ydo_args.push(format!("{}:1", k.code()));
                }
                for k in codes.iter().rev() {
                    ydo_args.push(format!("{}:0", k.code()));
                }
                candidates.push(("ydotool".to_string(), ydo_args));
            }

            for (bin, args) in candidates {
                let mut cmd = Command::new(&bin);
                cmd.args(&args)
                    .stdin(Stdio::null())
                    .stdout(Stdio::null())
                    .stderr(Stdio::null())
                    .kill_on_drop(true);
                for (k, v) in &env_vars {
                    cmd.env(k, v);
                }
                if let Ok(mut child) = cmd.spawn() {
                    if let Ok(Ok(status)) =
                        tokio::time::timeout(Duration::from_secs(2), child.wait()).await
                    {
                        if status.success() {
                            return;
                        }
                    } else {
                        let _ = child.kill().await;
                    }
                }
            }
            eprintln!(
                "[SilentInput] Warning: could not emit key '{combo}' (uinput unavailable and fallback tools failed)."
            );
        })
    }

    fn set_key_hold<'a>(&'a self, combo: &'a str, pressed: bool, conn_id: u64) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            if !self.ensure_ready(false) {
                return;
            }
            let Some(codes) = resolve_key_combination(combo) else {
                eprintln!("[SilentInput] Warning: ignoring unknown held key '{combo}'.");
                return;
            };
            let events: Vec<InputEvent> = if pressed {
                codes
                    .iter()
                    .map(|k| InputEvent::new(EventType::KEY, k.code(), 1))
                    .collect()
            } else {
                codes
                    .iter()
                    .rev()
                    .map(|k| InputEvent::new(EventType::KEY, k.code(), 0))
                    .collect()
            };
            if self.emit_uinput_events(&events) || !pressed {
                for k in codes {
                    self.track_mouse_button(k.code(), pressed, conn_id);
                }
            }
        })
    }

    fn type_text<'a>(&'a self, text: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            if !self.ensure_ready(false) {
                return false;
            }
            let normalized = normalize_line_endings(text);
            let mut graphical: Option<bool> = None;
            let mut skipped_unicode: usize = 0;

            for ch in normalized.chars() {
                if let Some((key, requires_shift)) = lookup_char(ch) {
                    if self.emit_char_sync(key, requires_shift).is_err() {
                        return false;
                    }
                    tokio::time::sleep(Duration::from_millis(2)).await;
                    if !self.release_char_sync(key, requires_shift) {
                        return false;
                    }
                    tokio::time::sleep(Duration::from_millis(2)).await;
                    continue;
                }

                let is_gfx = *graphical.get_or_insert_with(has_graphical_session);
                if !is_gfx {
                    skipped_unicode += 1;
                    continue;
                }

                self.emit_key_combination("ctrl+shift+u").await;
                tokio::time::sleep(Duration::from_millis(25)).await;
                let hex = format!("{:x}", ch as u32);
                for hex_ch in hex.chars() {
                    if let Some((key, shift)) = lookup_char(hex_ch) {
                        if self.emit_char_sync(key, shift).is_err() {
                            return false;
                        }
                        tokio::time::sleep(Duration::from_millis(2)).await;
                        if !self.release_char_sync(key, shift) {
                            return false;
                        }
                        tokio::time::sleep(Duration::from_millis(2)).await;
                    }
                }
                self.emit_key_combination("enter").await;
                tokio::time::sleep(Duration::from_millis(20)).await;
            }

            if skipped_unicode > 0 {
                eprintln!(
                    "[SilentInput] Warning: skipped {skipped_unicode} non-ASCII character(s) in headless mode."
                );
            }
            true
        })
    }

    fn copy_clipboard<'a>(&'a self, text: &'a str) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            let Some((has_wayland, has_x11, env_vars)) = resolve_clipboard_session() else {
                eprintln!("[SilentInput] Error writing to clipboard: no graphical session.");
                return false;
            };

            let candidates = clipboard_candidates_for_session(has_wayland, has_x11);
            for (bin, args) in &candidates {
                if write_clipboard_bytes_with_tool(bin, args, &env_vars, Some(text.as_bytes())).await {
                    println!(
                        "[SilentInput] Copied {} chars to clipboard via {bin}.",
                        text.chars().count()
                    );
                    return true;
                }
            }
            eprintln!(
                "[SilentInput] Error writing to clipboard: all clipboard tools failed (tried: {}).",
                candidates
                    .iter()
                    .map(|(bin, _)| *bin)
                    .collect::<Vec<_>>()
                    .join(", ")
            );
            false
        })
    }

    fn read_clipboard<'a>(&'a self) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move {
            match self.read_clipboard_with_limit(MAX_BACKUP_CLIPBOARD_BYTES).await {
                ClipboardReadResult::Text { content, truncated: false } => Some(content),
                _ => None,
            }
        })
    }

    fn backup_clipboard<'a>(&'a self) -> BoxFuture<'a, Option<ClipboardBackup>> {
        Box::pin(async move {
            let (has_wayland, has_x11, env_vars) = resolve_clipboard_session()?;
            let list_candidates = clipboard_list_types_candidates_for_session(has_wayland, has_x11);
            match list_clipboard_types_with_tools(&list_candidates, &env_vars).await {
                ListTypesOutcome::Offered(types) => match select_clipboard_backup_mime(&types) {
                    Some(BackupMimeTarget::Text) => {
                        match self.read_clipboard_with_limit(MAX_BACKUP_CLIPBOARD_BYTES).await {
                            ClipboardReadResult::Text { content, truncated: false } => {
                                Some(ClipboardBackup::Text(content))
                            }
                            ClipboardReadResult::Empty => Some(ClipboardBackup::Empty),
                            _ => None,
                        }
                    }
                    Some(BackupMimeTarget::Typed(mime)) => {
                        let candidates =
                            clipboard_read_typed_candidates_for_session(has_wayland, has_x11, &mime)?;
                        for (bin, args) in &candidates {
                            let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
                            match read_raw_clipboard_bytes_with_tool(
                                bin,
                                &arg_refs,
                                &env_vars,
                                MAX_BACKUP_CLIPBOARD_BYTES,
                                CLIPBOARD_BACKUP_READ_TIMEOUT_MS,
                            )
                            .await
                            {
                                RawReadOutcome::Bytes { data, truncated: false } => {
                                    return Some(ClipboardBackup::Typed { mime, data });
                                }
                                RawReadOutcome::Bytes { truncated: true, .. } => {
                                    return None;
                                }
                                RawReadOutcome::Empty => return Some(ClipboardBackup::Empty),
                                RawReadOutcome::MissingOrTimedOut => {}
                            }
                        }
                        None
                    }
                    None => None,
                },
                ListTypesOutcome::Empty => Some(ClipboardBackup::Empty),
                ListTypesOutcome::Unavailable => {
                    match self.read_clipboard_with_limit(MAX_BACKUP_CLIPBOARD_BYTES).await {
                        ClipboardReadResult::Text { content, truncated: false } => {
                            Some(ClipboardBackup::Text(content))
                        }
                        ClipboardReadResult::Empty => Some(ClipboardBackup::Empty),
                        _ => None,
                    }
                }
            }
        })
    }

    fn restore_clipboard_backup<'a>(&'a self, backup: &'a ClipboardBackup) -> BoxFuture<'a, bool> {
        Box::pin(async move {
            match backup {
                ClipboardBackup::Text(text) => self.copy_clipboard(text).await,
                ClipboardBackup::Empty => {
                    let Some((has_wayland, has_x11, env_vars)) = resolve_clipboard_session() else {
                        return false;
                    };
                    let candidates = clipboard_clear_candidates_for_session(has_wayland, has_x11);
                    for (bin, args) in &candidates {
                        let stdin_bytes = if *bin == "xclip" { Some(&b""[..]) } else { None };
                        if write_clipboard_bytes_with_tool(bin, args, &env_vars, stdin_bytes).await {
                            println!("[SilentInput] Restored empty clipboard via {bin}.");
                            return true;
                        }
                    }
                    false
                }
                ClipboardBackup::Typed { mime, data } => {
                    let Some((has_wayland, has_x11, env_vars)) = resolve_clipboard_session() else {
                        return false;
                    };
                    let Some(candidates) =
                        clipboard_write_typed_candidates_for_session(has_wayland, has_x11, mime)
                    else {
                        return false;
                    };
                    for (bin, args) in &candidates {
                        let arg_refs: Vec<&str> = args.iter().map(String::as_str).collect();
                        if write_clipboard_bytes_with_tool(bin, &arg_refs, &env_vars, Some(data)).await {
                            println!(
                                "[SilentInput] Restored {} bytes clipboard ({mime}) via {bin}.",
                                data.len()
                            );
                            return true;
                        }
                    }
                    false
                }
            }
        })
    }

    fn read_clipboard_for_pull<'a>(&'a self) -> BoxFuture<'a, ClipboardReadResult> {
        Box::pin(async move { self.read_clipboard_with_limit(MAX_PULL_CLIPBOARD_BYTES).await })
    }

    fn track_mouse_button(&self, btn_code: u16, pressed: bool, conn_id: u64) {
        self.mouse_tracker
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .track(btn_code, pressed, conn_id);
    }

    fn take_wheel_detents(&self, conn_id: u64, delta_hi: i32) -> i32 {
        self.mouse_tracker
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .accumulate_wheel(conn_id, delta_hi)
    }

    fn take_hwheel_detents(&self, conn_id: u64, delta_hi: i32) -> i32 {
        self.mouse_tracker
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .accumulate_hwheel(conn_id, delta_hi)
    }

    fn release_connection_buttons(&self, conn_id: u64) {
        let to_release = self
            .mouse_tracker
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .release_connection(conn_id);
        if to_release.is_empty() {
            return;
        }
        let events: Vec<InputEvent> = to_release
            .into_iter()
            .map(|code| InputEvent::new(EventType::KEY, code, 0))
            .collect();
        self.emit_uinput_events(&events);
    }
}

/// RAII guard ensuring any mouse button held by a client connection is released on drop.
pub struct MouseHoldGuard {
    input: Arc<dyn InputController>,
    conn_id: u64,
}

impl MouseHoldGuard {
    pub fn new(input: Arc<dyn InputController>, conn_id: u64) -> Self {
        Self { input, conn_id }
    }
}

impl Drop for MouseHoldGuard {
    fn drop(&mut self) {
        self.input.release_connection_buttons(self.conn_id);
        self.input.release_connection_touchpad(self.conn_id);
    }
}

pub async fn maintain_uinput_device(input: Arc<dyn InputController>) {
    let mut attempts: u32 = 0;
    loop {
        if !input.has_uinput_device() || !input.has_touchpad_device() {
            input.ensure_ready(attempts == 0);
            attempts = attempts.saturating_add(1);
        } else {
            attempts = 0;
        }
        let delay_secs = if (!input.has_uinput_device() || !input.has_touchpad_device()) && attempts < 30 {
            2
        } else {
            15
        };
        tokio::time::sleep(Duration::from_secs(delay_secs)).await;
    }
}

