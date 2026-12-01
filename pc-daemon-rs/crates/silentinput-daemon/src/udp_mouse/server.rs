use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use evdev::{EventType, InputEvent, RelativeAxisType};
use tokio::net::UdpSocket;

use crate::input::InputController;
use crate::touchpad_pacer::TouchpadPacer;
use super::codec::{
    decode_udp_packet_action, seal_udp_packet, DecodedUdpMove, UdpPacketAction, PKT_TOUCH_ACK,
};
use super::session::{UdpSession, UdpSessionRegistry, DIR_SERVER_TO_CLIENT};

const TOUCH_KEEPAWAKE_INTERVAL: std::time::Duration = std::time::Duration::from_millis(20);
const TOUCH_KEEPAWAKE_IDLE_TIMEOUT: std::time::Duration = std::time::Duration::from_millis(160);
pub(super) const UDP_PACER_INTERVAL: std::time::Duration = std::time::Duration::from_millis(5);
const UDP_SMOOTHER_DRAIN_RATIO: f64 = 0.78;
const UDP_SMOOTHER_SNAP_THRESHOLD: i32 = 4;
const UDP_BURST_SMOOTH_THRESHOLD: i32 = 40;

#[derive(Default)]
pub(super) struct UdpMoveSmoother {
    pending_dx: i32,
    pending_dy: i32,
    last_emit: Option<tokio::time::Instant>,
}

impl UdpMoveSmoother {
    pub(super) fn push(&mut self, dx: i32, dy: i32) {
        self.pending_dx = self.pending_dx.saturating_add(dx);
        self.pending_dy = self.pending_dy.saturating_add(dy);
    }

    pub(super) fn has_pending(&self) -> bool {
        self.pending_dx != 0 || self.pending_dy != 0
    }

    pub(super) fn next_deadline(&self) -> Option<tokio::time::Instant> {
        if self.has_pending() {
            self.last_emit.map(|t| t + UDP_PACER_INTERVAL)
        } else {
            None
        }
    }

    pub(super) fn take_step(&mut self, now: tokio::time::Instant) -> Option<(i32, i32)> {
        if !self.has_pending() {
            return None;
        }
        if let Some(last) = self.last_emit {
            if now.duration_since(last) < UDP_PACER_INTERVAL {
                return None;
            }
        }
        let max_abs = self.pending_dx.abs().max(self.pending_dy.abs());
        let (step_x, step_y) = if max_abs <= UDP_SMOOTHER_SNAP_THRESHOLD {
            (self.pending_dx, self.pending_dy)
        } else {
            let sx = (self.pending_dx as f64 * UDP_SMOOTHER_DRAIN_RATIO).round() as i32;
            let sy = (self.pending_dy as f64 * UDP_SMOOTHER_DRAIN_RATIO).round() as i32;
            (sx, sy)
        };
        self.pending_dx -= step_x;
        self.pending_dy -= step_y;
        self.last_emit = Some(now);
        Some((step_x, step_y))
    }

    fn drain_all(&mut self) -> Option<(i32, i32)> {
        if !self.has_pending() {
            return None;
        }
        let dx = self.pending_dx;
        let dy = self.pending_dy;
        self.pending_dx = 0;
        self.pending_dy = 0;
        self.last_emit = Some(tokio::time::Instant::now());
        Some((dx, dy))
    }
}


fn emit_rel_move(input: &dyn InputController, dx: i32, dy: i32) {
    if (dx == 0 && dy == 0) || !input.ensure_ready(false) {
        return;
    }
    let mut events = Vec::with_capacity(2);
    if dx != 0 {
        events.push(InputEvent::new(
            EventType::RELATIVE,
            RelativeAxisType::REL_X.0,
            dx,
        ));
    }
    if dy != 0 {
        events.push(InputEvent::new(
            EventType::RELATIVE,
            RelativeAxisType::REL_Y.0,
            dy,
        ));
    }
    input.emit_uinput_events(&events);
}

fn emit_wheel_frames(input: &dyn InputController, session: &UdpSession, frames: &[DecodedUdpMove]) {
    if !frames.iter().any(|f| f.wheel != 0) || !input.ensure_ready(false) {
        return;
    }
    let now = std::time::Instant::now();
    let mut events = Vec::with_capacity(frames.len() * 2);
    {
        let mut vacc = session.wheel_hi_acc.lock().unwrap_or_else(|e| e.into_inner());
        let mut hacc = session.hwheel_hi_acc.lock().unwrap_or_else(|e| e.into_inner());
        for f in frames {
            if f.wheel != 0 {
                let acc = if f.is_hwheel { &mut hacc } else { &mut vacc };
                let (raw_hi, raw_detent) = if f.is_hi_res {
                    (f.wheel, 0)
                } else {
                    (0, f.wheel)
                };
                acc.push_wheel_events_at(raw_hi, raw_detent, f.is_hwheel, now, &mut events);
            }
        }
    }
    if !events.is_empty() {
        input.emit_uinput_events(&events);
    }
}


