use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

use silentinput_core::certs::{format_short_fingerprint, get_cert_sha256_hex_at};
use silentinput_core::config::{
    generate_pairing_token, get_token_status_text, load_config, regenerate_token, save_config,
    set_tls_enabled, set_udp_mouse_enabled, unix_timestamp_secs, SilentInputConfig,
};
use silentinput_core::control::{
    format_elapsed_duration, query_daemon_state, query_touchpad_stats, set_touchpad_trace,
};
use silentinput_core::i18n::Locale;
use silentinput_core::logs::{select_log_source, LogSource};
use silentinput_core::pairing::{build_pairing_payload_at, build_pairing_uri, render_qr_terminal};
use silentinput_core::paths::SilentInputPaths;
use silentinput_core::process::{
    get_all_host_ips, get_connected_usb_devices, get_package_uninstall_command,
    is_autostart_enabled, is_daemon_running, is_system_package_install, service_restart,
    service_start, service_stop, set_autostart_enabled, spawn_detached_binary,
};
use silentinput_core::touchpad::replay_trace_file;

use crate::messages;
use crate::render::{print_stats_table, render_trace_replay_report};

pub(crate) fn cmd_start() {
    let (ok, msg) = service_start();
    if ok {
        println!("✅ {msg}");
    } else {
        eprintln!("❌ {msg}");
    }
}

pub(crate) fn cmd_stop() {
    let (_, msg) = service_stop();
    println!("🛑 {msg}");
}

pub(crate) fn cmd_restart() {
    let (ok, msg) = service_restart();
    if ok {
        println!("✅ {msg}");
    } else {
        eprintln!("❌ {msg}");
    }
}

