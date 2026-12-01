use evdev::{AbsoluteAxisType, EventType, InputEvent, Key};
pub use silentinput_core::touchpad::TouchContact;

pub const TOUCHPAD_MAX_X: i32 = 16000;
pub const TOUCHPAD_MAX_Y: i32 = 16000;
pub const TOUCHPAD_RES: i32 = 40;
pub const TOUCHPAD_MAX_SLOTS: usize = 5;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct ActiveSlot {
    pointer_id: u16,
    tracking_id: i32,
    x: i32,
    y: i32,
}

pub struct TouchpadMtState {
    owner_conn_id: Option<u64>,
    slots: [Option<ActiveSlot>; TOUCHPAD_MAX_SLOTS],
    next_tracking_id: i32,
    prev_count: usize,
    last_slot: Option<i32>,
    last_abs_x: Option<i32>,
    last_abs_y: Option<i32>,
}

impl Default for TouchpadMtState {
    fn default() -> Self {
        Self {
            owner_conn_id: None,
            slots: [None; TOUCHPAD_MAX_SLOTS],
            next_tracking_id: 1,
            prev_count: 0,
            last_slot: None,
            last_abs_x: None,
            last_abs_y: None,
        }
    }
}

impl TouchpadMtState {
    pub fn reset(&mut self) {
        *self = Self::default();
    }

    fn alloc_tracking_id(&mut self) -> i32 {
        let id = self.next_tracking_id;
        self.next_tracking_id = if self.next_tracking_id >= 65535 {
            1
        } else {
            self.next_tracking_id + 1
        };
        id
    }

    fn tool_key_for_count(count: usize) -> Option<Key> {
        match count {
            1 => Some(Key::BTN_TOOL_FINGER),
            2 => Some(Key::BTN_TOOL_DOUBLETAP),
            3 => Some(Key::BTN_TOOL_TRIPLETAP),
            4 => Some(Key::BTN_TOOL_QUADTAP),
            5 => Some(Key::BTN_TOOL_QUINTTAP),
            _ => None,
        }
    }

    fn push_slot_select(
        last_slot: &mut Option<i32>,
        slot: usize,
        events: &mut Vec<InputEvent>,
    ) {
        let slot_i32 = slot as i32;
        if *last_slot != Some(slot_i32) {
            events.push(InputEvent::new(
                EventType::ABSOLUTE,
                AbsoluteAxisType::ABS_MT_SLOT.0,
                slot_i32,
            ));
            *last_slot = Some(slot_i32);
        }
    }

