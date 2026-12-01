use super::*;
use std::net::{IpAddr, Ipv4Addr, SocketAddr};
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use super::codec::make_nonce;

use evdev::{EventType, RelativeAxisType};
use ring::aead::{Aad, LessSafeKey, UnboundKey, AES_256_GCM};
use tokio::net::UdpSocket;

use crate::input::{InputController, TimedWheelAcc, TouchContact};
use crate::test_support::MockInputController;

fn decode_base64_for_test(s: &str) -> Vec<u8> {
    silentinput_core::config::decode_base64_std(s).unwrap()
}

#[test]
fn base64_matches_standard_rfc4648_vectors() {
    assert_eq!(encode_base64(b""), "");
    assert_eq!(encode_base64(b"f"), "Zg==");
    assert_eq!(encode_base64(b"fo"), "Zm8=");
    assert_eq!(encode_base64(b"foo"), "Zm9v");
    assert_eq!(encode_base64(b"foobar"), "Zm9vYmFy");
}

#[test]
fn replay_window_handles_ordering_duplicates_and_stale_packets() {
    let mut rw = ReplayWindow::default();
    assert!(!rw.check_and_update(0));
    assert!(rw.check_and_update(1));
    assert!(rw.check_and_update(2));
    assert!(!rw.check_and_update(2)); // duplicate rejected
    assert!(rw.check_and_update(5));
    assert!(rw.check_and_update(4)); // out-of-order within window accepted once
    assert!(!rw.check_and_update(4)); // replay rejected
    assert!(rw.check_and_update(100));
    assert!(!rw.check_and_update(36)); // > 64 behind highest_seq rejected
    assert!(rw.check_and_update(37)); // 100 - 37 = 63 < 64 still valid
}

#[test]
fn udp_probe_mouse_move_ip_binding_and_anti_replay() {
    let registry = UdpSessionRegistry::new(53318, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("::ffff:192.168.1.50", 1).unwrap();
    assert_eq!(creds.port, 53318);
    assert_eq!(registry.session_count(), 1);

    let key_bytes = decode_base64_for_test(&creds.key_b64);
    assert_eq!(key_bytes.len(), 32);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());

    let valid_peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)), 44444);
    let spoofed_peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 99)), 44444);

    // 1. Valid probe returns decryptable PROBE_ACK echoing 4-byte payload
    let probe_pkt = seal_udp_packet(
        &client_key,
        PKT_PROBE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        1,
        &0x11223344u32.to_be_bytes(),
    )
    .unwrap();
    let ack = handle_udp_packet(&probe_pkt, valid_peer, &registry, &*input).unwrap();
    assert_eq!(&ack[0..2], &UDP_MAGIC);
    assert_eq!(ack[3], PKT_PROBE_ACK);
    let ack_seq = u64::from_be_bytes(ack[12..20].try_into().unwrap());
    let mut ack_ct = ack[HEADER_LEN..].to_vec();
    let ack_pt = client_key
        .open_in_place(
            make_nonce(DIR_SERVER_TO_CLIENT, ack_seq),
            Aad::from(&ack[..HEADER_LEN]),
            &mut ack_ct,
        )
        .unwrap();
    assert_eq!(ack_pt, &0x11223344u32.to_be_bytes());

    // 2. Spoofed source IP is silently rejected even with valid ciphertext
    let move_payload = {
        let mut p = Vec::with_capacity(8);
        p.extend_from_slice(&12i16.to_be_bytes());
        p.extend_from_slice(&(-7i16).to_be_bytes());
        p.extend_from_slice(&0i16.to_be_bytes());
        p.extend_from_slice(&0u16.to_be_bytes());
        p
    };
    let move_pkt = seal_udp_packet(
        &client_key,
        PKT_MOUSE_MOVE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        2,
        &move_payload,
    )
    .unwrap();
    assert!(handle_udp_packet(&move_pkt, spoofed_peer, &registry, &*input).is_none());
    assert!(input.uinput_events.lock().unwrap().is_empty());

    // 3. Valid peer accepts seq=2 and emits REL_X + REL_Y
    assert!(handle_udp_packet(&move_pkt, valid_peer, &registry, &*input).is_none());
    {
        let evs = input.uinput_events.lock().unwrap();
        assert_eq!(evs.len(), 1);
        assert_eq!(
            evs[0],
            vec![
                (EventType::RELATIVE.0, RelativeAxisType::REL_X.0, 12),
                (EventType::RELATIVE.0, RelativeAxisType::REL_Y.0, -7),
            ]
        );
    }

    // 4. Replaying seq=2 is rejected
    assert!(handle_udp_packet(&move_pkt, valid_peer, &registry, &*input).is_none());
    assert_eq!(input.uinput_events.lock().unwrap().len(), 1);

    // 5. Removing session invalidates further packets
    registry.remove_session(creds.session_id);
    assert_eq!(registry.session_count(), 0);
    let move_pkt3 = seal_udp_packet(
        &client_key,
        PKT_MOUSE_MOVE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        3,
        &move_payload,
    )
    .unwrap();
    assert!(handle_udp_packet(&move_pkt3, valid_peer, &registry, &*input).is_none());
    assert_eq!(input.uinput_events.lock().unwrap().len(), 1);
}