#[cfg(test)]
pub fn handle_udp_packet(
    packet: &[u8],
    peer_addr: SocketAddr,
    registry: &UdpSessionRegistry,
    input: &dyn InputController,
) -> Option<Vec<u8>> {
    match decode_udp_packet_action(packet, peer_addr, registry)? {
        UdpPacketAction::ProbeAck(reply) => Some(reply),
        UdpPacketAction::MoveFrames {
            session,
            seq,
            frames,
        } => {
            if input.ensure_ready(false) {
                let mut sum_dx = 0i32;
                let mut sum_dy = 0i32;
                let mut has_wheel = false;
                for f in &frames {
                    sum_dx = sum_dx.saturating_add(f.dx);
                    sum_dy = sum_dy.saturating_add(f.dy);
                    if f.wheel != 0 {
                        has_wheel = true;
                    }
                }
                if sum_dx != 0 || sum_dy != 0 || has_wheel {
                    let mut events = Vec::with_capacity(4);
                    if sum_dx != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_X.0,
                            sum_dx,
                        ));
                    }
                    if sum_dy != 0 {
                        events.push(InputEvent::new(
                            EventType::RELATIVE,
                            RelativeAxisType::REL_Y.0,
                            sum_dy,
                        ));
                    }
                    if has_wheel {
                        let now = std::time::Instant::now();
                        let mut vacc = session.wheel_hi_acc.lock().unwrap_or_else(|e| e.into_inner());
                        let mut hacc = session.hwheel_hi_acc.lock().unwrap_or_else(|e| e.into_inner());
                        for f in &frames {
                            if f.wheel != 0 {
                                let acc = if f.is_hwheel { &mut hacc } else { &mut vacc };
                                let (raw_hi, raw_detent) = if f.is_hi_res {
                                    (f.wheel, 0)
                                } else {
                                    (0, f.wheel)
                                };
                                acc.push_wheel_events_at(
                                    raw_hi,
                                    raw_detent,
                                    f.is_hwheel,
                                    now,
                                    &mut events,
                                );
                            }
                        }
                    }
                    if !events.is_empty() {
                        input.emit_uinput_events(&events);
                    }
                }
            }
            session.mark_applied(seq);
            None
        }
        UdpPacketAction::TouchpadFrame {
            session,
            seq,
            contacts,
            client_ts_us: _,
        } => {
            input.apply_touchpad_frame(session.conn_id, &contacts);
            session.mark_applied(seq);
            None
        }
        UdpPacketAction::TouchpadDroppedOoo => None,
    }
}

fn flush_pending_seqs(pending: &mut Vec<(Arc<UdpSession>, u64)>) {
    for (sess, seq) in pending.drain(..) {
        sess.mark_applied(seq);
    }
}

struct ActiveTouchKeepAwake {
    session: Arc<UdpSession>,
    peer_addr: SocketAddr,
    last_rx: tokio::time::Instant,
    next_send: tokio::time::Instant,
}

fn seal_touch_ack(session: &UdpSession) -> Option<Vec<u8>> {
    let ack_seq = session.server_seq.fetch_add(1, Ordering::Relaxed) + 1;
    seal_udp_packet(
        &session.key,
        PKT_TOUCH_ACK,
        session.session_id,
        DIR_SERVER_TO_CLIENT,
        ack_seq,
        &[],
    )
}