    /// Diff an active multi-touch snapshot for `conn_id` into Linux MT Protocol B evdev events.
    pub fn apply_frame(&mut self, conn_id: u64, contacts: &[TouchContact]) -> Vec<InputEvent> {
        if contacts.is_empty() && (self.owner_conn_id != Some(conn_id) || self.prev_count == 0) {
            return Vec::new();
        }

        let mut sanitized: Vec<(u16, i32, i32)> = Vec::with_capacity(TOUCHPAD_MAX_SLOTS);
        for c in contacts {
            let cx = (c.x as i32).clamp(0, TOUCHPAD_MAX_X);
            let cy = (c.y as i32).clamp(0, TOUCHPAD_MAX_Y);
            if let Some(existing) = sanitized.iter_mut().find(|(pid, _, _)| *pid == c.pointer_id) {
                existing.1 = cx;
                existing.2 = cy;
            } else if sanitized.len() < TOUCHPAD_MAX_SLOTS {
                sanitized.push((c.pointer_id, cx, cy));
            }
        }

        let owner_changed = self.owner_conn_id.is_some() && self.owner_conn_id != Some(conn_id);
        let mut events = Vec::with_capacity(24);

        // Step A: lift contacts missing from this frame (or all slots on connection handoff)
        for slot_idx in 0..TOUCHPAD_MAX_SLOTS {
            if let Some(active) = self.slots[slot_idx] {
                let keep = !owner_changed
                    && sanitized
                        .iter()
                        .any(|(pid, _, _)| *pid == active.pointer_id);
                if !keep {
                    Self::push_slot_select(&mut self.last_slot, slot_idx, &mut events);
                    events.push(InputEvent::new(
                        EventType::ABSOLUTE,
                        AbsoluteAxisType::ABS_MT_TRACKING_ID.0,
                        -1,
                    ));
                    self.slots[slot_idx] = None;
                }
            }
        }

        // Step B: update moved contacts and allocate slots for newly touching contacts
        for &(pid, cx, cy) in &sanitized {
            if let Some((slot_idx, slot)) = self
                .slots
                .iter_mut()
                .enumerate()
                .find_map(|(i, opt)| opt.as_mut().filter(|s| s.pointer_id == pid).map(|s| (i, s)))
            {
                if slot.x != cx || slot.y != cy {
                    Self::push_slot_select(&mut self.last_slot, slot_idx, &mut events);
                    if slot.x != cx {
                        events.push(InputEvent::new(
                            EventType::ABSOLUTE,
                            AbsoluteAxisType::ABS_MT_POSITION_X.0,
                            cx,
                        ));
                        slot.x = cx;
                    }
                    if slot.y != cy {
                        events.push(InputEvent::new(
                            EventType::ABSOLUTE,
                            AbsoluteAxisType::ABS_MT_POSITION_Y.0,
                            cy,
                        ));
                        slot.y = cy;
                    }
                }
            } else if let Some(free_idx) = self.slots.iter().position(|opt| opt.is_none()) {
                let tid = self.alloc_tracking_id();
                Self::push_slot_select(&mut self.last_slot, free_idx, &mut events);
                events.push(InputEvent::new(
                    EventType::ABSOLUTE,
                    AbsoluteAxisType::ABS_MT_TRACKING_ID.0,
                    tid,
                ));
                events.push(InputEvent::new(
                    EventType::ABSOLUTE,
                    AbsoluteAxisType::ABS_MT_POSITION_X.0,
                    cx,
                ));
                events.push(InputEvent::new(
                    EventType::ABSOLUTE,
                    AbsoluteAxisType::ABS_MT_POSITION_Y.0,
                    cy,
                ));
                self.slots[free_idx] = Some(ActiveSlot {
                    pointer_id: pid,
                    tracking_id: tid,
                    x: cx,
                    y: cy,
                });
            }
        }

        let new_count = self.slots.iter().filter(|opt| opt.is_some()).count();

        // Step C: BTN_TOUCH & BTN_TOOL_* transitions
        if self.prev_count == 0 && new_count > 0 {
            events.push(InputEvent::new(EventType::KEY, Key::BTN_TOUCH.code(), 1));
        }
        if new_count != self.prev_count {
            if let Some(old_tool) = Self::tool_key_for_count(self.prev_count) {
                events.push(InputEvent::new(EventType::KEY, old_tool.code(), 0));
            }
            if let Some(new_tool) = Self::tool_key_for_count(new_count) {
                events.push(InputEvent::new(EventType::KEY, new_tool.code(), 1));
            }
        }
        if self.prev_count > 0 && new_count == 0 {
            events.push(InputEvent::new(EventType::KEY, Key::BTN_TOUCH.code(), 0));
        }

        // Step D: single-touch ABS_X / ABS_Y tracking lowest active slot
        if let Some(primary) = self.slots.iter().flatten().next() {
            if self.last_abs_x != Some(primary.x) {
                events.push(InputEvent::new(
                    EventType::ABSOLUTE,
                    AbsoluteAxisType::ABS_X.0,
                    primary.x,
                ));
                self.last_abs_x = Some(primary.x);
            }
            if self.last_abs_y != Some(primary.y) {
                events.push(InputEvent::new(
                    EventType::ABSOLUTE,
                    AbsoluteAxisType::ABS_Y.0,
                    primary.y,
                ));
                self.last_abs_y = Some(primary.y);
            }
            self.owner_conn_id = Some(conn_id);
        } else {
            self.owner_conn_id = None;
            self.last_abs_x = None;
            self.last_abs_y = None;
        }

        self.prev_count = new_count;
        events
    }

    pub fn release_connection(&mut self, conn_id: u64) -> Vec<InputEvent> {
        if self.owner_conn_id == Some(conn_id) && self.prev_count > 0 {
            self.apply_frame(conn_id, &[])
        } else {
            Vec::new()
        }
    }
}