#[test]
fn udp_hi_res_wheel_accumulates_to_detents_and_preserves_legacy() {
    let registry = UdpSessionRegistry::new(53318, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("192.168.1.50", 2).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());
    let peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)), 44445);

    let make_pkt = |seq: u64, wheel: i16, flags: u16| {
        let mut p = Vec::with_capacity(8);
        p.extend_from_slice(&0i16.to_be_bytes());
        p.extend_from_slice(&0i16.to_be_bytes());
        p.extend_from_slice(&wheel.to_be_bytes());
        p.extend_from_slice(&flags.to_be_bytes());
        seal_udp_packet(
            &client_key,
            PKT_MOUSE_MOVE,
            creds.session_id,
            DIR_CLIENT_TO_SERVER,
            seq,
            &p,
        )
        .unwrap()
    };

    // 1. Hi-res 70 units -> only REL_WHEEL_HI_RES=70 (< 120 threshold)
    assert!(handle_udp_packet(&make_pkt(1, 70, FLAG_HI_RES_WHEEL), peer, &registry, &*input).is_none());
    // 2. Another hi-res 70 units -> sum 140 >= 120 -> emits REL_WHEEL_HI_RES=70 AND REL_WHEEL=1 (remainder 20)
    assert!(handle_udp_packet(&make_pkt(2, 70, FLAG_HI_RES_WHEEL), peer, &registry, &*input).is_none());
    // 3. Legacy detent (flags=0, wheel=-1) -> emits REL_WHEEL=-1 AND REL_WHEEL_HI_RES=-120
    assert!(handle_udp_packet(&make_pkt(3, -1, 0), peer, &registry, &*input).is_none());

    let evs = input.uinput_events.lock().unwrap();
    assert_eq!(evs.len(), 3);
    assert_eq!(
        evs[0],
        vec![(EventType::RELATIVE.0, RelativeAxisType::REL_WHEEL_HI_RES.0, 70)]
    );
    assert_eq!(
        evs[1],
        vec![
            (EventType::RELATIVE.0, RelativeAxisType::REL_WHEEL_HI_RES.0, 70),
            (EventType::RELATIVE.0, RelativeAxisType::REL_WHEEL.0, 1),
        ]
    );
    assert_eq!(
        evs[2],
        vec![
            (EventType::RELATIVE.0, RelativeAxisType::REL_WHEEL.0, -1),
            (EventType::RELATIVE.0, RelativeAxisType::REL_WHEEL_HI_RES.0, -120),
        ]
    );
}

