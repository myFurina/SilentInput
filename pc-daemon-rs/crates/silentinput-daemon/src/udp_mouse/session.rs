use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Mutex, RwLock};

use ring::aead::{LessSafeKey, UnboundKey, AES_256_GCM};
use ring::rand::{SecureRandom, SystemRandom};
use silentinput_core::acl::normalize_ip_str;

use crate::input::TimedWheelAcc;

use super::codec::encode_base64;

pub const DIR_CLIENT_TO_SERVER: u32 = 1;
pub const DIR_SERVER_TO_CLIENT: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct UdpSessionCredentials {
    pub port: u16,
    pub session_id: u64,
    pub session_id_hex: String,
    pub key_b64: String,
}

#[derive(Default)]
pub struct ReplayWindow {
    highest_seq: u64,
    bitmap: u64,
}

impl ReplayWindow {
    pub fn check_and_update(&mut self, seq: u64) -> bool {
        if seq == 0 {
            return false;
        }
        if seq > self.highest_seq {
            let shift = seq - self.highest_seq;
            if shift >= 64 {
                self.bitmap = 1;
            } else {
                self.bitmap = (self.bitmap << shift) | 1;
            }
            self.highest_seq = seq;
            true
        } else {
            let diff = self.highest_seq - seq;
            if diff >= 64 {
                return false;
            }
            let mask = 1u64 << diff;
            if (self.bitmap & mask) != 0 {
                return false;
            }
            self.bitmap |= mask;
            true
        }
    }
}

pub struct UdpSession {
    pub session_id: u64,
    pub peer_ip: String,
    pub conn_id: u64,
    pub(super) key: LessSafeKey,
    pub(super) replay: Mutex<ReplayWindow>,
    pub(super) wheel_hi_acc: Mutex<TimedWheelAcc>,
    pub(super) hwheel_hi_acc: Mutex<TimedWheelAcc>,
    pub(super) server_seq: AtomicU64,
    pub(super) probe_logged: AtomicBool,
    pub(super) applied_seq: AtomicU64,
    pub(super) last_touch_seq: AtomicU64,
    seq_notify: tokio::sync::Notify,
}

impl UdpSession {
    pub fn mark_applied(&self, seq: u64) {
        self.applied_seq.fetch_max(seq, Ordering::AcqRel);
        self.seq_notify.notify_waiters();
    }
}

pub struct UdpSessionRegistry {
    udp_port: u16,
    enabled: bool,
    rng: SystemRandom,
    sessions: RwLock<HashMap<u64, Arc<UdpSession>>>,
    pub(super) flush_notify: Arc<tokio::sync::Notify>,
}

impl UdpSessionRegistry {
    pub fn new(udp_port: u16, enabled: bool) -> Arc<Self> {
        Arc::new(Self {
            udp_port,
            enabled,
            rng: SystemRandom::new(),
            sessions: RwLock::new(HashMap::new()),
            flush_notify: Arc::new(tokio::sync::Notify::new()),
        })
    }

    pub fn disabled() -> Arc<Self> {
        Self::new(0, false)
    }

    pub fn is_enabled(&self) -> bool {
        self.enabled && self.udp_port > 0
    }

    pub fn create_session(&self, peer_ip: &str, conn_id: u64) -> Option<UdpSessionCredentials> {
        if !self.is_enabled() {
            return None;
        }
        let norm_ip = normalize_ip_str(peer_ip);
        if norm_ip.is_empty() {
            return None;
        }

        let mut raw_key = [0u8; 32];
        if self.rng.fill(&mut raw_key).is_err() {
            return None;
        }

        let mut session_id = 0u64;
        for _ in 0..8 {
            let mut id_bytes = [0u8; 8];
            if self.rng.fill(&mut id_bytes).is_err() {
                return None;
            }
            let candidate = u64::from_be_bytes(id_bytes);
            if candidate != 0 {
                let guard = self.sessions.read().unwrap_or_else(|e| e.into_inner());
                if !guard.contains_key(&candidate) {
                    session_id = candidate;
                    break;
                }
            }
        }
        if session_id == 0 {
            return None;
        }

        let unbound = UnboundKey::new(&AES_256_GCM, &raw_key).ok()?;
        let session = Arc::new(UdpSession {
            session_id,
            peer_ip: norm_ip,
            conn_id,
            key: LessSafeKey::new(unbound),
            replay: Mutex::new(ReplayWindow::default()),
            wheel_hi_acc: Mutex::new(TimedWheelAcc::default()),
            hwheel_hi_acc: Mutex::new(TimedWheelAcc::default()),
            server_seq: AtomicU64::new(0),
            probe_logged: AtomicBool::new(false),
            applied_seq: AtomicU64::new(0),
            last_touch_seq: AtomicU64::new(0),
            seq_notify: tokio::sync::Notify::new(),
        });

        {
            let mut guard = self.sessions.write().unwrap_or_else(|e| e.into_inner());
            guard.insert(session_id, session);
        }

        Some(UdpSessionCredentials {
            port: self.udp_port,
            session_id,
            session_id_hex: format!("{session_id:016x}"),
            key_b64: encode_base64(&raw_key),
        })
    }

    pub fn remove_session(&self, session_id: u64) {
        let mut guard = self.sessions.write().unwrap_or_else(|e| e.into_inner());
        guard.remove(&session_id);
    }

    #[cfg(test)]
    pub fn session_count(&self) -> usize {
        self.sessions
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .len()
    }

    pub(super) fn get_session(&self, session_id: u64) -> Option<Arc<UdpSession>> {
        self.sessions
            .read()
            .unwrap_or_else(|e| e.into_inner())
            .get(&session_id)
            .cloned()
    }

    pub async fn wait_for_applied_seq(
        &self,
        session_id: u64,
        target_seq: u64,
        max_wait: std::time::Duration,
    ) {
        if target_seq == 0 {
            return;
        }
        let Some(session) = self.get_session(session_id) else {
            return;
        };
        self.flush_notify.notify_waiters();
        if session.applied_seq.load(Ordering::Acquire) >= target_seq {
            return;
        }
        let deadline = tokio::time::Instant::now() + max_wait;
        loop {
            let notified = session.seq_notify.notified();
            if session.applied_seq.load(Ordering::Acquire) >= target_seq {
                return;
            }
            let now = tokio::time::Instant::now();
            if now >= deadline {
                return;
            }
            let remaining = deadline.saturating_duration_since(now);
            if tokio::time::timeout(remaining, notified).await.is_err() {
                return;
            }
            if session.applied_seq.load(Ordering::Acquire) >= target_seq {
                return;
            }
        }
    }
}