pub(crate) fn cmd_status(locale: Locale) {
    let config = load_config();
    let (running, pid) = is_daemon_running();

    println!("=========================================");
    println!("        {}        ", messages::STATUS_BANNER.get(locale));
    println!("=========================================");
    if running {
        let pid_info = if pid > 0 {
            format!(" (PID: {pid})")
        } else {
            String::new()
        };
        println!(
            "{}{}{}",
            messages::STATUS_LABEL_SERVICE.get(locale),
            messages::STATUS_RUNNING.get(locale),
            pid_info
        );
    } else {
        println!(
            "{}{}",
            messages::STATUS_LABEL_SERVICE.get(locale),
            messages::STATUS_STOPPED.get(locale)
        );
    }

    println!("{}{}", messages::STATUS_LABEL_PORT.get(locale), config.port);

    let mode = config.access_control_mode.as_str();
    let mode_desc = match mode {
        "whitelist" => messages::ACL_WHITELIST_DESC.get(locale),
        "blacklist" => messages::ACL_BLACKLIST_DESC.get(locale),
        "all" => messages::ACL_ALL_DESC.get(locale),
        "localhost_only" => messages::ACL_LOCALHOST_DESC.get(locale),
        other => other,
    };
    println!("{}{mode_desc}", messages::STATUS_LABEL_ACL.get(locale));

    if mode == "whitelist" {
        let desc = if config.whitelist.is_empty() {
            messages::STATUS_WHITELIST_EMPTY.get(locale).to_string()
        } else {
            config.whitelist.join(", ")
        };
        println!("{}{desc}", messages::STATUS_LABEL_WHITELIST.get(locale));
    }
    if mode == "blacklist" || !config.blacklist.is_empty() {
        let desc = if config.blacklist.is_empty() {
            messages::STATUS_EMPTY.get(locale).to_string()
        } else {
            config.blacklist.join(", ")
        };
        println!("{}{desc}", messages::STATUS_LABEL_BLACKLIST.get(locale));
    }

    let host_ips = get_all_host_ips();
    if host_ips.is_empty() {
        println!("{}", messages::STATUS_LAN_IP_NONE.get(locale));
    } else {
        println!("{}", messages::STATUS_LAN_IP_HEADER.get(locale));
        for hip in host_ips {
            println!("   • {hip}");
        }
    }

    let usb_devs = get_connected_usb_devices();
    if usb_devs.is_empty() {
        println!("{}", messages::STATUS_USB_NONE.get(locale));
    } else {
        println!(
            "{}",
            messages::STATUS_USB_CONNECTED.fmt1(locale, &usb_devs.join(", "))
        );
    }

    let expire_desc = get_token_status_text(&config, locale);
    println!(
        "{}{}",
        messages::STATUS_LABEL_KEY.get(locale),
        config.auth_token
    );
    println!(
        "{}{expire_desc}",
        messages::STATUS_LABEL_EXPIRE.get(locale)
    );
    println!("{}", messages::STATUS_WIRELESS_AUTH.get(locale));
    println!(
        "{}{}",
        messages::STATUS_LABEL_TLS.get(locale),
        if config.enable_tls {
            messages::STATUS_TLS_ON.get(locale)
        } else {
            messages::STATUS_TLS_OFF.get(locale)
        }
    );
    println!(
        "{}{}",
        messages::STATUS_LABEL_UDP.get(locale),
        if config.enable_udp_mouse {
            messages::STATUS_UDP_ON.get(locale)
        } else {
            messages::STATUS_UDP_OFF.get(locale)
        }
    );
    println!("{}", messages::STATUS_USB_MODE.get(locale));
    let restore_str = if config.restore_clipboard {
        messages::STATUS_CLIP_RESTORE_ON.get(locale)
    } else {
        messages::STATUS_CLIP_RESTORE_OFF.get(locale)
    };
    println!(
        "{}{restore_str}",
        messages::STATUS_LABEL_CLIP_RESTORE.get(locale)
    );
    let clip_pull_str = if config.allow_clipboard_read {
        messages::STATUS_CLIP_PULL_ON.get(locale)
    } else {
        messages::STATUS_CLIP_PULL_OFF.get(locale)
    };
    println!(
        "{}{clip_pull_str}",
        messages::STATUS_LABEL_CLIP_PULL.get(locale)
    );
    println!("{}", messages::STATUS_BT_CHANNEL.get(locale));
    if running {
        if let Some(snap) = query_daemon_state() {
            if snap.clients.is_empty() {
                println!("{}", messages::STATUS_CLIENTS_NONE.get(locale));
            } else {
                let now = unix_timestamp_secs();
                println!(
                    "{}",
                    messages::STATUS_CLIENTS_COUNT.fmt1(locale, &snap.clients.len())
                );
                for c in snap.clients {
                    let kind = match c.transport.as_str() {
                        "usb" => "USB",
                        "lan_udp" => "LAN · UDP",
                        "lan_tcp" => "LAN · TCP",
                        "bluetooth" => messages::TRANSPORT_BLUETOOTH.get(locale),
                        other => other,
                    };
                    let secs = (now - c.connected_at).max(0.0) as u64;
                    let dur = format_elapsed_duration(secs, locale);
                    let auth = if c.authenticated {
                        messages::AUTH_VERIFIED.get(locale)
                    } else {
                        messages::AUTH_PENDING.get(locale)
                    };
                    println!(
                        "{}",
                        messages::STATUS_CLIENT_ROW.fmt(
                            locale,
                            &[&c.id, &kind, &c.peer, &auth, &dur]
                        )
                    );
                }
            }
            if !snap.blocked_ips.is_empty() {
                println!(
                    "{}",
                    messages::STATUS_TEMP_BLOCKED.fmt1(locale, &snap.blocked_ips.join(", "))
                );
            }
        }
    }
    let autostart_str = if is_autostart_enabled() {
        messages::STATUS_AUTOSTART_ON.get(locale)
    } else {
        messages::STATUS_AUTOSTART_OFF.get(locale)
    };
    println!(
        "{}{autostart_str}",
        messages::STATUS_LABEL_AUTOSTART.get(locale)
    );
    println!("=========================================");
}