pub async fn run_udp_mouse_server(
    socket: UdpSocket,
    registry: Arc<UdpSessionRegistry>,
    input: Arc<dyn InputController>,
    touchpad_pacer: Option<Arc<TouchpadPacer>>,
) {
    let mut buf = [0u8; 256];
    let mut smoother = UdpMoveSmoother::default();
    let mut pending_smoother_seqs: Vec<(Arc<UdpSession>, u64)> = Vec::new();
    let mut touch_keepawake: Option<ActiveTouchKeepAwake> = None;

    loop {
        let flush_deadline = smoother.next_deadline();
        let keepawake_deadline = touch_keepawake.as_ref().map(|ka| ka.next_send);
        let pacer_sleep = async {
            if let Some(deadline) = flush_deadline {
                tokio::time::sleep_until(deadline).await;
            } else {
                std::future::pending::<()>().await;
            }
        };
        let keepawake_sleep = async {
            if let Some(deadline) = keepawake_deadline {
                tokio::time::sleep_until(deadline).await;
            } else {
                std::future::pending::<()>().await;
            }
        };

        tokio::select! {
            recv_res = socket.recv_from(&mut buf) => {
                match recv_res {
                    Ok((len, peer_addr)) => {
                        match decode_udp_packet_action(&buf[..len], peer_addr, &registry) {
                            Some(UdpPacketAction::ProbeAck(reply)) => {
                                let _ = socket.send_to(&reply, peer_addr).await;
                            }
                            Some(UdpPacketAction::TouchpadFrame {
                                session,
                                seq,
                                contacts,
                                client_ts_us,
                            }) => {
                                let has_contacts = !contacts.is_empty();
                                if let Some(pacer) = &touchpad_pacer {
                                    pacer.telemetry().record_rx(
                                        "lan_udp",
                                        session.conn_id,
                                        seq,
                                        client_ts_us,
                                        crate::touchpad_pacer::monotonic_us(),
                                        &contacts,
                                    );
                                    pacer.push_frame(session.conn_id, contacts, client_ts_us);
                                } else {
                                    input.apply_touchpad_frame(session.conn_id, &contacts);
                                }
                                session.mark_applied(seq);
                                if has_contacts && client_ts_us.is_some() {
                                    let now = tokio::time::Instant::now();
                                    let should_send_now = match &touch_keepawake {
                                        Some(ka)
                                            if ka.session.session_id == session.session_id
                                                && ka.peer_addr == peer_addr =>
                                        {
                                            now >= ka.next_send
                                        }
                                        _ => true,
                                    };
                                    let next_send = if should_send_now {
                                        if let Some(ack) = seal_touch_ack(&session) {
                                            let _ = socket.send_to(&ack, peer_addr).await;
                                        }
                                        now + TOUCH_KEEPAWAKE_INTERVAL
                                    } else {
                                        touch_keepawake
                                            .as_ref()
                                            .map_or(now + TOUCH_KEEPAWAKE_INTERVAL, |ka| ka.next_send)
                                    };
                                    touch_keepawake = Some(ActiveTouchKeepAwake {
                                        session,
                                        peer_addr,
                                        last_rx: now,
                                        next_send,
                                    });
                                } else if !has_contacts {
                                    touch_keepawake = None;
                                }
                            }
                            Some(UdpPacketAction::TouchpadDroppedOoo) => {
                                if let Some(pacer) = &touchpad_pacer {
                                    pacer.telemetry().record_udp_ooo_drop();
                                }
                            }
                            Some(UdpPacketAction::MoveFrames { session, seq, frames }) => {
                                emit_wheel_frames(&*input, &session, &frames);
                                let mut frame_dx = 0i32;
                                let mut frame_dy = 0i32;
                                for f in &frames {
                                    frame_dx = frame_dx.saturating_add(f.dx);
                                    frame_dy = frame_dy.saturating_add(f.dy);
                                }
                                if frame_dx == 0 && frame_dy == 0 {
                                    if !smoother.has_pending() {
                                        session.mark_applied(seq);
                                    } else {
                                        pending_smoother_seqs.push((session, seq));
                                    }
                                } else {
                                    let is_burst = frames.len() > 1
                                        || smoother.has_pending()
                                        || frame_dx.abs().max(frame_dy.abs())
                                            > UDP_BURST_SMOOTH_THRESHOLD;
                                    if !is_burst {
                                        // Pass normal single frames directly to kernel uinput with zero pacing jitter.
                                        emit_rel_move(&*input, frame_dx, frame_dy);
                                        session.mark_applied(seq);
                                    } else {
                                        smoother.push(frame_dx, frame_dy);
                                        if let Some((sx, sy)) =
                                            smoother.take_step(tokio::time::Instant::now())
                                        {
                                            emit_rel_move(&*input, sx, sy);
                                        }
                                        if !smoother.has_pending() {
                                            flush_pending_seqs(&mut pending_smoother_seqs);
                                            session.mark_applied(seq);
                                        } else {
                                            pending_smoother_seqs.push((session, seq));
                                        }
                                    }
                                }
                            }
                            None => {}
                        }
                    }
                    Err(err) => {
                        eprintln!("[SilentInput] UDP mouse recv error: {err}");
                        tokio::time::sleep(std::time::Duration::from_millis(20)).await;
                    }
                }
            }
            _ = pacer_sleep, if flush_deadline.is_some() => {
                let now = tokio::time::Instant::now();
                let step_time = flush_deadline.map_or(now, |d| now.max(d));
                if let Some((sx, sy)) = smoother.take_step(step_time) {
                    emit_rel_move(&*input, sx, sy);
                }
                if !smoother.has_pending() {
                    flush_pending_seqs(&mut pending_smoother_seqs);
                }
            }
            _ = registry.flush_notify.notified() => {
                if let Some((dx, dy)) = smoother.drain_all() {
                    emit_rel_move(&*input, dx, dy);
                }
                flush_pending_seqs(&mut pending_smoother_seqs);
            }
            _ = keepawake_sleep, if keepawake_deadline.is_some() => {
                let now = tokio::time::Instant::now();
                let expired = touch_keepawake.as_ref().is_some_and(|ka| {
                    now.duration_since(ka.last_rx) >= TOUCH_KEEPAWAKE_IDLE_TIMEOUT
                });
                if expired {
                    touch_keepawake = None;
                } else if let Some(ka) = touch_keepawake.as_mut() {
                    if let Some(ack) = seal_touch_ack(&ka.session) {
                        let _ = socket.send_to(&ack, ka.peer_addr).await;
                    }
                    ka.next_send = now + TOUCH_KEEPAWAKE_INTERVAL;
                }
            }
        }
    }
}