#[test]
fn udp_fec_recovers_dropped_packets_and_rejects_late_duplicates() {
    let registry = UdpSessionRegistry::new(53318, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("192.168.1.50", 2).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());
    let peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)), 44446);

    let encode_frame = |dx: i16, dy: i16, wheel: i16, flags: u16| -> [u8; 8] {
        let mut b = [0u8; 8];
        b[0..2].copy_from_slice(&dx.to_be_bytes());
        b[2..4].copy_from_slice(&dy.to_be_bytes());
        b[4..6].copy_from_slice(&wheel.to_be_bytes());
        b[6..8].copy_from_slice(&flags.to_be_bytes());
        b
    };

    // 1. seq=1 arrives normally
    let pkt1 = seal_udp_packet(
        &client_key,
        PKT_MOUSE_MOVE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        1,
        &encode_frame(5, -2, 0, 0),
    )
    .unwrap();
    assert!(handle_udp_packet(&pkt1, peer, &registry, &*input).is_none());

    // 2. seq=2 (dx=10, dy=1) and seq=3 (dx=12, dy=2) are dropped; seq=4 arrives with FEC history!
    let pkt2_lost = seal_udp_packet(
        &client_key,
        PKT_MOUSE_MOVE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        2,
        &encode_frame(10, 1, 0, 0),
    )
    .unwrap();
    let mut pt4 = Vec::with_capacity(24);
    pt4.extend_from_slice(&encode_frame(8, -4, 0, FLAG_FEC_PREV1 | FLAG_FEC_PREV2));
    pt4.extend_from_slice(&encode_frame(12, 2, 0, 0)); // prev1 = seq 3
    pt4.extend_from_slice(&encode_frame(10, 1, 0, 0)); // prev2 = seq 2
    let pkt4 = seal_udp_packet(
        &client_key,
        PKT_MOUSE_MOVE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        4,
        &pt4,
    )
    .unwrap();
    assert!(handle_udp_packet(&pkt4, peer, &registry, &*input).is_none());

    // 3. Delayed seq=2 arrives later -> must be ignored because FEC already applied seq=2
    assert!(handle_udp_packet(&pkt2_lost, peer, &registry, &*input).is_none());

    let evs = input.uinput_events.lock().unwrap();
    assert_eq!(evs.len(), 2);
    assert_eq!(
        evs[0],
        vec![
            (EventType::RELATIVE.0, RelativeAxisType::REL_X.0, 5),
            (EventType::RELATIVE.0, RelativeAxisType::REL_Y.0, -2),
        ]
    );
    // Combined recovered seq=2 (10,1) + seq=3 (12,2) + seq=4 (8,-4) = (30, -1)
    assert_eq!(
        evs[1],
        vec![
            (EventType::RELATIVE.0, RelativeAxisType::REL_X.0, 30),
            (EventType::RELATIVE.0, RelativeAxisType::REL_Y.0, -1),
        ]
    );
}

#[test]
fn udp_move_smoother_paces_bursts_losslessly_and_cancels_reversals() {
    let mut smoother = UdpMoveSmoother::default();
    let t0 = tokio::time::Instant::now();

    // 1. Small delta <= 4 emits 100% immediately on cold arrival
    smoother.push(3, -2);
    assert_eq!(smoother.take_step(t0), Some((3, -2)));
    assert!(!smoother.has_pending());

    // 2. Arrival < 6ms waits until next tick
    smoother.push(20, -10);
    assert_eq!(smoother.take_step(t0 + std::time::Duration::from_millis(2)), None);
    assert!(smoother.next_deadline().is_some());

    // 3. Proportional drain across 6ms ticks with zero total drift
    let mut sum_x = 0;
    let mut sum_y = 0;
    let mut steps = Vec::new();
    let mut cur = t0 + UDP_PACER_INTERVAL;
    while smoother.has_pending() {
        if let Some((sx, sy)) = smoother.take_step(cur) {
            sum_x += sx;
            sum_y += sy;
            steps.push((sx, sy));
        }
        cur += UDP_PACER_INTERVAL;
    }
    assert!(steps.len() >= 2, "expected multi-tick smoothing, got {steps:?}");
    assert_eq!((sum_x, sum_y), (20, -10));

    // 4. Rapid reversal cancels stale backlog cleanly
    smoother.push(20, 0);
    assert_eq!(smoother.take_step(cur), Some((16, 0))); // 4 remaining
    smoother.push(-14, 0); // net backlog = -10
    assert!(smoother.take_step(cur + std::time::Duration::from_millis(1)).is_none());
    assert_eq!(smoother.take_step(cur + UDP_PACER_INTERVAL), Some((-8, 0)));
    assert_eq!(
        smoother.take_step(cur + UDP_PACER_INTERVAL * 2),
        Some((-2, 0))
    );
    assert!(!smoother.has_pending());
}