pub(crate) fn cmd_qr(locale: Locale) {
    let paths = SilentInputPaths::system();
    let config = load_config();
    let payload = build_pairing_payload_at(&paths, &config);
    let uri = build_pairing_uri(&payload);
    println!("=========================================");
    println!("{}", messages::QR_TITLE.get(locale));
    println!("=========================================");
    println!("{}{}", messages::QR_HOST_NAME.get(locale), payload.name);
    if payload.ips.is_empty() {
        println!(
            "{}{}",
            messages::QR_LAN_IP.get(locale),
            messages::QR_NO_LAN_IP.get(locale)
        );
    } else {
        println!(
            "{}{}",
            messages::QR_LAN_IP.get(locale),
            payload.ips.join(", ")
        );
    }
    println!("{}{}", messages::STATUS_LABEL_PORT.get(locale), payload.port);
    if config.enable_tls {
        let fp_short = get_cert_sha256_hex_at(&paths)
            .map(|h| format_short_fingerprint(&h))
            .unwrap_or_else(|| messages::QR_CERT_PENDING.get(locale).to_string());
        println!("{}", messages::QR_TLS_ON.fmt1(locale, &fp_short));
    } else {
        println!("{}", messages::QR_TLS_OFF.get(locale));
    }
    if config.access_control_mode == "localhost_only" {
        println!("{}", messages::QR_LOCALHOST_WARN.get(locale));
    }
    println!();
    if let Some(qr) = render_qr_terminal(&uri) {
        println!("{qr}");
    } else {
        eprintln!("{}", messages::QR_RENDER_ERR.get(locale));
    }
    println!("{}", messages::QR_SCAN_HINT.get(locale));
    println!("=========================================");
}

pub(crate) fn cmd_token(reset: bool, expire: Option<String>, qr: bool, locale: Locale) {
    let mut config = load_config();
    if reset {
        let new_token = regenerate_token();
        println!("{}", messages::TOKEN_GENERATED.fmt1(locale, &new_token));
        println!("{}", messages::TOKEN_RESTART_HINT.get(locale));
    } else if let Some(raw_mode) = expire {
        let mode = raw_mode.trim().to_ascii_lowercase();
        if !matches!(mode.as_str(), "never" | "24h" | "7d" | "1h") {
            println!("{}", messages::TOKEN_EXPIRE_INVALID.get(locale));
            return;
        }
        config.token_expire_mode = mode.clone();
        config.token_created_at = unix_timestamp_secs();
        let _ = save_config(&config);
        println!("{}", messages::TOKEN_EXPIRE_SET.fmt1(locale, &mode));
    } else {
        let expire_desc = get_token_status_text(&config, locale);
        println!("=========================================");
        println!(
            "{}{}",
            messages::TOKEN_CURRENT.get(locale),
            config.auth_token
        );
        println!("{}{expire_desc}", messages::TOKEN_EXPIRY.get(locale));
        println!("=========================================");
        println!("{}", messages::TOKEN_OPTIONS_HEADER.get(locale));
        println!(
            "  silentinput token --reset              - {}",
            messages::TOKEN_OPT_RESET.get(locale)
        );
        println!(
            "  silentinput token --qr                 - {}",
            messages::TOKEN_OPT_QR.get(locale)
        );
        println!(
            "  silentinput token --expire never       - {}",
            messages::TOKEN_OPT_NEVER.get(locale)
        );
        println!(
            "  silentinput token --expire 24h         - {}",
            messages::TOKEN_OPT_24H.get(locale)
        );
        println!(
            "  silentinput token --expire 7d          - {}",
            messages::TOKEN_OPT_7D.get(locale)
        );
        println!(
            "  silentinput token --expire 1h          - {}",
            messages::TOKEN_OPT_1H.get(locale)
        );
    }
    if qr {
        println!();
        cmd_qr(locale);
    }
}

