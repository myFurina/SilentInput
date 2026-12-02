use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use evdev::{EventType, InputEvent};
use silentinput_core::keymap::{normalize_line_endings, resolve_key_combination};

use crate::input::{
    decode_utf8_prefix_safe, BoxFuture, ClipboardBackup, ClipboardReadResult, InputController,
    TimedWheelAcc, TouchContact, MAX_PULL_CLIPBOARD_BYTES,
};

/// Shared configurable `InputController` test stub eliminating duplicate mocks across daemon tests.
pub struct MockInputController {
    pub ready: AtomicBool,
    pub has_uinput: bool,
    pub has_touchpad: bool,
    pub graphical: AtomicBool,
    pub clipboard_ok: AtomicBool,
    pub clipboard_tool_available: Option<bool>,
    pub initial_clipboard: Mutex<Option<String>>,
    pub initial_backup: Mutex<Option<Option<ClipboardBackup>>>,
    pub backup_calls: AtomicU64,
    pub restored_backups: Mutex<Vec<ClipboardBackup>>,
    pub typed_texts: Mutex<Vec<String>>,
    pub copied_texts: Mutex<Vec<String>>,
    pub slow_type_ms: AtomicU64,
    pub combos: Mutex<Vec<String>>,
    pub held_key_ops: Mutex<Vec<(String, bool, u64)>>,
    pub uinput_events: Mutex<Vec<Vec<(u16, u16, i32)>>>,
    pub touchpad_frames: Mutex<Vec<(u64, Vec<TouchContact>)>>,
    pub touchpad_releases: Mutex<Vec<u64>>,
    pub held: Mutex<HashMap<u16, HashSet<u64>>>,
    pub wheel_acc: Mutex<HashMap<u64, TimedWheelAcc>>,
    pub hwheel_acc: Mutex<HashMap<u64, TimedWheelAcc>>,
}

impl Default for MockInputController {
    fn default() -> Self {
        Self {
            ready: AtomicBool::new(true),
            has_uinput: true,
            has_touchpad: true,
            graphical: AtomicBool::new(true),
            clipboard_ok: AtomicBool::new(true),
            clipboard_tool_available: None,
            initial_clipboard: Mutex::new(None),
            initial_backup: Mutex::new(None),
            backup_calls: AtomicU64::new(0),
            restored_backups: Mutex::new(Vec::new()),
            typed_texts: Mutex::new(Vec::new()),
            copied_texts: Mutex::new(Vec::new()),
            slow_type_ms: AtomicU64::new(0),
            combos: Mutex::new(Vec::new()),
            held_key_ops: Mutex::new(Vec::new()),
            uinput_events: Mutex::new(Vec::new()),
            touchpad_frames: Mutex::new(Vec::new()),
            touchpad_releases: Mutex::new(Vec::new()),
            held: Mutex::new(HashMap::new()),
            wheel_acc: Mutex::new(HashMap::new()),
            hwheel_acc: Mutex::new(HashMap::new()),
        }
    }
}

impl MockInputController {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }
}

impl InputController for MockInputController {
    fn ensure_ready(&self, _log_failure: bool) -> bool {
        self.ready.load(Ordering::Acquire)
    }

    fn has_uinput_device(&self) -> bool {
        self.has_uinput
    }

    fn has_touchpad_device(&self) -> bool {
        self.has_touchpad
    }

    fn apply_touchpad_frame(&self, conn_id: u64, contacts: &[TouchContact]) -> bool {
        self.touchpad_frames
            .lock()
            .unwrap()
            .push((conn_id, contacts.to_vec()));
        true
    }

    fn release_connection_touchpad(&self, conn_id: u64) {
        self.touchpad_releases.lock().unwrap().push(conn_id);
    }

    fn is_graphical_session(&self) -> bool {
        self.graphical.load(Ordering::Acquire)
    }

    fn emit_key_combination<'a>(&'a self, combo: &'a str) -> BoxFuture<'a, ()> {
        let combo_owned = combo.to_string();
        Box::pin(async move {
            self.combos.lock().unwrap().push(combo_owned);
        })
    }

    fn set_key_hold<'a>(&'a self, combo: &'a str, pressed: bool, conn_id: u64) -> BoxFuture<'a, ()> {
        let combo_owned = combo.to_string();
        Box::pin(async move {
            self.held_key_ops
                .lock()
                .unwrap()
                .push((combo_owned.clone(), pressed, conn_id));
            if let Some(codes) = resolve_key_combination(&combo_owned) {
                for code in codes {
                    self.track_mouse_button(code.code(), pressed, conn_id);
                }
            }
        })
    }