#[tokio::test]
async fn run_udp_mouse_server_end_to_end_probe_move_fec_and_wheel() {
    let registry = UdpSessionRegistry::new(53318, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("127.0.0.1", 3).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());

    let srv_sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let srv_addr = srv_sock.local_addr().unwrap();
    let srv_handle = tokio::spawn(run_udp_mouse_server(
        srv_sock,
        Arc::clone(&registry),
        Arc::clone(&input) as Arc<dyn InputController>,
        None,
    ));

    let client_sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    client_sock.connect(srv_addr).await.unwrap();

    // 1. Probe -> PROBE_ACK
    let probe = seal_udp_packet(
        &client_key,
        PKT_PROBE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        1,
        &0xCAFEBABEu32.to_be_bytes(),
    )
    .unwrap();
    client_sock.send(&probe).await.unwrap();
    let mut ack_buf = [0u8; 128];
    let ack_len = tokio::time::timeout(
        std::time::Duration::from_secs(2),
        client_sock.recv(&mut ack_buf),
    )
    .await
    .unwrap()
    .unwrap();
    assert_eq!(ack_buf[3], PKT_PROBE_ACK);
    let ack_seq = u64::from_be_bytes(ack_buf[12..20].try_into().unwrap());
    let mut ack_ct = ack_buf[HEADER_LEN..ack_len].to_vec();
    let ack_pt = client_key
        .open_in_place(
            make_nonce(DIR_SERVER_TO_CLIENT, ack_seq),
            Aad::from(&ack_buf[..HEADER_LEN]),
            &mut ack_ct,
        )
        .unwrap();
    assert_eq!(ack_pt, &0xCAFEBABEu32.to_be_bytes());

    let encode_frame = |dx: i16, dy: i16, wheel: i16, flags: u16| -> [u8; 8] {
        let mut b = [0u8; 8];
        b[0..2].copy_from_slice(&dx.to_be_bytes());
        b[2..4].copy_from_slice(&dy.to_be_bytes());
        b[4..6].copy_from_slice(&wheel.to_be_bytes());
        b[6..8].copy_from_slice(&flags.to_be_bytes());
        b
    };

    // 2. Normal single move frame emits immediately without pacer splitting
    let pkt2 = seal_udp_packet(
        &client_key,
        PKT_MOUSE_MOVE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        2,
        &encode_frame(14, -9, 0, 0),
    )
    .unwrap();
    client_sock.send(&pkt2).await.unwrap();

    // 3. Drop seq=3, send seq=4 carrying FEC prev1 (seq=3) + hi-res wheel
    let mut pt4 = Vec::with_capacity(16);
    pt4.extend_from_slice(&encode_frame(6, 2, 120, FLAG_FEC_PREV1 | FLAG_HI_RES_WHEEL));
    pt4.extend_from_slice(&encode_frame(4, 3, 0, 0));
    let pkt4 = seal_udp_packet(
        &client_key,
        PKT_MOUSE_MOVE,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        4,
        &pt4,
    )
    .unwrap();
    client_sock.send(&pkt4).await.unwrap();

    // 4. Replay pkt2 -> must be ignored
    client_sock.send(&pkt2).await.unwrap();

    // Wait for async server to emit events (with smoother drain completing if burst)
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(1);
    loop {
        let total_dx: i32 = input
            .uinput_events
            .lock()
            .unwrap()
            .iter()
            .flatten()
            .filter(|(t, c, _)| *t == EventType::RELATIVE.0 && *c == RelativeAxisType::REL_X.0)
            .map(|(_, _, v)| *v)
            .sum();
        let has_wheel = input.uinput_events.lock().unwrap().iter().flatten().any(|(t, c, v)| {
            *t == EventType::RELATIVE.0 && *c == RelativeAxisType::REL_WHEEL.0 && *v == 1
        });
        if total_dx == 24 && has_wheel {
            break;
        }
        assert!(
            tokio::time::Instant::now() < deadline,
            "timed out waiting for UDP events: {:?}",
            *input.uinput_events.lock().unwrap()
        );
        tokio::time::sleep(std::time::Duration::from_millis(5)).await;
    }

    let all_events = input.uinput_events.lock().unwrap().clone();
    // First emission is unsplit immediate move (14, -9)
    assert_eq!(
        all_events[0],
        vec![
            (EventType::RELATIVE.0, RelativeAxisType::REL_X.0, 14),
            (EventType::RELATIVE.0, RelativeAxisType::REL_Y.0, -9),
        ]
    );
    let total_dy: i32 = all_events
        .iter()
        .flatten()
        .filter(|(t, c, _)| *t == EventType::RELATIVE.0 && *c == RelativeAxisType::REL_Y.0)
        .map(|(_, _, v)| *v)
        .sum();
    assert_eq!(total_dy, -4); // -9 + 3 + 2

    srv_handle.abort();
}