pub(crate) fn cmd_tls(state: Option<String>, locale: Locale) {
    let config = load_config();
    let Some(raw) = state else {
        let state_str = if config.enable_tls {
            messages::TLS_CURRENT_ON.get(locale)
        } else {
            messages::TLS_CURRENT_OFF.get(locale)
        };
        println!("{}", messages::TLS_STATUS_PREFIX.fmt1(locale, &state_str));
        println!("{}", messages::USAGE_HEADER.get(locale));
        println!(
            "  silentinput tls on     - {}",
            messages::TLS_USAGE_ON.get(locale)
        );
        println!(
            "  silentinput tls off    - {}",
            messages::TLS_USAGE_OFF.get(locale)
        );
        println!("{}", messages::TLS_NOTE.get(locale));
        return;
    };

    match raw.trim().to_ascii_lowercase().as_str() {
        "on" | "enable" | "true" | "1" => {
            set_tls_enabled(true);
            println!("{}", messages::TLS_ENABLED_MSG.get(locale));
            cmd_restart();
        }
        "off" | "disable" | "false" | "0" => {
            set_tls_enabled(false);
            println!("{}", messages::TLS_DISABLED_MSG.get(locale));
            cmd_restart();
        }
        other => eprintln!("{}", messages::ERR_UNKNOWN_ON_OFF.fmt1(locale, &other)),
    }
}

pub(crate) fn cmd_stats(
    reset: bool,
    json_out: bool,
    record: Option<String>,
    stop_record: bool,
    replay: Option<String>,
    locale: Locale,
) {
    if let Some(path) = replay {
        match replay_trace_file(Path::new(&path), locale) {
            Ok(report) => {
                if json_out {
                    if let Ok(text) = serde_json::to_string_pretty(&report) {
                        println!("{text}");
                    }
                    return;
                }
                print!("{}", render_trace_replay_report(&report, locale));
            }
            Err(err) => eprintln!("{}", messages::ERR_REPLAY_FAILED.fmt1(locale, &err)),
        }
        return;
    }

    if let Some(path) = record {
        match set_touchpad_trace(Some(&path), locale) {
            Ok(snap) => {
                if json_out {
                    if let Ok(text) = serde_json::to_string_pretty(&snap) {
                        println!("{text}");
                    }
                } else {
                    println!("{}", messages::TRACE_RECORD_START_OK.fmt1(locale, &path));
                    println!("{}", messages::TRACE_RECORD_STOP_HINT.get(locale));
                }
            }
            Err(err) => eprintln!("{}", messages::ERR_RECORD_START.fmt1(locale, &err)),
        }
        return;
    }

    if stop_record {
        match set_touchpad_trace(None, locale) {
            Ok(snap) => {
                if json_out {
                    if let Ok(text) = serde_json::to_string_pretty(&snap) {
                        println!("{text}");
                    }
                } else {
                    println!("{}", messages::TRACE_RECORD_STOPPED.get(locale));
                    print_stats_table(&snap, locale);
                }
            }
            Err(err) => eprintln!("{}", messages::ERR_RECORD_STOP.fmt1(locale, &err)),
        }
        return;
    }

    match query_touchpad_stats(reset) {
        Some(snap) => {
            if json_out {
                if let Ok(text) = serde_json::to_string_pretty(&snap) {
                    println!("{text}");
                }
            } else {
                print_stats_table(&snap, locale);
                if reset {
                    println!("{}", messages::STATS_RESET_NOTICE.get(locale));
                }
            }
        }
        None => eprintln!("{}", messages::ERR_DAEMON_UNREACHABLE.get(locale)),
    }
}