    fn type_text<'a>(&'a self, text: &'a str) -> BoxFuture<'a, bool> {
        let owned = normalize_line_endings(text);
        Box::pin(async move {
            let delay = self.slow_type_ms.load(Ordering::Acquire);
            if delay > 0 {
                tokio::time::sleep(Duration::from_millis(delay)).await;
            }
            self.typed_texts.lock().unwrap().push(owned);
            true
        })
    }

    fn copy_clipboard<'a>(&'a self, text: &'a str) -> BoxFuture<'a, bool> {
        let owned = text.to_string();
        Box::pin(async move {
            if !self.clipboard_ok.load(Ordering::Acquire) {
                return false;
            }
            self.copied_texts.lock().unwrap().push(owned);
            true
        })
    }

    fn read_clipboard<'a>(&'a self) -> BoxFuture<'a, Option<String>> {
        Box::pin(async move { self.initial_clipboard.lock().unwrap().clone() })
    }

    fn backup_clipboard<'a>(&'a self) -> BoxFuture<'a, Option<ClipboardBackup>> {
        Box::pin(async move {
            self.backup_calls.fetch_add(1, Ordering::AcqRel);
            if let Some(custom) = self.initial_backup.lock().unwrap().clone() {
                return custom;
            }
            Some(match self.initial_clipboard.lock().unwrap().clone() {
                Some(text) => ClipboardBackup::Text(text),
                None => ClipboardBackup::Empty,
            })
        })
    }

    fn restore_clipboard_backup<'a>(&'a self, backup: &'a ClipboardBackup) -> BoxFuture<'a, bool> {
        let b = backup.clone();
        Box::pin(async move {
            self.restored_backups.lock().unwrap().push(b.clone());
            match b {
                ClipboardBackup::Text(text) => {
                    if !self.clipboard_ok.load(Ordering::Acquire) {
                        return false;
                    }
                    self.copied_texts.lock().unwrap().push(text);
                    true
                }
                ClipboardBackup::Empty | ClipboardBackup::Typed { .. } => {
                    self.clipboard_ok.load(Ordering::Acquire)
                }
            }
        })
    }

    fn read_clipboard_for_pull<'a>(&'a self) -> BoxFuture<'a, ClipboardReadResult> {
        Box::pin(async move {
            if self.clipboard_tool_available == Some(false) {
                return ClipboardReadResult::Unavailable;
            }
            match self.initial_clipboard.lock().unwrap().clone() {
                Some(raw) => match decode_utf8_prefix_safe(raw.as_bytes(), MAX_PULL_CLIPBOARD_BYTES) {
                    Some((content, truncated)) => ClipboardReadResult::Text { content, truncated },
                    None => ClipboardReadResult::Empty,
                },
                None => ClipboardReadResult::Empty,
            }
        })
    }

    fn emit_uinput_events(&self, events: &[InputEvent]) -> bool {
        let tuples: Vec<(u16, u16, i32)> = events
            .iter()
            .map(|ev| (ev.event_type().0, ev.code(), ev.value()))
            .collect();
        self.uinput_events.lock().unwrap().push(tuples);
        true
    }

    fn track_mouse_button(&self, btn_code: u16, pressed: bool, conn_id: u64) {
        let mut held = self.held.lock().unwrap();
        if pressed {
            held.entry(btn_code).or_default().insert(conn_id);
        } else if let Some(set) = held.get_mut(&btn_code) {
            set.remove(&conn_id);
            if set.is_empty() {
                held.remove(&btn_code);
            }
        }
    }

    fn release_connection_buttons(&self, conn_id: u64) {
        self.wheel_acc.lock().unwrap().remove(&conn_id);
        self.hwheel_acc.lock().unwrap().remove(&conn_id);
        let mut to_release = Vec::new();
        {
            let mut held = self.held.lock().unwrap();
            let keys: Vec<u16> = held.keys().copied().collect();
            for code in keys {
                if let Some(set) = held.get_mut(&code) {
                    if set.remove(&conn_id) && set.is_empty() {
                        held.remove(&code);
                        to_release.push(code);
                    }
                }
            }
        }
        if !to_release.is_empty() {
            let evs: Vec<InputEvent> = to_release
                .into_iter()
                .map(|code| InputEvent::new(EventType::KEY, code, 0))
                .collect();
            self.emit_uinput_events(&evs);
        }
    }

    fn take_wheel_detents(&self, conn_id: u64, delta_hi: i32) -> i32 {
        self.wheel_acc
            .lock()
            .unwrap()
            .entry(conn_id)
            .or_default()
            .add_and_take_detents(delta_hi, std::time::Instant::now())
    }

    fn take_hwheel_detents(&self, conn_id: u64, delta_hi: i32) -> i32 {
        self.hwheel_acc
            .lock()
            .unwrap()
            .entry(conn_id)
            .or_default()
            .add_and_take_detents(delta_hi, std::time::Instant::now())
    }
}
