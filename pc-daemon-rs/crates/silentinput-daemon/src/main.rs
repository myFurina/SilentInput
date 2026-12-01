mod adb;
mod auth_limiter;
mod bluetooth;
mod control_server;
mod input;
mod protocol;
#[cfg(test)]
mod test_support;
mod touchpad_pacer;
mod udp_mouse;
mod ws_server;

use std::fs::{self, OpenOptions};
use std::io;
use std::net::{Ipv4Addr, Ipv6Addr, SocketAddr};
use std::os::fd::AsRawFd;
use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;
use std::time::Duration;

use silentinput_core::acl::get_bind_addresses;
use silentinput_core::certs::ensure_certificates;
use silentinput_core::config::{ensure_config_dir_at, load_config};
use silentinput_core::paths::SilentInputPaths;
use silentinput_core::process::get_all_host_ips;
use socket2::{Domain, Protocol, Socket, Type};
use tokio::net::{TcpListener, UdpSocket};
use tokio::signal::unix::{signal, SignalKind};

use crate::adb::maintain_adb_reverse;
use crate::auth_limiter::AuthRateLimiter;
use crate::bluetooth::{run_bluetooth_server, BtServerDeps};
use crate::control_server::{run_control_server, ConnectionRegistry};
use crate::input::{maintain_uinput_device, InputController, SystemInputController};
use crate::protocol::DAEMON_VERSION;
use crate::udp_mouse::{run_udp_mouse_server, UdpSessionRegistry};
use crate::ws_server::{load_tls_acceptor, run_ws_listener, WsServerDeps};

fn cleanup_pid(paths: &SilentInputPaths) {
    let _ = fs::remove_file(paths.pid_file());
    let _ = fs::remove_file(paths.control_socket_file());
}

fn acquire_instance_lock(paths: &SilentInputPaths) -> Option<fs::File> {
    let lock_path = paths.config_dir.join("silentinput.lock");
    let file = OpenOptions::new()
        .create(true)
        .read(true)
        .write(true)
        .truncate(false)
        .mode(0o600)
        .open(&lock_path)
        .ok()?;
    let rc = unsafe { libc::flock(file.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) };
    if rc == 0 {
        Some(file)
    } else {
        None
    }
}

fn bind_tcp_listener(addr: &str, port: u16) -> io::Result<(TcpListener, String)> {
    if addr == "0.0.0.0" {
        if let Ok(sock) = Socket::new(Domain::IPV6, Type::STREAM, Some(Protocol::TCP)) {
            let _ = sock.set_only_v6(false);
            let _ = sock.set_reuse_address(true);
            let v6_addr = SocketAddr::from((Ipv6Addr::UNSPECIFIED, port));
            if sock.bind(&v6_addr.into()).is_ok()
                && sock.listen(128).is_ok()
                && sock.set_nonblocking(true).is_ok()
            {
                let std_listener: std::net::TcpListener = sock.into();
                if let Ok(listener) = TcpListener::from_std(std_listener) {
                    return Ok((listener, format!("[::]:{port}")));
                }
            }
        }
    } else if addr == "::1" {
        let sock = Socket::new(Domain::IPV6, Type::STREAM, Some(Protocol::TCP))?;
        let _ = sock.set_only_v6(true);
        let _ = sock.set_reuse_address(true);
        let v6_addr = SocketAddr::from((Ipv6Addr::LOCALHOST, port));
        sock.bind(&v6_addr.into())?;
        sock.listen(128)?;
        sock.set_nonblocking(true)?;
        let std_listener: std::net::TcpListener = sock.into();
        return Ok((TcpListener::from_std(std_listener)?, format!("[::1]:{port}")));
    }

    let ip: Ipv4Addr = addr
        .parse()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    let sock = Socket::new(Domain::IPV4, Type::STREAM, Some(Protocol::TCP))?;
    let _ = sock.set_reuse_address(true);
    let v4_addr = SocketAddr::from((ip, port));
    sock.bind(&v4_addr.into())?;
    sock.listen(128)?;
    sock.set_nonblocking(true)?;
    let std_listener: std::net::TcpListener = sock.into();
    Ok((TcpListener::from_std(std_listener)?, format!("{addr}:{port}")))
}

