use std::net::SocketAddr;
use std::sync::atomic::Ordering;
use std::sync::Arc;

use ring::aead::{Aad, LessSafeKey, Nonce};
use silentinput_core::acl::normalize_ip_str;

use crate::input::{TouchContact, TOUCHPAD_MAX_SLOTS};

use super::session::{UdpSession, UdpSessionRegistry, DIR_CLIENT_TO_SERVER, DIR_SERVER_TO_CLIENT};

pub const UDP_MAGIC: [u8; 2] = *b"SI";
pub const UDP_VERSION: u8 = 0x01;
pub const PKT_PROBE: u8 = 0x01;
pub const PKT_PROBE_ACK: u8 = 0x02;
pub const PKT_MOUSE_MOVE: u8 = 0x03;
pub const PKT_TOUCHPAD: u8 = 0x04;
pub const PKT_TOUCH_ACK: u8 = 0x05;


pub const FLAG_HI_RES_WHEEL: u16 = 0x0001;
pub const FLAG_FEC_PREV1: u16 = 0x0002;
pub const FLAG_FEC_PREV2: u16 = 0x0004;
pub const FLAG_HWHEEL: u16 = 0x0008;

pub const HEADER_LEN: usize = 20;
pub const GCM_TAG_LEN: usize = 16;
pub const MAX_UDP_PACKET_LEN: usize = 128;

pub(super) fn make_nonce(dir: u32, seq: u64) -> Nonce {
    let mut bytes = [0u8; 12];
    bytes[0..4].copy_from_slice(&dir.to_be_bytes());
    bytes[4..12].copy_from_slice(&seq.to_be_bytes());
    Nonce::assume_unique_for_key(bytes)
}