pub(crate) fn cmd_udp(state: Option<String>, locale: Locale) {
    let config = load_config();
    let Some(raw) = state else {
        let state_str = if config.enable_udp_mouse {
            messages::STATUS_UDP_ON.get(locale)
        } else {
            messages::STATUS_UDP_OFF.get(locale)
        };
        println!("{}", messages::UDP_STATUS_PREFIX.fmt1(locale, &state_str));
        println!("{}", messages::USAGE_HEADER.get(locale));
        println!(
            "  silentinput udp on     - {}",
            messages::UDP_USAGE_ON.get(locale)
        );
        println!(
            "  silentinput udp off    - {}",
            messages::UDP_USAGE_OFF.get(locale)
        );
        return;
    };

    match raw.trim().to_ascii_lowercase().as_str() {
        "on" | "enable" | "true" | "1" => {
            set_udp_mouse_enabled(true);
            println!("{}", messages::UDP_ENABLED_MSG.get(locale));
            cmd_restart();
        }
        "off" | "disable" | "false" | "0" => {
            set_udp_mouse_enabled(false);
            println!("{}", messages::UDP_DISABLED_MSG.get(locale));
            cmd_restart();
        }
        other => eprintln!("{}", messages::ERR_UNKNOWN_ON_OFF.fmt1(locale, &other)),
    }
}

pub(crate) fn cmd_autostart(state: Option<String>, locale: Locale) {
    let Some(raw) = state else {
        let enabled = is_autostart_enabled();
        let state_str = if enabled {
            messages::AUTOSTART_ON_DESC.get(locale)
        } else {
            messages::AUTOSTART_OFF_DESC.get(locale)
        };
        println!(
            "{}",
            messages::AUTOSTART_STATUS_PREFIX.fmt1(locale, &state_str)
        );
        println!("{}", messages::USAGE_HEADER.get(locale));
        println!(
            "  silentinput autostart on   - {}",
            messages::AUTOSTART_USAGE_ON.get(locale)
        );
        println!(
            "  silentinput autostart off  - {}",
            messages::AUTOSTART_USAGE_OFF.get(locale)
        );
        return;
    };

    let (ok, msg) = match raw.trim().to_ascii_lowercase().as_str() {
        "on" | "enable" | "true" | "1" => set_autostart_enabled(true, locale),
        "off" | "disable" | "false" | "0" => set_autostart_enabled(false, locale),
        other => {
            eprintln!("{}", messages::ERR_UNKNOWN_ON_OFF.fmt1(locale, &other));
            return;
        }
    };
    if ok {
        println!("✅ {msg}");
    } else {
        eprintln!("❌ {msg}");
    }
}

pub(crate) fn cmd_logs(locale: Locale) {
    match select_log_source() {
        LogSource::Journald { unit } => {
            println!("{}", messages::LOGS_FOLLOWING_SYSTEMD.fmt1(locale, &unit));
            let _ = Command::new("journalctl")
                .args(["--user", "-u", &unit, "-n", "30", "-f", "--no-pager"])
                .status();
        }
        LogSource::File(log_file) => {
            if !log_file.exists() {
                println!(
                    "{}",
                    messages::LOGS_FILE_MISSING.fmt1(locale, &log_file.display())
                );
                return;
            }
            println!(
                "{}",
                messages::LOGS_FOLLOWING_FILE.fmt1(locale, &log_file.display())
            );
            let _ = Command::new("tail")
                .args(["-n", "30", "-f"])
                .arg(&log_file)
                .status();
        }
    }
}

pub(crate) fn cmd_gui(locale: Locale) {
    match spawn_detached_binary("silentinput-gui") {
        Ok(()) => println!("{}", messages::GUI_OPENED.get(locale)),
        Err(e) => eprintln!("{}", messages::GUI_OPEN_ERR.fmt1(locale, &e)),
    }
}

pub(crate) fn find_helper_script(name: &str) -> Option<PathBuf> {
    if let Ok(exe) = env::current_exe() {
        if let Some(dir) = exe.parent() {
            let candidate = dir.join(name);
            if candidate.exists() {
                return Some(candidate);
            }
        }
    }
    if let Some(home) = env::var_os("HOME") {
        let local_share = PathBuf::from(home)
            .join(".local")
            .join("share")
            .join("silentinput")
            .join(name);
        if local_share.exists() {
            return Some(local_share);
        }
    }
    None
}

pub(crate) fn cmd_install(args: Vec<String>, locale: Locale) {
    if let Some(script) = find_helper_script("install.sh") {
        let _ = Command::new("bash").arg(script).args(args).status();
    } else {
        println!("{}", messages::INSTALL_SKIPPED_PKG.get(locale));
    }
}