fn configure_low_latency_udp_socket(fd: std::os::fd::RawFd, is_ipv6: bool) {
    // DSCP AF41 (0x88) -> WMM AC_VI without AC_VO A-MPDU penalties, matching Android.
    let tos: libc::c_int = 0x88;
    let prio: libc::c_int = 5;
    unsafe {
        libc::setsockopt(
            fd,
            libc::IPPROTO_IP,
            libc::IP_TOS,
            (&tos as *const libc::c_int).cast(),
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
        if is_ipv6 {
            libc::setsockopt(
                fd,
                libc::IPPROTO_IPV6,
                libc::IPV6_TCLASS,
                (&tos as *const libc::c_int).cast(),
                std::mem::size_of::<libc::c_int>() as libc::socklen_t,
            );
        }
        libc::setsockopt(
            fd,
            libc::SOL_SOCKET,
            libc::SO_PRIORITY,
            (&prio as *const libc::c_int).cast(),
            std::mem::size_of::<libc::c_int>() as libc::socklen_t,
        );
    }
}

fn bind_udp_socket(addr: &str, port: u16) -> io::Result<(UdpSocket, String)> {
    if addr == "0.0.0.0" {
        if let Ok(sock) = Socket::new(Domain::IPV6, Type::DGRAM, Some(Protocol::UDP)) {
            let _ = sock.set_only_v6(false);
            let _ = sock.set_reuse_address(true);
            configure_low_latency_udp_socket(sock.as_raw_fd(), true);
            let v6_addr = SocketAddr::from((Ipv6Addr::UNSPECIFIED, port));
            if sock.bind(&v6_addr.into()).is_ok() && sock.set_nonblocking(true).is_ok() {
                let std_sock: std::net::UdpSocket = sock.into();
                if let Ok(udp_sock) = UdpSocket::from_std(std_sock) {
                    return Ok((udp_sock, format!("[::]:{port}")));
                }
            }
        }
    }

    let ip: Ipv4Addr = addr
        .parse()
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidInput, e))?;
    let sock = Socket::new(Domain::IPV4, Type::DGRAM, Some(Protocol::UDP))?;
    let _ = sock.set_reuse_address(true);
    configure_low_latency_udp_socket(sock.as_raw_fd(), false);
    let v4_addr = SocketAddr::from((ip, port));
    sock.bind(&v4_addr.into())?;
    sock.set_nonblocking(true)?;
    let std_sock: std::net::UdpSocket = sock.into();
    Ok((UdpSocket::from_std(std_sock)?, format!("{addr}:{port}")))
}