#[test]
fn udp_hwheel_hi_res_and_legacy_detents_emit_rel_hwheel() {
    let registry = UdpSessionRegistry::new(53318, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("192.168.1.50", 2).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());
    let peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)), 44447);

    let make_pkt = |seq: u64, wheel: i16, flags: u16| {
        let mut p = Vec::with_capacity(8);
        p.extend_from_slice(&0i16.to_be_bytes());
        p.extend_from_slice(&0i16.to_be_bytes());
        p.extend_from_slice(&wheel.to_be_bytes());
        p.extend_from_slice(&flags.to_be_bytes());
        seal_udp_packet(
            &client_key,
            PKT_MOUSE_MOVE,
            creds.session_id,
            DIR_CLIENT_TO_SERVER,
            seq,
            &p,
        )
        .unwrap()
    };

    // 1. Hi-res hwheel 80 + 60 -> 140 => emits REL_HWHEEL_HI_RES + REL_HWHEEL=1
    assert!(handle_udp_packet(
        &make_pkt(1, 80, FLAG_HI_RES_WHEEL | FLAG_HWHEEL),
        peer,
        &registry,
        &*input
    )
    .is_none());
    assert!(handle_udp_packet(
        &make_pkt(2, 60, FLAG_HI_RES_WHEEL | FLAG_HWHEEL),
        peer,
        &registry,
        &*input
    )
    .is_none());
    // 2. Legacy horizontal detent -1 -> REL_HWHEEL=-1 + REL_HWHEEL_HI_RES=-120
    assert!(handle_udp_packet(&make_pkt(3, -1, FLAG_HWHEEL), peer, &registry, &*input).is_none());

    let evs = input.uinput_events.lock().unwrap();
    assert_eq!(evs.len(), 3);
    assert_eq!(
        evs[0],
        vec![(EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL_HI_RES.0, 80)]
    );
    assert_eq!(
        evs[1],
        vec![
            (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL_HI_RES.0, 60),
            (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL.0, 1),
        ]
    );
    assert_eq!(
        evs[2],
        vec![
            (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL.0, -1),
            (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL_HI_RES.0, -120),
        ]
    );
}

