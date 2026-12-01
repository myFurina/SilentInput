use std::collections::VecDeque;
use std::fs::{self, File, OpenOptions};
use std::io::{BufRead, BufReader, BufWriter, Write};
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::path::Path;
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

use crate::i18n::{ltxt, Locale};

pub const RESAMPLE_TICK_MS: f64 = 8.0; // 125 Hz cadence matching physical laptop touchpads
pub const BASE_JITTER_DELAY_MS: f64 = 8.0;
pub const MIN_JITTER_DELAY_MS: f64 = 6.0;
pub const MAX_JITTER_DELAY_MS: f64 = 22.0;
pub const MAX_QUEUE_SPAN_MS: f64 = 48.0;
pub const MAX_QUEUE_FRAMES: usize = 24;
pub const STALE_STREAM_RESET_MS: f64 = 120.0;
const TELEMETRY_RING_CAPACITY: usize = 2048;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct TouchContact {
    pub pointer_id: u16,
    pub x: u16,
    pub y: u16,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PushOutcome {
    pub underrun: bool,
    pub overflow_drops: u64,
    pub target_buf_ms: f64,
}

#[derive(Debug, Clone, PartialEq)]
struct QueuedTouchFrame {
    contacts: Vec<TouchContact>,
    client_rel_ms: f64,
    playout_ms: f64,
}

pub fn same_topology(a: &[TouchContact], b: &[TouchContact]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter()
        .all(|ca| b.iter().any(|cb| cb.pointer_id == ca.pointer_id))
}

fn interpolate_contacts(a: &[TouchContact], b: &[TouchContact], alpha: f64) -> Vec<TouchContact> {
    let t = alpha.clamp(0.0, 1.0);
    a.iter()
        .map(|ca| {
            if let Some(cb) = b.iter().find(|c| c.pointer_id == ca.pointer_id) {
                let ix = (ca.x as f64 + (cb.x as f64 - ca.x as f64) * t)
                    .round()
                    .clamp(0.0, u16::MAX as f64) as u16;
                let iy = (ca.y as f64 + (cb.y as f64 - ca.y as f64) * t)
                    .round()
                    .clamp(0.0, u16::MAX as f64) as u16;
                TouchContact {
                    pointer_id: ca.pointer_id,
                    x: ix,
                    y: iy,
                }
            } else {
                *ca
            }
        })
        .collect()
}

/// Deterministic micro-jitter buffer and 125 Hz linear-interpolation resampler for LAN native touchpad streams.
#[derive(Default)]
pub struct TouchpadResampler {
    active_conn_id: Option<u64>,
    last_client_ts_us: Option<u32>,
    client_rel_ms: f64,
    min_transit_offset_ms: f64,
    ewma_jitter_ms: f64,
    last_arrival_ms: Option<f64>,
    anchor: Option<(Vec<TouchContact>, f64)>,
    last_emitted: Option<Vec<TouchContact>>,
    queue: VecDeque<QueuedTouchFrame>,
}

impl TouchpadResampler {
    pub fn push(
        &mut self,
        conn_id: u64,
        contacts: Vec<TouchContact>,
        client_ts_us: Option<u32>,
        now_ms: f64,
    ) -> PushOutcome {
        let conn_changed = self.active_conn_id != Some(conn_id);
        let stale_gap = self
            .last_arrival_ms
            .is_none_or(|prev| (now_ms - prev) > STALE_STREAM_RESET_MS || now_ms < prev);
        let continuing_stroke = !conn_changed
            && !stale_gap
            && !contacts.is_empty()
            && self.last_emitted.as_ref().is_some_and(|v| !v.is_empty());

        if conn_changed || stale_gap {
            self.active_conn_id = Some(conn_id);
            self.queue.clear();
            self.anchor = None;
            if conn_changed {
                self.last_emitted = None;
            }
            self.client_rel_ms = 0.0;
            self.last_client_ts_us = client_ts_us;
            self.min_transit_offset_ms = now_ms;
            self.ewma_jitter_ms = 0.0;
        } else {
            match (client_ts_us, self.last_client_ts_us) {
                (Some(ts), Some(prev)) => {
                    let diff_us = ts.wrapping_sub(prev) as i32;
                    if diff_us > 0 && diff_us <= 500_000 {
                        self.client_rel_ms += diff_us as f64 / 1000.0;
                        self.last_client_ts_us = Some(ts);
                    } else if diff_us <= 0 {
                        self.client_rel_ms += 1.0;
                    } else {
                        self.client_rel_ms = 0.0;
                        self.last_client_ts_us = Some(ts);
                        self.min_transit_offset_ms = now_ms;
                        self.ewma_jitter_ms = 0.0;
                    }
                }
                _ => {
                    self.last_client_ts_us = client_ts_us;
                    self.client_rel_ms = (self.client_rel_ms + RESAMPLE_TICK_MS)
                        .max(now_ms - self.min_transit_offset_ms);
                }
            }
        }

        if client_ts_us.is_some() {
            let transit = now_ms - self.client_rel_ms;
            if transit < self.min_transit_offset_ms {
                self.min_transit_offset_ms = transit;
            } else {
                self.min_transit_offset_ms += (transit - self.min_transit_offset_ms) * 0.002;
            }
            let inst_jitter = (transit - self.min_transit_offset_ms).clamp(0.0, 40.0);
            let alpha = if inst_jitter > self.ewma_jitter_ms {
                0.25
            } else {
                0.02
            };
            self.ewma_jitter_ms += (inst_jitter - self.ewma_jitter_ms) * alpha;
        }

        let target_buf = BASE_JITTER_DELAY_MS
            .max(self.ewma_jitter_ms * 1.15 + 3.0)
            .clamp(MIN_JITTER_DELAY_MS, MAX_JITTER_DELAY_MS);
        let raw_playout = self.client_rel_ms + self.min_transit_offset_ms + target_buf;
        let underrun = continuing_stroke && self.queue.is_empty() && raw_playout < now_ms;

        let mut playout = raw_playout;
        if let Some(last) = self.queue.back() {
            if playout < last.playout_ms + 1.0 {
                let dt = (self.client_rel_ms - last.client_rel_ms).clamp(1.0, 24.0);
                let paced = last.playout_ms + (dt * 0.85).max(4.0);
                playout = playout.max(paced);
            }
        } else if playout < now_ms {
            playout = now_ms;
        }

        self.queue.push_back(QueuedTouchFrame {
            contacts,
            client_rel_ms: self.client_rel_ms,
            playout_ms: playout,
        });

        let target_max_playout = now_ms + MAX_QUEUE_SPAN_MS;
        if self.queue.len() >= 2 {
            let back_playout = self.queue.back().map_or(now_ms, |f| f.playout_ms);
            if back_playout > target_max_playout {
                let base_ms = self
                    .queue
                    .front()
                    .map_or(now_ms, |f| f.playout_ms.max(now_ms));
                let orig_span = back_playout - base_ms;
                if target_max_playout <= base_ms {
                    for frame in self.queue.iter_mut() {
                        if frame.playout_ms > target_max_playout {
                            frame.playout_ms = target_max_playout;
                        }
                    }
                } else if orig_span > 1e-6 {
                    let scale = ((target_max_playout - base_ms) / orig_span).clamp(0.1, 1.0);
                    for frame in self.queue.iter_mut() {
                        if frame.playout_ms > base_ms {
                            frame.playout_ms = base_ms + (frame.playout_ms - base_ms) * scale;
                        }
                    }
                }
            }
        }

        let mut overflow_drops = 0u64;
        while self.queue.len() > MAX_QUEUE_FRAMES {
            let droppable = (1..self.queue.len() - 1).find(|&i| {
                let prev = &self.queue[i - 1].contacts;
                let cur = &self.queue[i].contacts;
                let next = &self.queue[i + 1].contacts;
                !cur.is_empty() && same_topology(prev, cur) && same_topology(cur, next)
            });
            if let Some(idx) = droppable {
                self.queue.remove(idx);
                overflow_drops += 1;
            } else {
                break;
            }
        }

        self.last_arrival_ms = Some(now_ms);
        PushOutcome {
            underrun,
            overflow_drops,
            target_buf_ms: target_buf,
        }
    }

    pub fn has_pending(&self) -> bool {
        !self.queue.is_empty()
    }

    pub fn next_playout_delay_ms(&self, now_ms: f64) -> Option<f64> {
        let front = self.queue.front()?;
        if self.anchor.is_some() {
            Some(RESAMPLE_TICK_MS)
        } else {
            Some((front.playout_ms - now_ms).clamp(0.0, RESAMPLE_TICK_MS))
        }
    }

    pub fn step(&mut self, now_ms: f64) -> Option<(u64, Vec<TouchContact>)> {
        let conn_id = self.active_conn_id?;
        let front = self.queue.front()?;

        if front.playout_ms > now_ms {
            if let (Some(prev_emitted), Some((anchor_contacts, anchor_playout))) =
                (&self.last_emitted, &self.anchor)
            {
                if !front.contacts.is_empty()
                    && same_topology(anchor_contacts, &front.contacts)
                    && front.playout_ms > *anchor_playout
                    && now_ms > *anchor_playout
                {
                    let alpha = ((now_ms - *anchor_playout)
                        / (front.playout_ms - *anchor_playout))
                        .clamp(0.0, 1.0);
                    let interp = interpolate_contacts(anchor_contacts, &front.contacts, alpha);
                    if *prev_emitted != interp {
                        self.last_emitted = Some(interp.clone());
                        return Some((conn_id, interp));
                    }
                }
            }
            return None;
        }

        let is_front_transition = match &self.last_emitted {
            Some(prev) => !same_topology(prev, &front.contacts),
            None => !front.contacts.is_empty(),
        };

        if is_front_transition {
            let frame = self.queue.pop_front()?;
            if frame.contacts.is_empty() {
                self.anchor = None;
            } else {
                self.anchor = Some((frame.contacts.clone(), frame.playout_ms));
            }
            self.last_emitted = Some(frame.contacts.clone());
            return Some((conn_id, frame.contacts));
        }

        let mut latest_due = self.queue.pop_front()?;
        while let Some(next) = self.queue.front() {
            if next.playout_ms <= now_ms && same_topology(&latest_due.contacts, &next.contacts) {
                latest_due = self.queue.pop_front()?;
            } else {
                break;
            }
        }

        if latest_due.contacts.is_empty() {
            self.anchor = None;
        } else {
            self.anchor = Some((latest_due.contacts.clone(), latest_due.playout_ms));
        }

        if let Some(next) = self.queue.front() {
            if !latest_due.contacts.is_empty()
                && same_topology(&latest_due.contacts, &next.contacts)
                && next.playout_ms > latest_due.playout_ms
            {
                let alpha = ((now_ms - latest_due.playout_ms)
                    / (next.playout_ms - latest_due.playout_ms))
                    .clamp(0.0, 1.0);
                let interp = interpolate_contacts(&latest_due.contacts, &next.contacts, alpha);
                if self.last_emitted.as_ref() != Some(&interp) {
                    self.last_emitted = Some(interp.clone());
                    return Some((conn_id, interp));
                }
                return None;
            }
        }

        if self.last_emitted.as_ref() != Some(&latest_due.contacts) {
            self.last_emitted = Some(latest_due.contacts.clone());
            Some((conn_id, latest_due.contacts))
        } else {
            None
        }
    }

    pub fn release_connection(&mut self, conn_id: u64) -> bool {
        if self.active_conn_id == Some(conn_id) {
            self.active_conn_id = None;
            self.last_client_ts_us = None;
            self.last_arrival_ms = None;
            self.anchor = None;
            self.last_emitted = None;
            self.queue.clear();
            true
        } else {
            false
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct PercentileStats {
    pub count: u64,
    pub p50_ms: f64,
    pub p95_ms: f64,
    pub p99_ms: f64,
    pub max_ms: f64,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct TouchpadMetricsSnapshot {
    pub last_transport: String,
    pub rx_frames: u64,
    pub tx_frames: u64,
    pub rx_gap: PercentileStats,
    pub client_dt: PercentileStats,
    pub net_jitter: PercentileStats,
    pub tx_gap: PercentileStats,
    pub udp_seq_gaps: u64,
    pub udp_ooo_drops: u64,
    pub underrun_count: u64,
    pub overflow_drop_count: u64,
    pub buffer_avg_ms: f64,
    pub buffer_max_ms: f64,
    pub stutter_gt16ms: u64,
    pub stutter_gt24ms: u64,
    pub vel_spike_count: u64,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recording_path: Option<String>,
    pub recorded_frames: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TouchpadTraceRecord {
    pub transport: String,
    pub conn_id: u64,
    pub seq: u64,
    pub client_ts_us: Option<u32>,
    pub arrival_us: u64,
    pub contacts: Vec<TouchContact>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct TraceReplayReport {
    pub total_records: u64,
    pub transport: String,
    pub raw: TouchpadMetricsSnapshot,
    pub resampled: TouchpadMetricsSnapshot,
    pub avg_added_latency_ms: f64,
}

fn push_ring(ring: &mut VecDeque<f64>, val: f64) {
    if !val.is_finite() {
        return;
    }
    if ring.len() >= TELEMETRY_RING_CAPACITY {
        ring.pop_front();
    }
    ring.push_back(val);
}

pub fn compute_percentiles(samples: &VecDeque<f64>) -> PercentileStats {
    if samples.is_empty() {
        return PercentileStats::default();
    }
    let mut sorted: Vec<f64> = samples.iter().copied().collect();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let n = sorted.len();
    let pick = |q: f64| -> f64 {
        let idx = ((n - 1) as f64 * q).round() as usize;
        sorted[idx.min(n - 1)]
    };
    PercentileStats {
        count: n as u64,
        p50_ms: pick(0.50),
        p95_ms: pick(0.95),
        p99_ms: pick(0.99),
        max_ms: sorted[n - 1],
    }
}

struct TraceRecorder {
    path: String,
    writer: BufWriter<File>,
    base_arrival_us: Option<u64>,
    recorded_frames: u64,
}

#[derive(Default)]
struct TelemetryState {
    last_transport: String,
    rx_frames: u64,
    tx_frames: u64,
    rx_gaps: VecDeque<f64>,
    client_dts: VecDeque<f64>,
    net_jitters: VecDeque<f64>,
    tx_gaps: VecDeque<f64>,
    udp_seq_gaps: u64,
    udp_ooo_drops: u64,
    underrun_count: u64,
    overflow_drop_count: u64,
    buffer_sum_ms: f64,
    buffer_samples: u64,
    buffer_max_ms: f64,
    stutter_gt16ms: u64,
    stutter_gt24ms: u64,
    vel_spike_count: u64,

    // Active stroke trackers for RX
    rx_conn_id: Option<u64>,
    prev_rx_non_empty: bool,
    prev_rx_arrival_us: u64,
    prev_rx_seq: u64,
    rx_last_client_ts_us: Option<u32>,
    rx_client_rel_ms: f64,
    rx_min_transit_ms: f64,

    // Active stroke trackers for TX
    tx_conn_id: Option<u64>,
    prev_tx_emit_us: u64,
    prev_tx_contacts: Vec<TouchContact>,
    prev_tx_speed: Option<f64>,

    recorder: Option<TraceRecorder>,
    last_recorded_frames: u64,
}

impl TelemetryState {
    fn reset_metrics(&mut self) {
        self.rx_frames = 0;
        self.tx_frames = 0;
        self.rx_gaps.clear();
        self.client_dts.clear();
        self.net_jitters.clear();
        self.tx_gaps.clear();
        self.udp_seq_gaps = 0;
        self.udp_ooo_drops = 0;
        self.underrun_count = 0;
        self.overflow_drop_count = 0;
        self.buffer_sum_ms = 0.0;
        self.buffer_samples = 0;
        self.buffer_max_ms = 0.0;
        self.stutter_gt16ms = 0;
        self.stutter_gt24ms = 0;
        self.vel_spike_count = 0;
        self.rx_conn_id = None;
        self.prev_rx_non_empty = false;
        self.prev_rx_arrival_us = 0;
        self.prev_rx_seq = 0;
        self.rx_last_client_ts_us = None;
        self.rx_client_rel_ms = 0.0;
        self.rx_min_transit_ms = 0.0;
        self.tx_conn_id = None;
        self.prev_tx_emit_us = 0;
        self.prev_tx_contacts.clear();
        self.prev_tx_speed = None;
    }

    fn build_snapshot(&self) -> TouchpadMetricsSnapshot {
        let buffer_avg_ms = if self.buffer_samples > 0 {
            self.buffer_sum_ms / self.buffer_samples as f64
        } else {
            0.0
        };
        let (recording_path, recorded_frames) = match &self.recorder {
            Some(rec) => (Some(rec.path.clone()), rec.recorded_frames),
            None => (None, self.last_recorded_frames),
        };
        TouchpadMetricsSnapshot {
            last_transport: self.last_transport.clone(),
            rx_frames: self.rx_frames,
            tx_frames: self.tx_frames,
            rx_gap: compute_percentiles(&self.rx_gaps),
            client_dt: compute_percentiles(&self.client_dts),
            net_jitter: compute_percentiles(&self.net_jitters),
            tx_gap: compute_percentiles(&self.tx_gaps),
            udp_seq_gaps: self.udp_seq_gaps,
            udp_ooo_drops: self.udp_ooo_drops,
            underrun_count: self.underrun_count,
            overflow_drop_count: self.overflow_drop_count,
            buffer_avg_ms,
            buffer_max_ms: self.buffer_max_ms,
            stutter_gt16ms: self.stutter_gt16ms,
            stutter_gt24ms: self.stutter_gt24ms,
            vel_spike_count: self.vel_spike_count,
            recording_path,
            recorded_frames,
        }
    }
}

/// Thread-safe bounded telemetry and optional JSONL trace recorder for the touchpad pipeline.
#[derive(Default)]
pub struct TouchpadTelemetry {
    inner: Mutex<TelemetryState>,
}

impl TouchpadTelemetry {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn record_rx(
        &self,
        transport: &str,
        conn_id: u64,
        seq: u64,
        client_ts_us: Option<u32>,
        arrival_us: u64,
        contacts: &[TouchContact],
    ) {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        s.last_transport = transport.to_string();
        if !contacts.is_empty() {
            s.rx_frames += 1;
        }

        let arrival_ms = arrival_us as f64 / 1000.0;
        let same_conn = s.rx_conn_id == Some(conn_id);
        let gap_ms = arrival_us.saturating_sub(s.prev_rx_arrival_us) as f64 / 1000.0;

        if same_conn && s.prev_rx_non_empty && !contacts.is_empty() && gap_ms > 0.0 && gap_ms <= STALE_STREAM_RESET_MS {
            push_ring(&mut s.rx_gaps, gap_ms);
            if transport == "lan_udp" && s.prev_rx_seq > 0 && seq > s.prev_rx_seq + 1 {
                let missed = seq - s.prev_rx_seq - 1;
                if missed <= 8 {
                    s.udp_seq_gaps += missed;
                }
            }
            if let (Some(ts), Some(prev_ts)) = (client_ts_us, s.rx_last_client_ts_us) {
                let diff_us = ts.wrapping_sub(prev_ts) as i32;
                if diff_us > 0 && diff_us <= 120_000 {
                    let c_dt = diff_us as f64 / 1000.0;
                    push_ring(&mut s.client_dts, c_dt);
                    s.rx_client_rel_ms += c_dt;
                    let transit = arrival_ms - s.rx_client_rel_ms;
                    if transit < s.rx_min_transit_ms {
                        s.rx_min_transit_ms = transit;
                    }
                    let jitter = (transit - s.rx_min_transit_ms).clamp(0.0, 200.0);
                    push_ring(&mut s.net_jitters, jitter);
                    s.rx_last_client_ts_us = Some(ts);
                }
            } else {
                s.rx_last_client_ts_us = client_ts_us;
            }
        } else {
            s.rx_conn_id = Some(conn_id);
            s.rx_client_rel_ms = 0.0;
            s.rx_min_transit_ms = arrival_ms;
            s.rx_last_client_ts_us = client_ts_us;
        }

        s.prev_rx_non_empty = !contacts.is_empty();
        s.prev_rx_arrival_us = arrival_us;
        s.prev_rx_seq = seq;

        if let Some(rec) = s.recorder.as_mut() {
            let base = *rec.base_arrival_us.get_or_insert(arrival_us);
            let rel_us = arrival_us.saturating_sub(base);
            let record = TouchpadTraceRecord {
                transport: transport.to_string(),
                conn_id,
                seq,
                client_ts_us,
                arrival_us: rel_us,
                contacts: contacts.to_vec(),
            };
            if let Ok(line) = serde_json::to_string(&record) {
                let _ = writeln!(rec.writer, "{line}");
                rec.recorded_frames += 1;
                if rec.recorded_frames.is_multiple_of(32) {
                    let _ = rec.writer.flush();
                }
            }
        }
    }

    pub fn record_udp_ooo_drop(&self) {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        s.udp_ooo_drops += 1;
    }

    pub fn record_resampler(&self, outcome: PushOutcome) {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if outcome.underrun {
            s.underrun_count += 1;
        }
        s.overflow_drop_count += outcome.overflow_drops;
        s.buffer_sum_ms += outcome.target_buf_ms;
        s.buffer_samples += 1;
        if outcome.target_buf_ms > s.buffer_max_ms {
            s.buffer_max_ms = outcome.target_buf_ms;
        }
    }

    pub fn record_tx(&self, conn_id: u64, emit_us: u64, contacts: &[TouchContact]) {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if contacts.is_empty() {
            s.prev_tx_contacts.clear();
            s.prev_tx_speed = None;
            s.prev_tx_emit_us = emit_us;
            return;
        }
        s.tx_frames += 1;

        let same_conn = s.tx_conn_id == Some(conn_id);
        let dt_ms = emit_us.saturating_sub(s.prev_tx_emit_us) as f64 / 1000.0;
        if same_conn && !s.prev_tx_contacts.is_empty() && dt_ms > 0.0 && dt_ms <= STALE_STREAM_RESET_MS {
            push_ring(&mut s.tx_gaps, dt_ms);
            if dt_ms > 16.0 {
                s.stutter_gt16ms += 1;
            }
            if dt_ms > 24.0 {
                s.stutter_gt24ms += 1;
            }
            if same_topology(&s.prev_tx_contacts, contacts) {
                let first = contacts[0];
                if let Some(prev) = s
                    .prev_tx_contacts
                    .iter()
                    .find(|c| c.pointer_id == first.pointer_id)
                {
                    let dx = first.x as f64 - prev.x as f64;
                    let dy = first.y as f64 - prev.y as f64;
                    let dist = dx.hypot(dy);
                    let speed = dist / dt_ms;
                    if let Some(prev_speed) = s.prev_tx_speed {
                        if dist >= 80.0 && prev_speed > 1.0 && speed > prev_speed * 2.5 {
                            s.vel_spike_count += 1;
                        }
                    }
                    s.prev_tx_speed = Some(speed);
                } else {
                    s.prev_tx_speed = None;
                }
            } else {
                s.prev_tx_speed = None;
            }
        } else {
            s.tx_conn_id = Some(conn_id);
            s.prev_tx_speed = None;
        }

        s.prev_tx_emit_us = emit_us;
        s.prev_tx_contacts.clear();
        s.prev_tx_contacts.extend_from_slice(contacts);
    }

    pub fn snapshot(&self, reset: bool) -> TouchpadMetricsSnapshot {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        let snap = s.build_snapshot();
        if reset {
            s.reset_metrics();
        }
        snap
    }

    pub fn start_recording(&self, path: &Path) -> Result<TouchpadMetricsSnapshot, String> {
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                fs::create_dir_all(parent).map_err(|e| format!("无法创建目录: {e}"))?;
            }
        }
        let file = OpenOptions::new()
            .create(true)
            .write(true)
            .truncate(true)
            .mode(0o600)
            .open(path)
            .map_err(|e| format!("无法创建 Trace 文件: {e}"))?;
        let _ = fs::set_permissions(path, fs::Permissions::from_mode(0o600));

        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut old) = s.recorder.take() {
            let _ = old.writer.flush();
        }
        s.reset_metrics();
        s.last_recorded_frames = 0;
        s.recorder = Some(TraceRecorder {
            path: path.display().to_string(),
            writer: BufWriter::new(file),
            base_arrival_us: None,
            recorded_frames: 0,
        });
        Ok(s.build_snapshot())
    }

    pub fn stop_recording(&self) -> TouchpadMetricsSnapshot {
        let mut s = self.inner.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(mut old) = s.recorder.take() {
            let _ = old.writer.flush();
            s.last_recorded_frames = old.recorded_frames;
        }
        s.build_snapshot()
    }
}

/// Offline replay comparator: evaluates raw passthrough vs `TouchpadResampler` over a recorded JSONL trace.
pub fn replay_trace_file(path: &Path, locale: Locale) -> Result<TraceReplayReport, String> {
    let file = File::open(path).map_err(|e| {
        ltxt(
            "打开 Trace 文件失败: {0}",
            "開啟 Trace 檔案失敗: {0}",
            "Failed to open trace file: {0}",
            "Nie udało się otworzyć pliku śladu: {0}",
        )
        .fmt1(locale, &e)
    })?;
    let reader = BufReader::new(file);
    let mut records = Vec::new();
    for (idx, line_res) in reader.lines().enumerate() {
        let line = line_res.map_err(|e| {
            ltxt(
                "读取第 {0} 行失败: {1}",
                "讀取第 {0} 行失敗: {1}",
                "Failed to read line {0}: {1}",
                "Błąd odczytu wiersza {0}: {1}",
            )
            .fmt2(locale, &(idx + 1), &e)
        })?;
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let rec: TouchpadTraceRecord = serde_json::from_str(trimmed).map_err(|e| {
            ltxt(
                "解析第 {0} 行 JSON 失败: {1}",
                "解析第 {0} 行 JSON 失敗: {1}",
                "Failed to parse JSON at line {0}: {1}",
                "Błąd parsowania JSON w wierszu {0}: {1}",
            )
            .fmt2(locale, &(idx + 1), &e)
        })?;
        records.push(rec);
    }
    if records.is_empty() {
        return Err(
            ltxt(
                "Trace 文件为空",
                "Trace 檔案為空",
                "Trace file is empty",
                "Plik śladu jest pusty",
            )
            .get(locale)
            .to_string(),
        );
    }

    let transport = records
        .iter()
        .find(|r| !r.transport.is_empty())
        .map_or_else(|| "unknown".to_string(), |r| r.transport.clone());

    let raw_tel = TouchpadTelemetry::new();
    for rec in &records {
        raw_tel.record_rx(
            &rec.transport,
            rec.conn_id,
            rec.seq,
            rec.client_ts_us,
            rec.arrival_us,
            &rec.contacts,
        );
        raw_tel.record_tx(rec.conn_id, rec.arrival_us, &rec.contacts);
    }

    let res_tel = TouchpadTelemetry::new();
    let mut resampler = TouchpadResampler::default();
    let mut idx = 0usize;
    let mut next_tick_ms: Option<f64> = None;
    let mut latest_input_ms: Option<f64> = None;
    let mut added_lat_sum = 0.0f64;
    let mut added_lat_count = 0u64;

    while idx < records.len() || resampler.has_pending() {
        let next_rec_ms = records.get(idx).map(|r| r.arrival_us as f64 / 1000.0);
        let should_push = match (next_rec_ms, next_tick_ms) {
            (Some(rm), Some(tm)) => rm <= tm,
            (Some(_), None) => true,
            (None, _) => false,
        };

        if should_push {
            let rec = &records[idx];
            let rec_ms = rec.arrival_us as f64 / 1000.0;
            let was_idle = !resampler.has_pending() || next_tick_ms.is_none();
            res_tel.record_rx(
                &rec.transport,
                rec.conn_id,
                rec.seq,
                rec.client_ts_us,
                rec.arrival_us,
                &rec.contacts,
            );
            let outcome = resampler.push(rec.conn_id, rec.contacts.clone(), rec.client_ts_us, rec_ms);
            res_tel.record_resampler(outcome);
            latest_input_ms = Some(rec_ms);
            idx += 1;

            if was_idle && resampler.has_pending() {
                if let Some((cid, contacts)) = resampler.step(rec_ms) {
                    res_tel.record_tx(cid, rec.arrival_us, &contacts);
                    if !contacts.is_empty() {
                        added_lat_count += 1;
                    }
                }
                if resampler.has_pending() {
                    let delay_ms = resampler
                        .next_playout_delay_ms(rec_ms)
                        .unwrap_or(RESAMPLE_TICK_MS)
                        .max(1.0);
                    next_tick_ms = Some(rec_ms + delay_ms);
                } else {
                    next_tick_ms = None;
                }
            }
        } else if let Some(t_ms) = next_tick_ms {
            if let Some((cid, contacts)) = resampler.step(t_ms) {
                let emit_us = (t_ms * 1000.0).round().max(0.0) as u64;
                res_tel.record_tx(cid, emit_us, &contacts);
                if !contacts.is_empty() {
                    if let Some(inp_ms) = latest_input_ms {
                        added_lat_sum += (t_ms - inp_ms).max(0.0);
                        added_lat_count += 1;
                    }
                }
            }
            if resampler.has_pending() {
                next_tick_ms = Some(t_ms + RESAMPLE_TICK_MS);
            } else {
                next_tick_ms = None;
            }
        }
    }

    let avg_added_latency_ms = if added_lat_count > 0 {
        added_lat_sum / added_lat_count as f64
    } else {
        0.0
    };

    Ok(TraceReplayReport {
        total_records: records.len() as u64,
        transport,
        raw: raw_tel.snapshot(false),
        resampled: res_tel.snapshot(false),
        avg_added_latency_ms,
    })
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    fn c(id: u16, x: u16, y: u16) -> TouchContact {
        TouchContact { pointer_id: id, x, y }
    }

    #[test]
    fn burst_arrival_is_paced_evenly_at_125hz_without_jump() {
        let mut r = TouchpadResampler::default();
        let out0 = r.push(1, vec![c(0, 1000, 1000)], Some(0), 0.0);
        assert!(!out0.underrun);
        assert!(r.step(8.0).is_some());

        r.push(1, vec![c(0, 1100, 1000)], Some(8_000), 32.0);
        r.push(1, vec![c(0, 1200, 1000)], Some(16_000), 32.0);
        r.push(1, vec![c(0, 1300, 1000)], Some(24_000), 32.0);

        let s1 = r.step(34.0).expect("should emit first burst frame");
        assert!(s1.1[0].x < 1300);

        let s2 = r.step(42.0);
        let s3 = r.step(50.0);
        let s4 = r.step(58.0);
        let emitted_xs: Vec<u16> = [Some(s1), s2, s3, s4]
            .into_iter()
            .flatten()
            .map(|(_, v)| v[0].x)
            .collect();
        assert!(emitted_xs.len() >= 3);
        assert_eq!(*emitted_xs.last().unwrap(), 1300);
        for w in emitted_xs.windows(2) {
            assert!(w[0] < w[1]);
        }
    }

    #[test]
    fn linear_interpolation_computes_exact_midpoint_for_same_topology() {
        let mut r = TouchpadResampler::default();
        r.push(1, vec![c(0, 1000, 2000)], Some(0), 0.0);
        r.push(1, vec![c(0, 1160, 2080)], Some(16_000), 16.0);

        assert_eq!(r.step(8.0), Some((1, vec![c(0, 1000, 2000)])));
        assert_eq!(r.step(16.0), Some((1, vec![c(0, 1080, 2040)])));
        assert_eq!(r.step(24.0), Some((1, vec![c(0, 1160, 2080)])));
    }

    #[test]
    fn topology_transitions_never_interpolate_and_rapid_tap_separates_down_up() {
        let mut r = TouchpadResampler::default();
        r.push(1, vec![c(0, 4000, 4000)], Some(0), 30.0);
        r.push(1, Vec::new(), Some(6_000), 30.0);

        assert_eq!(r.step(38.0), Some((1, vec![c(0, 4000, 4000)])));
        assert!(r.has_pending());
        assert_eq!(r.step(46.0), Some((1, Vec::new())));
        assert!(!r.has_pending());

        r.push(1, vec![c(0, 5000, 5000)], Some(100_000), 200.0);
        assert_eq!(r.step(208.0), Some((1, vec![c(0, 5000, 5000)])));
        r.push(
            1,
            vec![c(0, 5200, 5000), c(1, 6000, 5000)],
            Some(108_000),
            208.0,
        );
        assert_eq!(r.step(212.0), None);
        assert_eq!(
            r.step(218.0),
            Some((1, vec![c(0, 5200, 5000), c(1, 6000, 5000)]))
        );
    }

    #[test]
    fn no_extrapolation_overshoot_when_finger_stops() {
        let mut r = TouchpadResampler::default();
        r.push(1, vec![c(0, 1000, 1000)], Some(0), 0.0);
        r.push(1, vec![c(0, 1200, 1000)], Some(8_000), 8.0);

        assert_eq!(r.step(8.0), Some((1, vec![c(0, 1000, 1000)])));
        assert_eq!(r.step(16.0), Some((1, vec![c(0, 1200, 1000)])));
        assert_eq!(r.step(24.0), None);
        assert_eq!(r.step(32.0), None);
        assert!(!r.has_pending());
    }

    #[test]
    fn legacy_frames_without_timestamps_are_paced_cleanly() {
        let mut r = TouchpadResampler::default();
        r.push(7, vec![c(0, 3000, 3000)], None, 0.0);
        r.push(7, vec![c(0, 3100, 3000)], None, 0.5);
        r.push(7, vec![c(0, 3200, 3000)], None, 1.0);

        assert_eq!(r.step(8.0), Some((7, vec![c(0, 3000, 3000)])));
        assert_eq!(r.step(16.0), Some((7, vec![c(0, 3100, 3000)])));
        assert_eq!(r.step(24.0), Some((7, vec![c(0, 3200, 3000)])));
    }

    #[test]
    fn u32_timestamp_wraparound_handled_seamlessly() {
        let mut r = TouchpadResampler::default();
        let before_wrap = u32::MAX - 2_000;
        let after_wrap = 6_000u32;

        r.push(1, vec![c(0, 2000, 2000)], Some(before_wrap), 0.0);
        r.push(1, vec![c(0, 2080, 2000)], Some(after_wrap), 8.0);

        assert_eq!(r.step(8.0), Some((1, vec![c(0, 2000, 2000)])));
        assert_eq!(r.step(16.0), Some((1, vec![c(0, 2080, 2000)])));
    }

    #[test]
    fn burst_exceeding_max_queue_span_compresses_without_wiping_intermediate_frames() {
        let mut r = TouchpadResampler::default();
        // Establish connection stream at t=0
        let first = r.push(1, vec![c(0, 1000, 1000)], Some(0), 0.0);
        assert_eq!(first.overflow_drops, 0);
        let _ = r.step(8.0);

        // Deliver a 10-frame curved-arc burst simultaneously at now_ms=80.0 spanning 80ms of client_ts_us
        for i in 1..=10u16 {
            let ts_us = (i as u32) * 8_000;
            let x = 1000 + i * 100;
            let y = 1000 + if i <= 5 { i * 120 } else { (10 - i) * 120 };
            let out = r.push(1, vec![c(0, x, y)], Some(ts_us), 80.0);
            assert_eq!(out.overflow_drops, 0);
        }

        let max_playout = r
            .queue
            .iter()
            .map(|f| f.playout_ms)
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            max_playout <= 80.0 + MAX_QUEUE_SPAN_MS + 0.01,
            "compressed tail playout {max_playout} exceeded bound"
        );
        assert_eq!(r.queue.len(), 10);

        let mut emitted = Vec::new();
        for tick in 0..=10 {
            let t = 80.0 + (tick as f64) * RESAMPLE_TICK_MS;
            if let Some((_, contacts)) = r.step(t) {
                emitted.push(contacts[0]);
            }
        }
        assert!(
            emitted.iter().any(|pt| pt.y >= 1300),
            "curved intermediate apex should be preserved: {emitted:?}"
        );
        assert_eq!(emitted.last().copied(), Some(c(0, 2000, 1000)));
    }

    #[test]
    fn telemetry_tracks_gaps_stutters_vel_spikes_and_resets_cleanly() {
        let tel = TouchpadTelemetry::new();
        tel.record_rx("lan_udp", 1, 10, Some(0), 10_000, &[c(0, 1000, 1000)]);
        // Gap of 20ms and missed seq=11, plus +12ms network jitter
        tel.record_rx("lan_udp", 1, 12, Some(8_000), 30_000, &[c(0, 1100, 1000)]);
        tel.record_udp_ooo_drop();

        // Simulate steady velocity then sudden burst spike on TX
        tel.record_tx(1, 10_000, &[c(0, 1000, 1000)]);
        tel.record_tx(1, 18_000, &[c(0, 1080, 1000)]); // dt=8ms, dist=80 -> speed=10
        tel.record_tx(1, 36_000, &[c(0, 1160, 1000)]); // dt=18ms (>16ms stutter)
        tel.record_tx(1, 37_000, &[c(0, 1360, 1000)]); // dt=1ms, dist=200 -> speed=200 >> 2.5*4.44 -> vel spike!

        let snap = tel.snapshot(true);
        assert_eq!(snap.last_transport, "lan_udp");
        assert_eq!(snap.rx_frames, 2);
        assert_eq!(snap.tx_frames, 4);
        assert_eq!(snap.udp_seq_gaps, 1);
        assert_eq!(snap.udp_ooo_drops, 1);
        assert_eq!(snap.stutter_gt16ms, 1);
        assert_eq!(snap.stutter_gt24ms, 0);
        assert_eq!(snap.vel_spike_count, 1);
        assert!((snap.client_dt.p50_ms - 8.0).abs() < 0.01);
        assert!((snap.rx_gap.p50_ms - 20.0).abs() < 0.01);
        assert!((snap.net_jitter.p50_ms - 12.0).abs() < 0.01);

        let after_reset = tel.snapshot(false);
        assert_eq!(after_reset.rx_frames, 0);
        assert_eq!(after_reset.tx_frames, 0);
        assert_eq!(after_reset.vel_spike_count, 0);
    }

    #[test]
    fn trace_record_and_offline_replay_compares_raw_vs_resampled() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let trace_path = std::env::temp_dir().join(format!(
            "silentinput_trace_{}_{}.jsonl",
            std::process::id(),
            nanos
        ));

        let tel = TouchpadTelemetry::new();
        tel.start_recording(&trace_path).unwrap();

        // Simulate normal start (0ms, 8ms) followed by Wi-Fi stall + burst (30ms, 30.3ms, 30.6ms)
        tel.record_rx("lan_udp", 2, 1, Some(0), 100_000, &[c(0, 4000, 4000)]);
        tel.record_rx("lan_udp", 2, 2, Some(8_000), 108_000, &[c(0, 4120, 4000)]);
        tel.record_rx("lan_udp", 2, 3, Some(16_000), 130_000, &[c(0, 4240, 4000)]);
        tel.record_rx("lan_udp", 2, 4, Some(24_000), 130_300, &[c(0, 4360, 4000)]);
        tel.record_rx("lan_udp", 2, 5, Some(32_000), 130_600, &[c(0, 4480, 4000)]);
        tel.record_rx("lan_udp", 2, 6, Some(40_000), 138_600, &[c(0, 4600, 4000)]);
        tel.record_rx("lan_udp", 2, 7, Some(48_000), 146_600, &[]);

        let stopped = tel.stop_recording();
        assert_eq!(stopped.recorded_frames, 7);
        assert!(stopped.recording_path.is_none());

        let report = replay_trace_file(&trace_path, Locale::En).unwrap();
        assert_eq!(report.total_records, 7);
        assert_eq!(report.transport, "lan_udp");
        assert!(report.raw.stutter_gt16ms >= 1);
        assert!(report.raw.vel_spike_count >= 1);
        assert_eq!(report.resampled.stutter_gt24ms, 0);
        assert_eq!(report.resampled.vel_spike_count, 0);
        assert!(report.resampled.tx_gap.max_ms < report.raw.tx_gap.max_ms);
        assert!(report.avg_added_latency_ms >= 0.0);

        let _ = fs::remove_file(&trace_path);
    }
}