#[tokio::main]
async fn main() {
    if let Some(arg) = std::env::args().nth(1) {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("silentinput-daemon {DAEMON_VERSION}");
                return;
            }
            "--help" | "-h" => {
                println!("silentinput-daemon {DAEMON_VERSION}\nHeadless SilentInput PC companion daemon.");
                return;
            }
            _ => {}
        }
    }

    let paths = SilentInputPaths::system();
    let _ = ensure_config_dir_at(&paths);
    let Some(_instance_lock) = acquire_instance_lock(&paths) else {
        eprintln!("[SilentInput] Another silentinput-daemon instance is already running; exiting.");
        return;
    };
    let pid_path = paths.pid_file();
    let _ = fs::write(&pid_path, std::process::id().to_string());
    let _ = fs::set_permissions(&pid_path, fs::Permissions::from_mode(0o600));

    let input_impl = SystemInputController::new();
    let input: Arc<dyn InputController> = input_impl;

    input.ensure_ready(true);
    let config = load_config();
    let port = config.port;
    let bind_addrs = get_bind_addresses(&config);

    let auth_limiter = Arc::new(AuthRateLimiter::new());
    let next_conn_id = Arc::new(AtomicU64::new(1));
    let conn_registry = ConnectionRegistry::new();
    let paste_coordinator = protocol::PasteCoordinator::new();

    let control_handle = tokio::spawn(run_control_server(paths.clone(), Arc::clone(&conn_registry)));
    let uinput_handle = tokio::spawn(maintain_uinput_device(Arc::clone(&input)));
    let touchpad_pacer = touchpad_pacer::TouchpadPacer::spawn(
        Arc::clone(&input),
        conn_registry.touchpad_telemetry(),
    );
    let adb_handle = tokio::spawn(maintain_adb_reverse(port));
    let mut bt_deps = BtServerDeps::new(
        Arc::clone(&auth_limiter),
        Arc::clone(&input),
        Arc::clone(&paste_coordinator),
        Arc::clone(&next_conn_id),
    );
    bt_deps.conn_registry = Arc::clone(&conn_registry);
    bt_deps.touchpad_pacer = Some(Arc::clone(&touchpad_pacer));
    let (bt_shutdown_tx, bt_shutdown_rx) = tokio::sync::watch::channel(false);
    let bt_handle = tokio::spawn(run_bluetooth_server(bt_deps, bt_shutdown_rx));

    let host_ips = get_all_host_ips();
    let mut tls_acceptor = None;
    if config.enable_tls {
        match ensure_certificates() {
            Ok((cert_path, key_path)) => match load_tls_acceptor(&cert_path, &key_path) {
                Ok(acceptor) => {
                    tls_acceptor = Some(acceptor);
                    println!("[SilentInput] TLS Traffic Encryption (WSS) activated");
                }
                Err(err) => {
                    eprintln!("[SilentInput] Warning: Failed to load TLS certs: {err}");
                }
            },
            Err(err) => {
                eprintln!("[SilentInput] Warning: Failed to ensure TLS certs: {err}");
            }
        }
    }

    println!(
        "[SilentInput] Starting daemon version {DAEMON_VERSION} (PID: {})",
        std::process::id()
    );
    println!("[SilentInput] Port: {port} | Listening on: {bind_addrs:?}");
    println!(
        "[SilentInput] Available Host IPs: {}",
        if host_ips.is_empty() {
            "None".to_string()
        } else {
            host_ips.join(", ")
        }
    );
    println!(
        "[SilentInput] Access Control Mode: {}",
        config.access_control_mode
    );
    println!("[SilentInput] Wireless Authentication: Always Enabled (Token required)");
    println!(
        "[SilentInput] Traffic Encryption: {}",
        if tls_acceptor.is_some() {
            "TLS Enabled (WSS)"
        } else {
            "Plaintext (WS)"
        }
    );

    let mut udp_handles = Vec::new();
    let udp_enabled = config.access_control_mode != "localhost_only" && config.enable_udp_mouse;
    let mut udp_bound = false;
    let udp_registry = if udp_enabled {
        UdpSessionRegistry::new(port, true)
    } else {
        if config.access_control_mode != "localhost_only" && !config.enable_udp_mouse {
            println!("[SilentInput] UDP mouse channel disabled (TCP only)");
        }
        UdpSessionRegistry::disabled()
    };

    if udp_enabled {
        for addr in &bind_addrs {
            match bind_udp_socket(addr, port) {
                Ok((udp_sock, bind_spec)) => {
                    udp_bound = true;
                    println!(
                        "[SilentInput] UDP low-latency mouse channel listening on {bind_spec}"
                    );
                    udp_handles.push(tokio::spawn(run_udp_mouse_server(
                        udp_sock,
                        Arc::clone(&udp_registry),
                        Arc::clone(&input),
                        Some(Arc::clone(&touchpad_pacer)),
                    )));
                }
                Err(err) => {
                    eprintln!(
                        "[SilentInput] Warning: Failed to bind UDP mouse socket on {addr}:{port}: {err}"
                    );
                }
            }
        }
    }

    let active_udp_registry = if udp_bound {
        udp_registry
    } else {
        UdpSessionRegistry::disabled()
    };

    let mut ws_deps = WsServerDeps::new(
        Arc::clone(&auth_limiter),
        Arc::clone(&input),
        paste_coordinator,
        Arc::clone(&next_conn_id),
    );
    ws_deps.udp_registry = active_udp_registry;
    ws_deps.conn_registry = Arc::clone(&conn_registry);
    ws_deps.touchpad_pacer = Some(Arc::clone(&touchpad_pacer));

    let mut accept_handles = Vec::new();
    for addr in &bind_addrs {
        match bind_tcp_listener(addr, port) {
            Ok((listener, bind_spec)) => {
                let proto = if tls_acceptor.is_some() {
                    "WSS (TLS)"
                } else {
                    "WS"
                };
                println!("[SilentInput] Server listening on {bind_spec} ({proto})");
                accept_handles.push(tokio::spawn(run_ws_listener(
                    listener,
                    tls_acceptor.clone(),
                    ws_deps.clone(),
                )));
            }
            Err(err) => {
                eprintln!("[SilentInput] Warning: Failed to bind to {addr}:{port}: {err}");
            }
        }
        if addr == "127.0.0.1" {
            if let Ok((listener_v6, bind_spec_v6)) = bind_tcp_listener("::1", port) {
                let proto = if tls_acceptor.is_some() {
                    "WSS (TLS)"
                } else {
                    "WS"
                };
                println!("[SilentInput] Server listening on {bind_spec_v6} ({proto})");
                accept_handles.push(tokio::spawn(run_ws_listener(
                    listener_v6,
                    tls_acceptor.clone(),
                    ws_deps.clone(),
                )));
            }
        }
    }

    if accept_handles.is_empty() {
        eprintln!("[SilentInput] Error: Could not bind to any address!");
        for handle in udp_handles {
            handle.abort();
        }
        uinput_handle.abort();
        touchpad_pacer.shutdown();
        adb_handle.abort();
        bt_handle.abort();
        control_handle.abort();
        cleanup_pid(&paths);
        return;
    }

    let mut sigterm = signal(SignalKind::terminate()).ok();
    tokio::select! {
        _ = tokio::signal::ctrl_c() => {}
        _ = async {
            if let Some(ref mut s) = sigterm {
                s.recv().await;
            } else {
                std::future::pending::<()>().await;
            }
        } => {}
    }

    println!("\n[SilentInput] Shutting down daemon...");
    let _ = bt_shutdown_tx.send(true);
    let _ = tokio::time::timeout(Duration::from_millis(500), bt_handle).await;
    for handle in accept_handles {
        handle.abort();
    }
    for handle in udp_handles {
        handle.abort();
    }
    uinput_handle.abort();
    touchpad_pacer.shutdown();
    adb_handle.abort();
    control_handle.abort();
    cleanup_pid(&paths);
}

#[cfg(test)]
mod main_tests;