#[tokio::test]
async fn wait_for_applied_seq_flushes_smoother_waits_for_delayed_pkt_and_bounds_lost_pkt() {
    let registry = UdpSessionRegistry::new(53318, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("127.0.0.1", 3).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());

    let srv_sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let srv_addr = srv_sock.local_addr().unwrap();
    let srv_handle = tokio::spawn(run_udp_mouse_server(
        srv_sock,
        Arc::clone(&registry),
        Arc::clone(&input) as Arc<dyn InputController>,
        None,
    ));

    let client_sock = UdpSocket::bind("127.0.0.1:0").await.unwrap();
    client_sock.connect(srv_addr).await.unwrap();

    let make_move_pkt = |seq: u64, dx: i16, dy: i16| {
        let mut p = Vec::with_capacity(8);
        p.extend_from_slice(&dx.to_be_bytes());
        p.extend_from_slice(&dy.to_be_bytes());
        p.extend_from_slice(&0i16.to_be_bytes());
        p.extend_from_slice(&0u16.to_be_bytes());
        seal_udp_packet(
            &client_key,
            PKT_MOUSE_MOVE,
            creds.session_id,
            DIR_CLIENT_TO_SERVER,
            seq,
            &p,
        )
        .unwrap()
    };

    // 1. Burst packet (dx=80 > 40) engages smoother; wait_for_applied_seq(1) flushes immediately
    client_sock.send(&make_move_pkt(1, 80, 0)).await.unwrap();
    registry
        .wait_for_applied_seq(creds.session_id, 1, std::time::Duration::from_millis(200))
        .await;
    let total_dx_after_1: i32 = input
        .uinput_events
        .lock()
        .unwrap()
        .iter()
        .flatten()
        .filter(|(t, c, _)| *t == EventType::RELATIVE.0 && *c == RelativeAxisType::REL_X.0)
        .map(|(_, _, v)| *v)
        .sum();
    assert_eq!(total_dx_after_1, 80);

    // 2. Delayed seq=2 arrives 8ms later -> barrier waits cleanly and sees full delta before returning
    let sock_delayed = client_sock;
    let pkt2 = make_move_pkt(2, 15, -4);
    tokio::spawn(async move {
        tokio::time::sleep(std::time::Duration::from_millis(8)).await;
        let _ = sock_delayed.send(&pkt2).await;
    });
    registry
        .wait_for_applied_seq(creds.session_id, 2, std::time::Duration::from_millis(200))
        .await;
    let total_dx_after_2: i32 = input
        .uinput_events
        .lock()
        .unwrap()
        .iter()
        .flatten()
        .filter(|(t, c, _)| *t == EventType::RELATIVE.0 && *c == RelativeAxisType::REL_X.0)
        .map(|(_, _, v)| *v)
        .sum();
    assert_eq!(total_dx_after_2, 95);

    // 3. Permanently lost seq=99 returns cleanly at max_wait bound
    let t_start = tokio::time::Instant::now();
    registry
        .wait_for_applied_seq(creds.session_id, 99, std::time::Duration::from_millis(20))
        .await;
    assert!(t_start.elapsed() >= std::time::Duration::from_millis(18));

    srv_handle.abort();
}

#[test]
fn timed_wheel_acc_resets_stale_remainder_after_idle_gap() {
    let mut acc = TimedWheelAcc::default();
    let t0 = std::time::Instant::now();
    assert_eq!(acc.add_and_take_detents(90, t0), 0);
    // Within 250ms: +40 accumulates cleanly with +90 -> +130 -> 1 detent (rem +10)
    assert_eq!(
        acc.add_and_take_detents(40, t0 + std::time::Duration::from_millis(100)),
        1
    );
    // Suppose another +90 remains before user stops swiping
    assert_eq!(
        acc.add_and_take_detents(80, t0 + std::time::Duration::from_millis(120)),
        0
    );
    // After > 250ms idle pause, reverse -120 must NOT be eaten by stale +90
    let t_later = t0 + std::time::Duration::from_millis(450);
    assert_eq!(acc.add_and_take_detents(-120, t_later), -1);
}

