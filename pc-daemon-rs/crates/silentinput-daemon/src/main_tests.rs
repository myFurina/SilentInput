use std::net::SocketAddr;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

use evdev::{EventType, Key};
use futures_util::{SinkExt, StreamExt};
use serde_json::{json, Value};
use silentinput_core::config::SilentInputConfig;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio_tungstenite::connect_async;
use tokio_tungstenite::tungstenite::client::IntoClientRequest;
use tokio_tungstenite::tungstenite::Message;

use crate::auth_limiter::{
    AuthRateLimiter, AUTH_FAILURE_MAX_ENTRIES, AUTH_FAILURE_TTL_SECS, AUTH_LOCKOUT_SECS,
    AUTH_MAX_FAILURES,
};
use crate::input::{
    decode_utf8_prefix_safe, ClipboardBackup, InputController, MouseHoldGuard, TouchContact,
    MAX_PULL_CLIPBOARD_BYTES,
};
use crate::protocol::{
    message_needs_config_refresh, process_message, safe_round_int, PasteCoordinator,
    SessionContext,
};
use crate::test_support::MockInputController as MockInput;
use crate::udp_mouse::UdpSessionRegistry;
use crate::ws_server::{handle_tcp_client, WsServerDeps};

#[test]
fn auth_limiter_ttl_and_capacity_eviction() {
    let limiter = AuthRateLimiter::new();
    let t0 = Instant::now();

    for i in 0..50 {
        assert!(!limiter.record_failure_at(&format!("10.0.0.{i}"), t0));
    }
    assert_eq!(limiter.len(), 50);

    // After TTL expires, stale entries are pruned automatically
    let after_ttl = t0 + Duration::from_secs(AUTH_FAILURE_TTL_SECS + 5);
    assert!(!limiter.is_locked_at("10.0.0.0", after_ttl));
    assert_eq!(limiter.len(), 0);

    // Exceeding MAX_ENTRIES evicts oldest
    for i in 0..(AUTH_FAILURE_MAX_ENTRIES + 25) {
        limiter.record_failure_at(&format!("172.16.{}.{}", i / 256, i % 256), after_ttl);
    }
    assert!(limiter.len() <= AUTH_FAILURE_MAX_ENTRIES);

    // 5 failures trigger lockout
    let mut locked = false;
    for attempt in 1..=AUTH_MAX_FAILURES {
        locked = limiter.record_failure_at("192.168.1.99", after_ttl);
        assert_eq!(locked, attempt == AUTH_MAX_FAILURES);
    }
    assert!(locked);
    assert!(limiter.is_locked_at("192.168.1.99", after_ttl));
    assert!(!limiter.is_locked_at(
        "192.168.1.99",
        after_ttl + Duration::from_secs(AUTH_LOCKOUT_SECS + 1)
    ));
}