pub fn seal_udp_packet(
    key: &LessSafeKey,
    pkt_type: u8,
    session_id: u64,
    dir: u32,
    seq: u64,
    plaintext: &[u8],
) -> Option<Vec<u8>> {
    if plaintext.len() + HEADER_LEN + GCM_TAG_LEN > MAX_UDP_PACKET_LEN {
        return None;
    }
    let mut out = Vec::with_capacity(HEADER_LEN + plaintext.len() + GCM_TAG_LEN);
    out.extend_from_slice(&UDP_MAGIC);
    out.push(UDP_VERSION);
    out.push(pkt_type);
    out.extend_from_slice(&session_id.to_be_bytes());
    out.extend_from_slice(&seq.to_be_bytes());

    let mut aad_bytes = [0u8; HEADER_LEN];
    aad_bytes.copy_from_slice(&out[..HEADER_LEN]);

    out.extend_from_slice(plaintext);
    let mut payload_and_tag = out.split_off(HEADER_LEN);
    key.seal_in_place_append_tag(
        make_nonce(dir, seq),
        Aad::from(&aad_bytes),
        &mut payload_and_tag,
    )
    .ok()?;
    out.extend_from_slice(&payload_and_tag);
    Some(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) struct DecodedUdpMove {
    pub(super) dx: i32,
    pub(super) dy: i32,
    pub(super) wheel: i32,
    pub(super) is_hi_res: bool,
    pub(super) is_hwheel: bool,
}

pub(super) enum UdpPacketAction {
    ProbeAck(Vec<u8>),
    MoveFrames {
        session: Arc<UdpSession>,
        seq: u64,
        frames: Vec<DecodedUdpMove>,
    },
    TouchpadFrame {
        session: Arc<UdpSession>,
        seq: u64,
        contacts: Vec<TouchContact>,
        client_ts_us: Option<u32>,
    },
    TouchpadDroppedOoo,
}

fn parse_move_frame(bytes: &[u8]) -> (DecodedUdpMove, u16) {
    let dx = i16::from_be_bytes([bytes[0], bytes[1]]) as i32;
    let dy = i16::from_be_bytes([bytes[2], bytes[3]]) as i32;
    let wheel = i16::from_be_bytes([bytes[4], bytes[5]]) as i32;
    let flags = u16::from_be_bytes([bytes[6], bytes[7]]);
    (
        DecodedUdpMove {
            dx,
            dy,
            wheel,
            is_hi_res: (flags & FLAG_HI_RES_WHEEL) != 0,
            is_hwheel: (flags & FLAG_HWHEEL) != 0,
        },
        flags,
    )
}


pub(super) fn decode_udp_packet_action(
    packet: &[u8],
    peer_addr: SocketAddr,
    registry: &UdpSessionRegistry,
) -> Option<UdpPacketAction> {
    if packet.len() < HEADER_LEN + GCM_TAG_LEN || packet.len() > MAX_UDP_PACKET_LEN {
        return None;
    }
    if packet[0..2] != UDP_MAGIC || packet[2] != UDP_VERSION {
        return None;
    }

    let pkt_type = packet[3];
    if pkt_type != PKT_PROBE && pkt_type != PKT_MOUSE_MOVE && pkt_type != PKT_TOUCHPAD {
        return None;
    }

    let session_id = u64::from_be_bytes(packet[4..12].try_into().ok()?);
    let seq = u64::from_be_bytes(packet[12..20].try_into().ok()?);
    if seq == 0 {
        return None;
    }

    let session = registry.get_session(session_id)?;
    let norm_ip = normalize_ip_str(&peer_addr.ip().to_string());
    if norm_ip != session.peer_ip {
        return None;
    }

    let mut ct_buf = [0u8; MAX_UDP_PACKET_LEN];
    let ct_len = packet.len() - HEADER_LEN;
    ct_buf[..ct_len].copy_from_slice(&packet[HEADER_LEN..]);

    let pt = session
        .key
        .open_in_place(
            make_nonce(DIR_CLIENT_TO_SERVER, seq),
            Aad::from(&packet[..HEADER_LEN]),
            &mut ct_buf[..ct_len],
        )
        .ok()?;

    // Enforce anti-replay ONLY after cryptographic authentication succeeds
    let mut replay = session.replay.lock().unwrap_or_else(|e| e.into_inner());
    if !replay.check_and_update(seq) {
        return None;
    }

    match pkt_type {
        PKT_PROBE => {
            if pt.len() < 4 {
                return None;
            }
            drop(replay);
            if !session.probe_logged.swap(true, Ordering::AcqRel) {
                println!(
                    "[SilentInput] UDP low-latency mouse verified for {peer_addr} (session {session_id:016x})"
                );
            }
            let ack_seq = session.server_seq.fetch_add(1, Ordering::Relaxed) + 1;
            seal_udp_packet(
                &session.key,
                PKT_PROBE_ACK,
                session_id,
                DIR_SERVER_TO_CLIENT,
                ack_seq,
                &pt[..4],
            )
            .map(UdpPacketAction::ProbeAck)
        }
        PKT_MOUSE_MOVE => {
            if pt.len() < 8 {
                return None;
            }
            let (cur_frame, cur_flags) = parse_move_frame(&pt[0..8]);
            let mut frames = Vec::with_capacity(3);
            if (cur_flags & FLAG_FEC_PREV2) != 0
                && pt.len() >= 24
                && seq > 2
                && replay.check_and_update(seq - 2)
            {
                frames.push(parse_move_frame(&pt[16..24]).0);
            }
            if (cur_flags & FLAG_FEC_PREV1) != 0
                && pt.len() >= 16
                && seq > 1
                && replay.check_and_update(seq - 1)
            {
                frames.push(parse_move_frame(&pt[8..16]).0);
            }
            frames.push(cur_frame);
            drop(replay);
            Some(UdpPacketAction::MoveFrames {
                session,
                seq,
                frames,
            })
        }
        PKT_TOUCHPAD => {
            if pt.is_empty() {
                return None;
            }
            let count = pt[0] as usize;
            let base_len = 1 + count * 6;
            if count > TOUCHPAD_MAX_SLOTS || pt.len() < base_len {
                return None;
            }
            let client_ts_us = if pt.len() >= base_len + 4 {
                Some(u32::from_be_bytes([
                    pt[base_len],
                    pt[base_len + 1],
                    pt[base_len + 2],
                    pt[base_len + 3],
                ]))
            } else {
                None
            };
            drop(replay);
            // Enforce strict monotonic ordering for absolute multi-touch snapshots so delayed
            // UDP datagrams never teleport fingers backwards.
            let prev = session.last_touch_seq.fetch_max(seq, Ordering::AcqRel);
            if seq <= prev {
                return Some(UdpPacketAction::TouchpadDroppedOoo);
            }
            let mut contacts = Vec::with_capacity(count);
            for i in 0..count {
                let off = 1 + i * 6;
                let pointer_id = u16::from_be_bytes([pt[off], pt[off + 1]]);
                let x = u16::from_be_bytes([pt[off + 2], pt[off + 3]]);
                let y = u16::from_be_bytes([pt[off + 4], pt[off + 5]]);
                contacts.push(TouchContact { pointer_id, x, y });
            }
            Some(UdpPacketAction::TouchpadFrame {
                session,
                seq,
                contacts,
                client_ts_us,
            })
        }
        _ => None,
    }
}

pub fn encode_base64(bytes: &[u8]) -> String {
    silentinput_core::config::encode_base64_std(bytes)
}