#[test]
fn udp_touchpad_snapshot_roundtrip_and_strict_monotonic_order() {
    let registry = UdpSessionRegistry::new(53318, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("192.168.1.50", 42).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());
    let peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)), 44449);

    let seal_touch = |seq: u64, contacts: &[(u16, u16, u16)]| -> Vec<u8> {
        let mut pt = Vec::with_capacity(1 + contacts.len() * 6);
        pt.push(contacts.len() as u8);
        for &(id, x, y) in contacts {
            pt.extend_from_slice(&id.to_be_bytes());
            pt.extend_from_slice(&x.to_be_bytes());
            pt.extend_from_slice(&y.to_be_bytes());
        }
        seal_udp_packet(
            &client_key,
            PKT_TOUCHPAD,
            creds.session_id,
            DIR_CLIENT_TO_SERVER,
            seq,
            &pt,
        )
        .unwrap()
    };

    let pkt_old = seal_touch(4, &[(1, 3000, 3000)]);
    let pkt_new = seal_touch(5, &[(1, 3200, 3100), (2, 4200, 4100)]);
    let pkt_liftoff = seal_touch(6, &[]);

    // Apply seq=5 first, then delayed seq=4 -> seq=4 must be dropped
    assert!(handle_udp_packet(&pkt_new, peer, &registry, &*input).is_none());
    assert!(handle_udp_packet(&pkt_old, peer, &registry, &*input).is_none());
    assert!(handle_udp_packet(&pkt_liftoff, peer, &registry, &*input).is_none());

    let frames = input.touchpad_frames.lock().unwrap();
    assert_eq!(frames.len(), 2);
    assert_eq!(frames[0].0, 42);
    assert_eq!(
        frames[0].1,
        vec![
            TouchContact {
                pointer_id: 1,
                x: 3200,
                y: 3100
            },
            TouchContact {
                pointer_id: 2,
                x: 4200,
                y: 4100
            }
        ]
    );
    assert_eq!(frames[1], (42, Vec::new()));
}

#[test]
fn udp_touchpad_decodes_optional_trailing_timestamp() {
    let registry = UdpSessionRegistry::new(53318, true);
    let creds = registry.create_session("192.168.1.50", 99).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());
    let peer = SocketAddr::new(IpAddr::V4(Ipv4Addr::new(192, 168, 1, 50)), 44450);

    let mut pt_ts = Vec::with_capacity(1 + 6 + 4);
    pt_ts.push(1u8);
    pt_ts.extend_from_slice(&0u16.to_be_bytes());
    pt_ts.extend_from_slice(&5000u16.to_be_bytes());
    pt_ts.extend_from_slice(&6000u16.to_be_bytes());
    pt_ts.extend_from_slice(&0x1234_5678u32.to_be_bytes());

    let pkt_ts = seal_udp_packet(
        &client_key,
        PKT_TOUCHPAD,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        1,
        &pt_ts,
    )
    .unwrap();

    match decode_udp_packet_action(&pkt_ts, peer, &registry) {
        Some(UdpPacketAction::TouchpadFrame {
            contacts,
            client_ts_us,
            ..
        }) => {
            assert_eq!(
                contacts,
                vec![TouchContact {
                    pointer_id: 0,
                    x: 5000,
                    y: 6000
                }]
            );
            assert_eq!(client_ts_us, Some(0x1234_5678));
        }
        _ => panic!("expected decoded TouchpadFrame with timestamp"),
    }

    // Legacy payload without trailing 4-byte timestamp decodes with None
    let pkt_legacy = seal_udp_packet(
        &client_key,
        PKT_TOUCHPAD,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        2,
        &pt_ts[..7],
    )
    .unwrap();
    match decode_udp_packet_action(&pkt_legacy, peer, &registry) {
        Some(UdpPacketAction::TouchpadFrame { client_ts_us, .. }) => {
            assert_eq!(client_ts_us, None);
        }
        _ => panic!("expected decoded legacy TouchpadFrame"),
    }
}