#[tokio::test]
async fn protocol_auth_status_rate_limit_and_clipboard_failure() {
    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let limiter = AuthRateLimiter::new();
    let valid_token = silentinput_core::config::generate_pairing_token();
    let cfg = SilentInputConfig {
        auth_token: valid_token.clone(),
        access_control_mode: "whitelist".to_string(),
        ..SilentInputConfig::default()
    };

    // get_status reports unicode_direct_typing dynamically
    input.graphical.store(false, Ordering::Release);
    let out_status = process_message(
        r#"{"type":"get_status"}"#,
        SessionContext {
            authenticated: false,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 1,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    let status_json: Value = serde_json::from_str(out_status.reply.as_deref().unwrap()).unwrap();
    assert_eq!(status_json["type"], "status");
    assert_eq!(status_json["unicode_direct_typing"], false);

    // Unauthenticated key command rejected with auth_required
    let out_unauth = process_message(
        r#"{"type":"key","key":"a"}"#,
        SessionContext {
            authenticated: false,
            config: &cfg,
            peer_ip: "192.168.1.50",
            conn_id: 1,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert!(!out_unauth.authenticated);
    let unauth_json: Value = serde_json::from_str(out_unauth.reply.as_deref().unwrap()).unwrap();
    assert_eq!(unauth_json["type"], "auth_required");

    // 5 failed auth attempts -> lockout with "Too many" message expected by Android NetworkClient
    for idx in 0..5 {
        let res = process_message(
            r#"{"type":"auth","token":"wrong"}"#,
            SessionContext {
                authenticated: false,
                config: &cfg,
                peer_ip: "192.168.1.88",
                conn_id: 2,
                auth_limiter: &limiter,
                input: Arc::clone(&input) as Arc<dyn InputController>,
                paste_coordinator: Arc::clone(&paste_coord),
                udp_registry: None,
                udp_session_id: None,
                touchpad_pacer: None,
            },
        )
        .await;
        assert!(!res.authenticated);
        assert_eq!(res.should_close, idx == 4);
        if idx == 4 {
            let fifth_json: Value =
                serde_json::from_str(res.reply.as_deref().unwrap()).unwrap();
            assert!(fifth_json["message"].as_str().unwrap().contains("Too many"));
        }
    }
    let locked_msg = format!(r#"{{"type":"auth","token":"{valid_token}"}}"#);
    let locked_res = process_message(
        &locked_msg,
        SessionContext {
            authenticated: false,
            config: &cfg,
            peer_ip: "192.168.1.88",
            conn_id: 3,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert!(!locked_res.authenticated);
    assert!(locked_res.should_close);
    let locked_json: Value = serde_json::from_str(locked_res.reply.as_deref().unwrap()).unwrap();
    assert!(locked_json["message"]
        .as_str()
        .unwrap()
        .contains("Too many"));

    // Clipboard failure skips paste shortcut
    input.clipboard_ok.store(false, Ordering::Release);
    process_message(
        r#"{"type":"paste","content":"hello","mode":"terminal","enter":true}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 4,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    tokio::time::sleep(Duration::from_millis(80)).await;
    assert!(input.combos.lock().unwrap().is_empty());

    // Saturated paste queue rejects excess queued background typing tasks safely and notifies client
    let saturated_coord = PasteCoordinator::with_capacity(0);
    let saturated_res = process_message(
        r#"{"type":"paste","content":"dropped","mode":"keys"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 5,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: saturated_coord,
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    let busy_json: Value = serde_json::from_str(saturated_res.reply.as_deref().unwrap()).unwrap();
    assert_eq!(busy_json["type"], "paste_result");
    assert_eq!(busy_json["status"], "busy");
    tokio::time::sleep(Duration::from_millis(30)).await;
    assert!(input.typed_texts.lock().unwrap().is_empty());
}

#[tokio::test]
async fn ws_server_rejects_origin_http_post_ignores_url_token_and_nonblocking_ping() {
    let input = MockInput::new();
    input.slow_type_ms.store(250, Ordering::Release);
    let paste_coord = PasteCoordinator::new();
    let auth_limiter = Arc::new(AuthRateLimiter::new());
    let next_conn_id = Arc::new(AtomicU64::new(1));

    let mut deps = WsServerDeps::new(
        auth_limiter,
        Arc::clone(&input) as Arc<dyn InputController>,
        paste_coord,
        next_conn_id,
    );
    deps.max_ws_connections = 4;

    let valid_token = silentinput_core::config::generate_pairing_token();
    let cfg = SilentInputConfig {
        allow_usb_unauthenticated: false,
        auth_token: valid_token.clone(),
        access_control_mode: "all".to_string(),
        ..SilentInputConfig::default()
    };

    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr: SocketAddr = listener.local_addr().unwrap();

    let srv_deps = deps.clone();
    let srv_cfg = cfg.clone();
    let server_task = tokio::spawn(async move {
        loop {
            let (sock, peer) = listener.accept().await.unwrap();
            let d = srv_deps.clone();
            let c = srv_cfg.clone();
            tokio::spawn(async move {
                handle_tcp_client(sock, peer, None, d, Some(c)).await;
            });
        }
    });

    // 1. Reject raw HTTP POST (closed immediately / 400 without upgrade)
    let mut raw_stream = TcpStream::connect(addr).await.unwrap();
    raw_stream
        .write_all(b"POST / HTTP/1.1\r\nHost: localhost\r\n\r\n")
        .await
        .unwrap();
    let mut buf = [0u8; 256];
    let n = raw_stream.read(&mut buf).await.unwrap();
    let resp_str = String::from_utf8_lossy(&buf[..n]);
    assert!(
        n == 0 || resp_str.contains("400") || resp_str.contains("405"),
        "Expected immediate close or HTTP 4xx rejection, got: {resp_str}"
    );

    // 2. Reject WebSocket handshake with Origin header (403)
    let mut origin_req = format!("ws://{addr}/").into_client_request().unwrap();
    origin_req
        .headers_mut()
        .insert("Origin", "https://evil.example".parse().unwrap());
    let err = connect_async(origin_req).await.unwrap_err();
    let err_text = err.to_string();
    assert!(err_text.contains("403"), "Expected 403 rejection, got: {err_text}");

    // 3. URL query token (?token=...) must NOT authenticate connection
    let (mut ws, _) = connect_async(format!("ws://{addr}/?token={valid_token}"))
        .await
        .unwrap();
    ws.send(Message::Text(r#"{"type":"key","key":"a"}"#.to_string()))
        .await
        .unwrap();
    let msg = ws.next().await.unwrap().unwrap().into_text().unwrap();
    let v: Value = serde_json::from_str(&msg).unwrap();
    assert_eq!(v["type"], "auth_required");

    // 4. Proper JSON auth succeeds
    ws.send(Message::Text(
        format!(r#"{{"type":"auth","token":"{valid_token}"}}"#),
    ))
    .await
    .unwrap();
    let auth_msg = ws.next().await.unwrap().unwrap().into_text().unwrap();
    let av: Value = serde_json::from_str(&auth_msg).unwrap();
    assert_eq!(av["type"], "auth_result");
    assert_eq!(av["status"], "ok");
    assert_eq!(av["unicode_direct_typing"], true);

    // 5. Long slow direct-typing task does NOT block concurrent ping/pong replies!
    ws.send(Message::Text(
        r#"{"type":"paste","content":"hello\r\nworld","mode":"keys"}"#.to_string(),
    ))
    .await
    .unwrap();
    let t_ping = Instant::now();
    ws.send(Message::Text(r#"{"type":"ping","t":4242}"#.to_string()))
        .await
        .unwrap();
    let pong_txt = ws.next().await.unwrap().unwrap().into_text().unwrap();
    let pong_elapsed = t_ping.elapsed();
    let pv: Value = serde_json::from_str(&pong_txt).unwrap();
    assert_eq!(pv["type"], "pong");
    assert_eq!(pv["t"], 4242);
    assert!(
        pong_elapsed < Duration::from_millis(120),
        "ping/pong blocked by typing: {pong_elapsed:?}"
    );

    // Wait for background type_text task to complete and confirm CRLF normalized to LF
    tokio::time::sleep(Duration::from_millis(320)).await;
    assert_eq!(
        input.typed_texts.lock().unwrap().as_slice(),
        &["hello\nworld".to_string()]
    );

    let _ = ws.close(None).await;
    server_task.abort();
}

#[tokio::test]
async fn mouse_nan_safe_and_guard_releases_held_buttons_on_drop() {
    assert_eq!(safe_round_int(Some(&json!(3.6))), 4);
    assert_eq!(safe_round_int(Some(&json!("NaN"))), 0);
    assert_eq!(safe_round_int(Some(&json!("Infinity"))), 0);
    assert_eq!(safe_round_int(Some(&json!(true))), 0);

    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let limiter = AuthRateLimiter::new();
    let cfg = SilentInputConfig::default();

    {
        let _guard = MouseHoldGuard::new(Arc::clone(&input) as Arc<dyn InputController>, 77);
        process_message(
            r#"{"type":"mouse","action":"down_left"}"#,
            SessionContext {
                authenticated: true,
                config: &cfg,
                peer_ip: "127.0.0.1",
                conn_id: 77,
                auth_limiter: &limiter,
                input: Arc::clone(&input) as Arc<dyn InputController>,
                paste_coordinator: paste_coord,
                udp_registry: None,
                udp_session_id: None,
                touchpad_pacer: None,
            },
        )
        .await;
        assert!(!input.held.lock().unwrap().is_empty());
    } // MouseHoldGuard dropped -> BTN_LEFT released!

    assert!(input.held.lock().unwrap().is_empty());
    let events = input.uinput_events.lock().unwrap();
    assert_eq!(events.len(), 2);
    assert_eq!(events[0], vec![(EventType::KEY.0, Key::BTN_LEFT.code(), 1)]);
    assert_eq!(events[1], vec![(EventType::KEY.0, Key::BTN_LEFT.code(), 0)]);
}

#[tokio::test]
async fn udp_credentials_issued_only_for_non_localhost_auth() {
    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let limiter = AuthRateLimiter::new();
    let registry = UdpSessionRegistry::new(53318, true);
    let valid_token = silentinput_core::config::generate_pairing_token();
    let cfg = SilentInputConfig {
        auth_token: valid_token.clone(),
        access_control_mode: "whitelist".to_string(),
        ..SilentInputConfig::default()
    };

    // Localhost (USB) does not receive UDP credentials
    let auth_msg = format!(r#"{{"type":"auth","token":"{valid_token}"}}"#);
    let usb_auth = process_message(
        &auth_msg,
        SessionContext {
            authenticated: false,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 1,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: Some(&registry),
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert!(usb_auth.authenticated);
    assert!(usb_auth.udp_session_id.is_none());
    let usb_json: Value = serde_json::from_str(usb_auth.reply.as_deref().unwrap()).unwrap();
    assert!(usb_json.get("udp_port").is_none());

    // Non-localhost LAN peer receives UDP port, session_id, and 32-byte key
    let lan_auth = process_message(
        &auth_msg,
        SessionContext {
            authenticated: false,
            config: &cfg,
            peer_ip: "192.168.1.55",
            conn_id: 2,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: Some(&registry),
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert!(lan_auth.authenticated);
    let sid = lan_auth.udp_session_id.unwrap();
    assert_eq!(registry.session_count(), 1);
    let lan_json: Value = serde_json::from_str(lan_auth.reply.as_deref().unwrap()).unwrap();
    assert_eq!(lan_json["udp_port"], 53318);
    assert_eq!(
        lan_json["udp_session_id"].as_str().unwrap(),
        format!("{sid:016x}")
    );
    assert_eq!(lan_json["udp_key"].as_str().unwrap().len(), 44);

    // Weak legacy tokens (<256-bit si_ format) are rejected even if stored in config
    let weak_cfg = SilentInputConfig {
        auth_token: "deadbeef".to_string(),
        access_control_mode: "whitelist".to_string(),
        ..SilentInputConfig::default()
    };
    let weak_auth = process_message(
        r#"{"type":"auth","token":"deadbeef"}"#,
        SessionContext {
            authenticated: false,
            config: &weak_cfg,
            peer_ip: "192.168.1.99",
            conn_id: 3,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: paste_coord,
            udp_registry: Some(&registry),
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert!(!weak_auth.authenticated);
    assert_eq!(registry.session_count(), 1);
}

#[tokio::test]
async fn protocol_hwheel_restore_clipboard_and_udp_click_barrier() {
    use evdev::RelativeAxisType;
    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let limiter = AuthRateLimiter::new();
    let registry = UdpSessionRegistry::new(53318, true);
    let valid_token = silentinput_core::config::generate_pairing_token();
    let cfg = SilentInputConfig {
        auth_token: valid_token.clone(),
        access_control_mode: "whitelist".to_string(),
        restore_clipboard: true,
        ..SilentInputConfig::default()
    };

    // 1. Horizontal hi-res & legacy wheel via JSON
    process_message(
        r#"{"type":"mouse","action":"scroll","hwheel_hi":120}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 10,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    process_message(
        r#"{"type":"mouse","action":"scroll","hwheel":-1}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 10,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    {
        let evs = input.uinput_events.lock().unwrap();
        assert_eq!(
            evs[0],
            vec![
                (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL_HI_RES.0, 120),
                (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL.0, 1),
            ]
        );
        assert_eq!(
            evs[1],
            vec![
                (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL.0, -1),
                (EventType::RELATIVE.0, RelativeAxisType::REL_HWHEEL_HI_RES.0, -120),
            ]
        );
    }

    // 2. Restore clipboard: enabled restores original content after paste
    *input.initial_clipboard.lock().unwrap() = Some("previous clip".to_string());
    process_message(
        r#"{"type":"paste","content":"new text","mode":"gui"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 10,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(
        input.copied_texts.lock().unwrap().as_slice(),
        &["new text".to_string(), "previous clip".to_string()]
    );

    // 3. When restore_clipboard=false, previous clipboard is not restored
    input.copied_texts.lock().unwrap().clear();
    let no_restore_cfg = SilentInputConfig {
        restore_clipboard: false,
        ..cfg.clone()
    };
    process_message(
        r#"{"type":"paste","content":"overwrite only","mode":"gui"}"#,
        SessionContext {
            authenticated: true,
            config: &no_restore_cfg,
            peer_ip: "127.0.0.1",
            conn_id: 10,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    tokio::time::sleep(Duration::from_millis(120)).await;
    assert_eq!(
        input.copied_texts.lock().unwrap().as_slice(),
        &["overwrite only".to_string()]
    );

    // 4. udp_seq barrier waits until UDP session advances applied_seq before emitting click_left
    let creds = registry.create_session("127.0.0.1", 11).unwrap();
    let key_bytes = silentinput_core::certs::format_short_fingerprint("00").len(); // keep imports minimal
    let _ = key_bytes;
    // Inject seq=5 asynchronously after 8ms via UDP server
    let srv_sock = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    let srv_addr = srv_sock.local_addr().unwrap();
    let srv_handle = tokio::spawn(crate::udp_mouse::run_udp_mouse_server(
        srv_sock,
        Arc::clone(&registry),
        Arc::clone(&input) as Arc<dyn InputController>,
        None,
    ));
    let cli_sock = tokio::net::UdpSocket::bind("127.0.0.1:0").await.unwrap();
    cli_sock.connect(srv_addr).await.unwrap();
    let key = ring::aead::LessSafeKey::new(
        ring::aead::UnboundKey::new(
            &ring::aead::AES_256_GCM,
            &silentinput_core::config::decode_base64_std(&creds.key_b64).unwrap(),
        )
        .unwrap(),
    );
    let mut frame = Vec::with_capacity(8);
    frame.extend_from_slice(&12i16.to_be_bytes());
    frame.extend_from_slice(&(-5i16).to_be_bytes());
    frame.extend_from_slice(&0i16.to_be_bytes());
    frame.extend_from_slice(&0u16.to_be_bytes());
    let pkt = crate::udp_mouse::seal_udp_packet(
        &key,
        crate::udp_mouse::PKT_MOUSE_MOVE,
        creds.session_id,
        crate::udp_mouse::DIR_CLIENT_TO_SERVER,
        5,
        &frame,
    )
    .unwrap();
    input.uinput_events.lock().unwrap().clear();
    tokio::spawn(async move {
        tokio::time::sleep(Duration::from_millis(8)).await;
        let _ = cli_sock.send(&pkt).await;
    });
    process_message(
        r#"{"type":"mouse","action":"click_left","udp_seq":5}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "192.168.1.77",
            conn_id: 11,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: paste_coord,
            udp_registry: Some(&registry),
            udp_session_id: Some(creds.session_id),
            touchpad_pacer: None,
        },
    )
    .await;
    let ordered_evs = input.uinput_events.lock().unwrap().clone();
    // Relative move from UDP seq=5 must be emitted BEFORE BTN_LEFT down!
    assert!(ordered_evs.len() >= 3);
    assert_eq!(ordered_evs[0][0].0, EventType::RELATIVE.0);
    assert_eq!(ordered_evs[1], vec![(EventType::KEY.0, Key::BTN_LEFT.code(), 1)]);
    srv_handle.abort();
}

#[tokio::test]
async fn status_and_json_touchpad_dispatch_report_native_touchpad() {
    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let limiter = AuthRateLimiter::new();
    let cfg = SilentInputConfig::default();

    let status_out = process_message(
        r#"{"type":"get_status"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 21,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    let status_json: Value =
        serde_json::from_str(status_out.reply.as_deref().unwrap()).unwrap();
    assert_eq!(status_json["native_touchpad"], true);
    assert_eq!(status_json["touchpad_max"], 16000);

    {
        let _guard = MouseHoldGuard::new(Arc::clone(&input) as Arc<dyn InputController>, 21);
        process_message(
            r#"{"type":"touchpad","c":[[0,4000,4100],[1,4400,4200]]}"#,
            SessionContext {
                authenticated: true,
                config: &cfg,
                peer_ip: "127.0.0.1",
                conn_id: 21,
                auth_limiter: &limiter,
                input: Arc::clone(&input) as Arc<dyn InputController>,
                paste_coordinator: paste_coord,
                udp_registry: None,
                udp_session_id: None,
                touchpad_pacer: None,
            },
        )
        .await;
    }

    let frames = input.touchpad_frames.lock().unwrap();
    assert_eq!(frames.len(), 1);
    assert_eq!(frames[0].0, 21);
    assert_eq!(
        frames[0].1,
        vec![
            TouchContact {
                pointer_id: 0,
                x: 4000,
                y: 4100
            },
            TouchContact {
                pointer_id: 1,
                x: 4400,
                y: 4200
            },
        ]
    );
    assert_eq!(*input.touchpad_releases.lock().unwrap(), vec![21]);
}

#[test]
fn decode_utf8_prefix_safe_handles_exact_and_multibyte_boundaries() {
    assert_eq!(decode_utf8_prefix_safe(b"", 16), None);
    assert_eq!(
        decode_utf8_prefix_safe("你好世界".as_bytes(), 12),
        Some(("你好世界".to_string(), false))
    );
    // "你"(3B) + "好"(3B) + "世"(3B) + "界"(3B) = 12B; cutting at 8B splits "世" -> trims to 6B ("你好")
    assert_eq!(
        decode_utf8_prefix_safe("你好世界".as_bytes(), 8),
        Some(("你好".to_string(), true))
    );
    // Invalid mid-stream UTF-8 rejected
    assert_eq!(decode_utf8_prefix_safe(&[0xFF, 0xFE, 0xFD], 10), None);
}

#[tokio::test]
async fn get_clipboard_handles_auth_disabled_empty_unavailable_ok_and_truncated() {
    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let limiter = AuthRateLimiter::new();
    let mut cfg = SilentInputConfig::default();

    // Unauthenticated is blocked
    let unauth = process_message(
        r#"{"type":"get_clipboard"}"#,
        SessionContext {
            authenticated: false,
            config: &cfg,
            peer_ip: "192.168.1.9",
            conn_id: 31,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    let unauth_json: Value = serde_json::from_str(unauth.reply.as_deref().unwrap()).unwrap();
    assert_eq!(unauth_json["type"], "auth_required");

    // Disabled by config
    cfg.allow_clipboard_read = false;
    *input.initial_clipboard.lock().unwrap() = Some("secret".to_string());
    let disabled = process_message(
        r#"{"type":"get_clipboard"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 31,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    let disabled_json: Value =
        serde_json::from_str(disabled.reply.as_deref().unwrap()).unwrap();
    assert_eq!(disabled_json["type"], "clipboard_content");
    assert_eq!(disabled_json["status"], "disabled");

    // Empty
    cfg.allow_clipboard_read = true;
    *input.initial_clipboard.lock().unwrap() = None;
    let empty = process_message(
        r#"{"type":"get_clipboard"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 31,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert_eq!(
        serde_json::from_str::<Value>(empty.reply.as_deref().unwrap()).unwrap()["status"],
        "empty"
    );

    // Normal OK
    *input.initial_clipboard.lock().unwrap() = Some("cargo build --release\n第2行".to_string());
    let ok = process_message(
        r#"{"type":"get_clipboard"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 31,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    let ok_json: Value = serde_json::from_str(ok.reply.as_deref().unwrap()).unwrap();
    assert_eq!(ok_json["status"], "ok");
    assert_eq!(ok_json["truncated"], false);
    assert_eq!(ok_json["content"], "cargo build --release\n第2行");

    // Truncated > 256 KiB
    let big = "你".repeat(90_000); // 270_000 bytes > 256 KiB
    *input.initial_clipboard.lock().unwrap() = Some(big);
    let trunc = process_message(
        r#"{"type":"get_clipboard"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 31,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    let trunc_json: Value = serde_json::from_str(trunc.reply.as_deref().unwrap()).unwrap();
    assert_eq!(trunc_json["status"], "ok");
    assert_eq!(trunc_json["truncated"], true);
    let text = trunc_json["content"].as_str().unwrap();
    assert!(text.len() <= MAX_PULL_CLIPBOARD_BYTES);

    // Unavailable
    let unavail_input = Arc::new(MockInput {
        clipboard_tool_available: Some(false),
        graphical: AtomicBool::new(false),
        clipboard_ok: AtomicBool::new(true),
        ..Default::default()
    });
    let unavail = process_message(
        r#"{"type":"get_clipboard"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 31,
            auth_limiter: &limiter,
            input: unavail_input as Arc<dyn InputController>,
            paste_coordinator: paste_coord,
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert_eq!(
        serde_json::from_str::<Value>(unavail.reply.as_deref().unwrap()).unwrap()["status"],
        "unavailable"
    );
}

#[tokio::test]
async fn control_server_lists_and_kicks_active_ws_and_bt_connections() {
    use tokio::io::AsyncBufReadExt;

    use crate::bluetooth::{handle_bt_stream, BtServerDeps};
    use crate::control_server::{
        format_bluetooth_peer, handle_control_connection, ConnectionRegistry,
    };

    assert_eq!(
        format_bluetooth_peer("Bluetooth(/org/bluez/hci0/dev_AA_BB_CC_DD_EE_FF)"),
        "AA:BB:CC:DD:EE:FF"
    );

    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let registry = ConnectionRegistry::new();
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let port = listener.local_addr().unwrap().port();

    let cfg = SilentInputConfig {
        access_control_mode: "all".to_string(),
        allow_usb_unauthenticated: true,
        ..SilentInputConfig::default()
    };

    let next_conn_id = Arc::new(AtomicU64::new(1));
    let mut ws_deps = WsServerDeps::new(
        Arc::new(AuthRateLimiter::new()),
        Arc::clone(&input) as Arc<dyn InputController>,
        Arc::clone(&paste_coord),
        Arc::clone(&next_conn_id),
    );
    ws_deps.conn_registry = Arc::clone(&registry);

    let srv_cfg = cfg.clone();
    let ws_accept = tokio::spawn(async move {
        let (stream, peer) = listener.accept().await.unwrap();
        handle_tcp_client(stream, peer, None, ws_deps, Some(srv_cfg)).await;
    });

    let (mut ws_client, _) = connect_async(format!("ws://127.0.0.1:{port}"))
        .await
        .unwrap();

    let (bt_client, bt_server) = tokio::io::duplex(4096);
    let mut bt_deps = BtServerDeps::new(
        Arc::new(AuthRateLimiter::new()),
        Arc::clone(&input) as Arc<dyn InputController>,
        paste_coord,
        next_conn_id,
    );
    bt_deps.conn_registry = Arc::clone(&registry);
    let bt_task = tokio::spawn(handle_bt_stream(
        bt_server,
        "Bluetooth(/org/bluez/hci0/dev_11_22_33_44_55_66)".to_string(),
        bt_deps,
        Some(cfg),
    ));

    // Wait briefly for both sessions to register
    for _ in 0..40 {
        if registry.list().len() == 2 {
            break;
        }
        tokio::time::sleep(Duration::from_millis(10)).await;
    }
    let listed = registry.list();
    assert_eq!(listed.len(), 2);
    assert!(listed.iter().any(|c| c.transport == "usb" && c.peer == "127.0.0.1"));
    assert!(listed
        .iter()
        .any(|c| c.transport == "bluetooth" && c.peer == "11:22:33:44:55:66"));

    // Exercise control_server UnixStream handling to kick the USB/WS client
    let usb_id = listed.iter().find(|c| c.transport == "usb").unwrap().id;
    let (ctrl_client, ctrl_server) = tokio::net::UnixStream::pair().unwrap();
    let reg_ctrl = Arc::clone(&registry);
    let ctrl_srv = tokio::spawn(async move {
        handle_control_connection(ctrl_server, reg_ctrl).await;
    });
    let (mut cr, mut cw) = ctrl_client.into_split();
    cw.write_all(format!("{{\"op\":\"disconnect\",\"id\":{usb_id}}}\n").as_bytes())
        .await
        .unwrap();
    let mut resp_buf = String::new();
    tokio::io::BufReader::new(&mut cr)
        .read_line(&mut resp_buf)
        .await
        .unwrap();
    let resp_json: Value = serde_json::from_str(resp_buf.trim()).unwrap();
    assert_eq!(resp_json["ok"], true);
    assert_eq!(resp_json["disconnected"], 1);
    ctrl_srv.await.unwrap();

    // WS client should receive the explicit "kicked" notice before closing
    let first_ws_msg = tokio::time::timeout(Duration::from_secs(2), ws_client.next())
        .await
        .unwrap()
        .unwrap()
        .unwrap();
    let kicked_json: Value = serde_json::from_str(first_ws_msg.to_text().unwrap()).unwrap();
    assert_eq!(kicked_json["type"], "kicked");
    assert_eq!(kicked_json["reason"], "disconnected_by_host");
    ws_accept.await.unwrap();

    // Now disconnect Bluetooth client too
    assert_eq!(registry.disconnect_all(), 1);
    bt_task.await.unwrap();
    drop(bt_client);
    assert!(registry.list().is_empty());

    // Temporary IP block checks: localhost rejected; LAN IP blocked before ACL, unblocked cleanly
    assert!(registry.block_ip("127.0.0.1").is_err());
    assert_eq!(registry.block_ip("192.168.1.88"), Ok(0));
    assert!(registry.is_ip_blocked("192.168.1.88"));
    assert!(registry.is_ip_blocked("::ffff:192.168.1.88"));
    assert_eq!(registry.blocked_ips(), vec!["192.168.1.88"]);
    assert!(registry.unblock_ip("192.168.1.88"));
    assert!(!registry.is_ip_blocked("192.168.1.88"));
    assert!(registry.blocked_ips().is_empty());

    // Temporary Bluetooth block checks: invalid rejected; valid MAC disconnects active BT without touching LAN/USB
    assert!(registry.block_bt_device("not-a-mac").is_err());
    let (_lan_guard, _lan_rx) = registry.register(51, "lan_udp", "192.168.1.10", true);
    let (_bt_guard, bt_rx) = registry.register(52, "bluetooth", "AA:BB:CC:DD:EE:01", true);
    assert_eq!(registry.block_bt_device("aa-bb-cc-dd-ee-01"), Ok(1));
    assert!(*bt_rx.borrow());
    assert!(registry.is_bt_blocked("AA:BB:CC:DD:EE:01"));
    assert_eq!(registry.blocked_bt_devices(), vec!["AA:BB:CC:DD:EE:01"]);
    assert!(registry.unblock_bt_device("aa:bb:cc:dd:ee:01"));
    assert!(!registry.is_bt_blocked("AA:BB:CC:DD:EE:01"));
    assert_eq!(registry.block_bt_device("11:22:33:44:55:66"), Ok(0));
    assert_eq!(registry.unblock_all_bt_devices(), 1);
    assert!(registry.blocked_bt_devices().is_empty());
}

#[tokio::test]
async fn consecutive_pastes_are_strict_fifo_and_coalesce_backup_restore_and_handle_empty_and_binary() {
    let input = MockInput::new();
    let paste_coord = PasteCoordinator::new();
    let limiter = AuthRateLimiter::new();
    let cfg = SilentInputConfig {
        restore_clipboard: true,
        ..SilentInputConfig::default()
    };

    // Config hot-refresh filter matches clipboard/paste messages without touching high-rate input frames
    assert!(message_needs_config_refresh(r#"{"type":"paste","content":"a"}"#));
    assert!(message_needs_config_refresh(r#"{"type":"get_clipboard"}"#));
    assert!(message_needs_config_refresh(r#"{"type":"text","content":"a"}"#));
    assert!(!message_needs_config_refresh(r#"{"type":"touchpad","c":[]}"#));
    assert!(!message_needs_config_refresh(r#"{"type":"mouse","dx":1,"dy":2}"#));
    assert!(!message_needs_config_refresh(r#"{"type":"ping","t":1}"#));

    // 1. Burst of 3 rapid consecutive pastes backs up ONCE, preserves strict FIFO order, and restores ONCE
    *input.initial_clipboard.lock().unwrap() = Some("original text".to_string());
    for text in ["first", "second", "third"] {
        let payload = format!(r#"{{"type":"paste","content":"{text}","mode":"gui"}}"#);
        let out = process_message(
            &payload,
            SessionContext {
                authenticated: true,
                config: &cfg,
                peer_ip: "127.0.0.1",
                conn_id: 50,
                auth_limiter: &limiter,
                input: Arc::clone(&input) as Arc<dyn InputController>,
                paste_coordinator: Arc::clone(&paste_coord),
                udp_registry: None,
                udp_session_id: None,
                touchpad_pacer: None,
            },
        )
        .await;
        assert!(out.reply.is_none());
    }
    // Wait for 3 * (60ms + 300ms) + margin = ~1300ms
    tokio::time::sleep(Duration::from_millis(1350)).await;
    assert_eq!(input.backup_calls.load(Ordering::Acquire), 1);
    assert_eq!(
        input.copied_texts.lock().unwrap().as_slice(),
        &[
            "first".to_string(),
            "second".to_string(),
            "third".to_string(),
            "original text".to_string(),
        ]
    );
    assert_eq!(
        input.restored_backups.lock().unwrap().as_slice(),
        &[ClipboardBackup::Text("original text".to_string())]
    );

    // 2. Empty clipboard before paste triggers Empty clear restore rather than leaving sent text
    input.copied_texts.lock().unwrap().clear();
    input.restored_backups.lock().unwrap().clear();
    *input.initial_clipboard.lock().unwrap() = None;
    process_message(
        r#"{"type":"paste","content":"ephemeral","mode":"terminal"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 50,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    tokio::time::sleep(Duration::from_millis(450)).await;
    assert_eq!(
        input.copied_texts.lock().unwrap().as_slice(),
        &["ephemeral".to_string()]
    );
    assert_eq!(
        input.restored_backups.lock().unwrap().as_slice(),
        &[ClipboardBackup::Empty]
    );

    // 3. Binary image/png clipboard survives consecutive text sends identically
    input.copied_texts.lock().unwrap().clear();
    input.restored_backups.lock().unwrap().clear();
    let png_blob = ClipboardBackup::Typed {
        mime: "image/png".to_string(),
        data: vec![0x89, 0x50, 0x4E, 0x47, 1, 2, 3, 4],
    };
    *input.initial_backup.lock().unwrap() = Some(Some(png_blob.clone()));
    for text in ["img-1", "img-2"] {
        let payload = format!(r#"{{"type":"paste","content":"{text}","mode":"gui"}}"#);
        process_message(
            &payload,
            SessionContext {
                authenticated: true,
                config: &cfg,
                peer_ip: "127.0.0.1",
                conn_id: 50,
                auth_limiter: &limiter,
                input: Arc::clone(&input) as Arc<dyn InputController>,
                paste_coordinator: Arc::clone(&paste_coord),
                udp_registry: None,
                udp_session_id: None,
                touchpad_pacer: None,
            },
        )
        .await;
    }
    tokio::time::sleep(Duration::from_millis(900)).await;
    assert_eq!(
        input.copied_texts.lock().unwrap().as_slice(),
        &["img-1".to_string(), "img-2".to_string()]
    );
    assert_eq!(input.restored_backups.lock().unwrap().as_slice(), &[png_blob]);
}

#[tokio::test]
async fn key_hold_down_up_and_disconnect_auto_release() {
    let input = MockInput::new();
    let cfg = SilentInputConfig::default();
    let limiter = AuthRateLimiter::new();
    let paste_coord = PasteCoordinator::new();

    process_message(
        r#"{"type":"key","key":"ctrl","action":"down"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 77,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;

    assert!(input.combos.lock().unwrap().is_empty());
    assert_eq!(
        input.held_key_ops.lock().unwrap().as_slice(),
        &[("ctrl".to_string(), true, 77)]
    );
    assert!(!input.held.lock().unwrap().is_empty());

    // Simulate abrupt disconnect cleanup via release_connection_buttons
    input.release_connection_buttons(77);
    assert!(input.held.lock().unwrap().is_empty());
    assert!(!input.uinput_events.lock().unwrap().is_empty());

    // Explicit "up" also dispatches set_key_hold(..., false, ...) cleanly
    process_message(
        r#"{"type":"key","key":"ctrl","action":"up"}"#,
        SessionContext {
            authenticated: true,
            config: &cfg,
            peer_ip: "127.0.0.1",
            conn_id: 77,
            auth_limiter: &limiter,
            input: Arc::clone(&input) as Arc<dyn InputController>,
            paste_coordinator: Arc::clone(&paste_coord),
            udp_registry: None,
            udp_session_id: None,
            touchpad_pacer: None,
        },
    )
    .await;
    assert_eq!(
        input.held_key_ops.lock().unwrap().as_slice(),
        &[
            ("ctrl".to_string(), true, 77),
            ("ctrl".to_string(), false, 77),
        ]
    );
}