pub(crate) fn cmd_uninstall(args: Vec<String>, locale: Locale) {
    let pkg_cmd = get_package_uninstall_command();
    if is_system_package_install() || pkg_cmd.is_some() {
        let hint = pkg_cmd.unwrap_or("sudo apt remove silentinput  # or: sudo dnf remove silentinput");
        println!("{}", messages::UNINSTALL_PKG_HINT.get(locale));
        println!("   {hint}");
        return;
    }
    if let Some(script) = find_helper_script("uninstall.sh") {
        let _ = Command::new("bash").arg(script).args(args).status();
    } else {
        let (_, msg) = service_stop();
        println!("🛑 {msg}");
        eprintln!("{}", messages::UNINSTALL_MISSING_SCRIPT.get(locale));
    }
}

pub(crate) fn cmd_bluetooth(locale: Locale) {
    println!("=========================================");
    println!("{}", messages::BT_TITLE.get(locale));
    println!("=========================================");
    match Command::new("bluetoothctl").arg("show").output() {
        Ok(out) => {
            let text = String::from_utf8_lossy(&out.stdout);
            let mut name = messages::UNKNOWN_VALUE.get(locale).to_string();
            let mut addr = messages::UNKNOWN_VALUE.get(locale).to_string();
            let mut powered = messages::UNKNOWN_VALUE.get(locale).to_string();
            for line in text.lines() {
                let line = line.trim();
                if let Some(rest) = line.strip_prefix("Name:") {
                    name = rest.trim().to_string();
                } else if line.starts_with("Controller") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        addr = parts[1].to_string();
                    }
                } else if let Some(rest) = line.strip_prefix("Powered:") {
                    powered = if rest.to_ascii_lowercase().contains("yes") {
                        messages::BT_POWERED_ON.get(locale).to_string()
                    } else {
                        messages::BT_POWERED_OFF.get(locale).to_string()
                    };
                }
            }
            println!("{}", messages::BT_LABEL_CTRL.fmt1(locale, &powered));
            println!("{}", messages::BT_LABEL_NAME.fmt1(locale, &name));
            println!("{}", messages::BT_LABEL_MAC.fmt1(locale, &addr));
            println!("{}", messages::BT_LABEL_CHANNEL.get(locale));
            println!("{}", messages::BT_GUIDE_HEADER.get(locale));
            println!("{}", messages::BT_GUIDE_1.get(locale));
            println!("{}", messages::BT_GUIDE_2.get(locale));
        }
        Err(e) => {
            println!("{}", messages::BT_QUERY_ERR.fmt1(locale, &e));
        }
    }
    println!("=========================================");
}

pub(crate) fn cmd_reset(locale: Locale) {
    let default_cfg = SilentInputConfig {
        auth_token: generate_pairing_token(),
        token_created_at: unix_timestamp_secs(),
        ..SilentInputConfig::default()
    };
    if let Err(e) = save_config(&default_cfg) {
        eprintln!("{}", messages::RESET_ERR.fmt1(locale, &e));
        return;
    }
    println!("=========================================");
    println!("{}", messages::RESET_TITLE.get(locale));
    println!("=========================================");
    println!("{}", messages::RESET_ACL.get(locale));
    println!("{}", messages::RESET_EXPIRE.get(locale));
    println!("{}", messages::RESET_PORT.get(locale));
    println!("{}", messages::RESET_TLS.get(locale));
    println!("{}", messages::RESET_USB.get(locale));
    println!("{}", messages::RESET_WHITELIST.get(locale));
    println!(
        "{}",
        messages::RESET_NEW_KEY.fmt1(locale, &default_cfg.auth_token)
    );
    println!("=========================================");
    println!("{}", messages::RESET_RESTARTING.get(locale));
    let (ok, msg) = service_restart();
    if ok {
        println!("✅ {msg}");
    } else {
        println!("{}", messages::RESET_RESTART_MANUAL.get(locale));
    }
}