#[tokio::test]
async fn run_udp_mouse_server_emits_touch_ack_during_active_touch_and_stops_on_liftoff() {
    let srv_sock = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let srv_addr = srv_sock.local_addr().unwrap();
    let cli_sock = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    cli_sock.connect(srv_addr).await.unwrap();
    let cli_port = cli_sock.local_addr().unwrap().port();

    let registry = UdpSessionRegistry::new(cli_port, true);
    let input = Arc::new(MockInputController {
        ready: AtomicBool::new(true),
        ..Default::default()
    });
    let creds = registry.create_session("127.0.0.1", 7).unwrap();
    let key_bytes = decode_base64_for_test(&creds.key_b64);
    let client_key = LessSafeKey::new(UnboundKey::new(&AES_256_GCM, &key_bytes).unwrap());

    let srv_handle = tokio::spawn(run_udp_mouse_server(
        srv_sock,
        Arc::clone(&registry),
        input,
        None,
    ));

    let mut pt = Vec::with_capacity(11);
    pt.push(1u8);
    pt.extend_from_slice(&0u16.to_be_bytes());
    pt.extend_from_slice(&4000u16.to_be_bytes());
    pt.extend_from_slice(&4000u16.to_be_bytes());
    pt.extend_from_slice(&10_000u32.to_be_bytes());

    let active_pkt = seal_udp_packet(
        &client_key,
        PKT_TOUCHPAD,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        1,
        &pt,
    )
    .unwrap();
    cli_sock.send(&active_pkt).await.unwrap();

    let mut recv_buf = [0u8; 128];
    let mut ack_count = 0usize;
    let deadline = tokio::time::Instant::now() + std::time::Duration::from_millis(90);
    while tokio::time::Instant::now() < deadline && ack_count < 2 {
        let rem = deadline.saturating_duration_since(tokio::time::Instant::now());
        if let Ok(Ok(len)) = tokio::time::timeout(rem, cli_sock.recv(&mut recv_buf)).await {
            assert!(len >= HEADER_LEN + GCM_TAG_LEN);
            assert_eq!(recv_buf[3], PKT_TOUCH_ACK);
            let ack_seq = u64::from_be_bytes(recv_buf[12..20].try_into().unwrap());
            let mut ct = recv_buf[HEADER_LEN..len].to_vec();
            let opened = client_key
                .open_in_place(
                    make_nonce(DIR_SERVER_TO_CLIENT, ack_seq),
                    Aad::from(&recv_buf[..HEADER_LEN]),
                    &mut ct,
                )
                .unwrap();
            assert!(opened.is_empty());
            ack_count += 1;
        }
    }
    assert!(
        ack_count >= 2,
        "expected immediate + periodic PKT_TOUCH_ACK during active touch, got {ack_count}"
    );

    let mut liftoff_pt = Vec::with_capacity(5);
    liftoff_pt.push(0u8);
    liftoff_pt.extend_from_slice(&20_000u32.to_be_bytes());
    let liftoff_pkt = seal_udp_packet(
        &client_key,
        PKT_TOUCHPAD,
        creds.session_id,
        DIR_CLIENT_TO_SERVER,
        2,
        &liftoff_pt,
    )
    .unwrap();
    cli_sock.send(&liftoff_pkt).await.unwrap();

    // Drain any packet already in flight before verifying silence after liftoff
    while let Ok(Ok(_)) =
        tokio::time::timeout(std::time::Duration::from_millis(15), cli_sock.recv(&mut recv_buf)).await
    {}
    let silent =
        tokio::time::timeout(std::time::Duration::from_millis(60), cli_sock.recv(&mut recv_buf))
            .await;
    assert!(silent.is_err(), "expected no PKT_TOUCH_ACK after liftoff");

    srv_handle.abort();
}

