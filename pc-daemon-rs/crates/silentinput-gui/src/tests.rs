
use iced::theme::Mode;
use silentinput_core::config::{
    load_config_at,
    save_config_at, SilentInputConfig,
};
use silentinput_core::paths::SilentInputPaths;

use silentinput_core::i18n::{Locale, ALL_LOCALES};

use crate::helpers::parse_ip_list;
use crate::i18n::{
    acl_mode_options, dark_theme_preset_options, expire_options, find_option, language_options,
    light_theme_preset_options, theme_options,
};
use crate::messages;
use crate::style::{self, DarkThemePreset, LightThemePreset};
use crate::state::*;
use std::fs;
use silentinput_core::config::{is_valid_strong_token, STRONG_TOKEN_LEN};

fn tmp_paths(tag: &str) -> SilentInputPaths {
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let dir = std::env::temp_dir().join(format!(
        "silentinput_gui_test_{tag}_{}_{nanos}",
        std::process::id()
    ));
    SilentInputPaths::from_dir(dir)
}

#[test]
fn acl_debounce_flushes_on_matching_seq_and_blocks_stale_probe() {
    let paths = tmp_paths("acl_debounce");
    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());

    let _ = state.update(Message::WhitelistChanged(
        "127.0.0.1, 100.64.0.0/10".to_string(),
    ));
    assert!(state.pending_acl_save);
    let first_seq = state.acl_save_seq;

    // Background probe from before user edited must NOT overwrite in-progress edit or toggle
    let stale_probe = ProbeSnapshot {
        gen_before: state.config_generation.saturating_sub(1),
        service_gen_before: state.service_gen,
        autostart_gen_before: state.autostart_gen,
        config: SilentInputConfig {
            whitelist: vec!["192.168.*".to_string()],
            ..SilentInputConfig::default()
        },
        running: true,
        pid: 1234,
        autostart: Some(false),
        usb_devices: vec![],
        host_ips: vec!["192.168.1.10".to_string()],
        active_clients: vec![],
        blocked_ips: vec![],
        blocked_bt_devices: vec![],
    };
    let _ = state.update(Message::ProbeCompleted(Box::new(stale_probe)));
    assert_eq!(state.whitelist_input, "127.0.0.1, 100.64.0.0/10");
    assert!(state.running);
    assert_eq!(state.pid, 1234);

    // Stale service probe captured before ToggleService must not bounce switch back
    let pre_toggle_gen = state.service_gen;
    let _ = state.update(Message::ToggleService(false));
    assert!(!state.running);
    let stale_service_probe = ProbeSnapshot {
        gen_before: state.config_generation,
        service_gen_before: pre_toggle_gen,
        autostart_gen_before: state.autostart_gen,
        config: load_config_at(&paths),
        running: true,
        pid: 1234,
        autostart: Some(false),
        usb_devices: vec![],
        host_ips: vec![],
        active_clients: vec![],
        blocked_ips: vec![],
        blocked_bt_devices: vec![],
    };
    // Simulate action finish, then late arrival of pre-toggle probe
    state.service_action_count = 0;
    let _ = state.update(Message::ProbeCompleted(Box::new(stale_service_probe)));
    assert!(!state.running);

    // Stale seq must not flush early; matching seq saves to disk
    let _ = state.update(Message::WhitelistChanged("127.0.0.1, 10.*".to_string()));
    let second_seq = state.acl_save_seq;
    let _ = state.update(Message::FlushAclSave(first_seq));
    assert!(state.pending_acl_save);

    let _ = state.update(Message::FlushAclSave(second_seq));
    assert!(!state.pending_acl_save);
    let reloaded = load_config_at(&paths);
    assert_eq!(reloaded.whitelist, vec!["127.0.0.1", "10.*"]);

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn language_switch_persists_and_updates_ui_locale() {
    let paths = tmp_paths("lang");
    save_config_at(
        &paths,
        &SilentInputConfig {
            gui_language: "zh".to_string(),
            ..SilentInputConfig::default()
        },
    )
    .unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert_eq!(state.locale, Locale::ZhHans);
    assert_eq!(state.header_title(), "SilentInput 控制中心");

    let opts = language_options(state.locale);
    let hant_opt = find_option(&opts, "zh-hant").unwrap();
    assert_eq!(hant_opt.label, "繁體中文");
    let _ = state.update(Message::LanguageSelected(hant_opt));
    assert_eq!(state.locale, Locale::ZhHant);
    assert_eq!(load_config_at(&paths).gui_language, "zh-hant");

    let pl_opt = find_option(&opts, "pl").unwrap();
    assert_eq!(pl_opt.label, "Polski");
    let _ = state.update(Message::LanguageSelected(pl_opt));
    assert_eq!(state.locale, Locale::Pl);
    assert_eq!(state.header_title(), "Centrum sterowania SilentInput");
    assert_eq!(load_config_at(&paths).gui_language, "pl");

    let en_opt = find_option(&opts, "en").unwrap();
    let _ = state.update(Message::LanguageSelected(en_opt));
    assert_eq!(state.locale, Locale::En);
    assert_eq!(state.header_title(), "SilentInput Control Center");
    assert_eq!(load_config_at(&paths).gui_language, "en");

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn all_gui_messages_are_complete_and_placeholder_consistent() {
    for (key, msg) in messages::ALL_GUI_MESSAGES {
        let en_p0 = msg.en.matches("{0}").count();
        let en_p1 = msg.en.matches("{1}").count();
        let en_p2 = msg.en.matches("{2}").count();
        for loc in ALL_LOCALES {
            let val = msg.get(loc);
            assert!(
                !val.trim().is_empty(),
                "GUI message {key} is blank for {loc:?}"
            );
            assert!(
                !val.contains("{}"),
                "GUI message {key} uses unindexed '{{}}' instead of '{{0}}' for {loc:?}"
            );
            assert_eq!(val.matches("{0}").count(), en_p0, "GUI message {key} {{0}} mismatch for {loc:?}");
            assert_eq!(val.matches("{1}").count(), en_p1, "GUI message {key} {{1}} mismatch for {loc:?}");
            assert_eq!(val.matches("{2}").count(), en_p2, "GUI message {key} {{2}} mismatch for {loc:?}");
        }
    }
    let formatted = messages::MODAL_KICK_TARGET.fmt2(Locale::Pl, &"192.168.1.2", &"LAN");
    assert!(formatted.contains("192.168.1.2") && formatted.contains("LAN"));
    assert!(!formatted.contains("{0}") && !formatted.contains("{1}"));
}

#[test]
fn parse_ip_list_trims_and_skips_empty() {
    assert_eq!(
        parse_ip_list(" 127.0.0.1 , , 10.* , "),
        vec!["127.0.0.1", "10.*"]
    );
}

#[test]
fn modal_close_async_logs_and_uninstall_guard() {
    let paths = tmp_paths("modal_guard");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());

    // Async log loading sets initial loading modal, ignores stale sequences
    let _ = state.update(Message::OpenLogs);
    assert!(matches!(state.modal, Some(ModalView::Logs(_))));
    assert!(state.logs_loading);
    let first_seq = state.logs_seq;

    let _ = state.update(Message::LogsLoaded(first_seq.wrapping_sub(1), "stale".to_string()));
    assert!(state.logs_loading);

    let _ = state.update(Message::LogsLoaded(first_seq, "fresh log line".to_string()));
    assert!(!state.logs_loading);
    assert!(matches!(
        &state.modal,
        Some(ModalView::Logs(body)) if body == "fresh log line"
    ));

    // CloseModal dismisses logs modal (also triggered by Esc key subscription)
    let _ = state.update(Message::CloseModal);
    assert!(state.modal.is_none());

    // While uninstall_in_flight, CloseModal and repeated uninstall triggers are blocked
    state.modal = Some(ModalView::UninstallUserConfirm);
    state.uninstall_in_flight = true;
    let _ = state.update(Message::CloseModal);
    assert!(matches!(state.modal, Some(ModalView::UninstallUserConfirm)));
    let _ = state.update(Message::ConfirmUserUninstall);
    let _ = state.update(Message::StopServiceAndQuit);
    assert!(state.uninstall_in_flight);

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn theme_switch_follows_system_and_persists_override() {
    let paths = tmp_paths("theme");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert_eq!(state.config.gui_theme, "system");
    assert!(!style::is_dark_theme(&state.theme()));

    // In "system" mode, OS theme changes drive dark/light palette
    let _ = state.update(Message::SystemThemeChanged(Mode::Dark));
    assert!(state.is_dark());
    assert!(style::is_dark_theme(&state.theme()));

    let _ = state.update(Message::SystemThemeChanged(Mode::Light));
    assert!(!state.is_dark());
    assert!(!style::is_dark_theme(&state.theme()));

    // Manual "dark" override stays dark regardless of system light mode and persists
    let opts = theme_options(state.locale);
    let dark_opt = find_option(&opts, "dark").unwrap();
    let _ = state.update(Message::ThemeSelected(dark_opt));
    assert!(state.is_dark());
    assert!(style::is_dark_theme(&state.theme()));
    assert_eq!(load_config_at(&paths).gui_theme, "dark");

    // Manual "light" override stays light even when system switches to Dark
    let _ = state.update(Message::SystemThemeChanged(Mode::Dark));
    let light_opt = find_option(&opts, "light").unwrap();
    let _ = state.update(Message::ThemeSelected(light_opt));
    assert!(!state.is_dark());
    assert!(!style::is_dark_theme(&state.theme()));
    assert_eq!(load_config_at(&paths).gui_theme, "light");

    // Switching back to "system" immediately reflects current system_dark (true)
    let sys_opt = find_option(&opts, "system").unwrap();
    let _ = state.update(Message::ThemeSelected(sys_opt));
    assert!(state.is_dark());
    assert!(style::is_dark_theme(&state.theme()));
    assert_eq!(load_config_at(&paths).gui_theme, "system");

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn focus_transitions_and_queued_full_probe_preserve_guards() {
    let paths = tmp_paths("focus_probe");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert!(state.window_focused);
    state.autostart = true;
    state.usb_devices = vec!["1eda8461".to_string()];

    // Repeated Focused when already focused is a no-op
    let _ = state.update(Message::WindowFocused);
    assert!(!state.probe_in_flight);

    // Unfocused lowers polling cadence; starting a tick while in flight queues Focus refresh
    let _ = state.update(Message::WindowUnfocused);
    assert!(!state.window_focused);
    let _ = state.update(Message::TickProbe);
    assert!(state.probe_in_flight);

    let _ = state.update(Message::WindowFocused);
    assert!(state.window_focused);
    assert_eq!(
        state.queued_probe,
        Some(ProbeOptions {
            include_autostart: true,
        })
    );

    // Completing in-flight partial tick (autostart=None) keeps existing autostart
    // and immediately dispatches the queued full probe
    let partial_snap = ProbeSnapshot {
        gen_before: state.config_generation,
        service_gen_before: state.service_gen,
        autostart_gen_before: state.autostart_gen,
        config: load_config_at(&paths),
        running: true,
        pid: 4242,
        autostart: None,
        usb_devices: vec!["1eda8461".to_string()],
        host_ips: vec!["10.0.0.2".to_string()],
        active_clients: vec![],
        blocked_ips: vec![],
        blocked_bt_devices: vec![],
    };
    let _ = state.update(Message::ProbeCompleted(Box::new(partial_snap)));
    assert!(state.autostart);
    assert_eq!(state.usb_devices, vec!["1eda8461"]);
    assert_eq!(state.host_ips, vec!["10.0.0.2"]);
    assert!(state.queued_probe.is_none());
    assert!(state.probe_in_flight);

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn probe_failed_clears_in_flight_and_drains_queued_probe() {
    let paths = tmp_paths("probe_failed");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());

    // Simulate panic/cancellation inside spawn_blocking while another probe is queued
    let _ = state.update(Message::TickProbe);
    assert!(state.probe_in_flight);
    let _ = state.update(Message::WindowUnfocused);
    let _ = state.update(Message::WindowFocused);
    assert!(state.queued_probe.is_some());

    let _ = state.update(Message::ProbeFailed);
    assert!(state.queued_probe.is_none());
    assert!(state.probe_in_flight);

    // Next ProbeFailed with empty queue restores idle probe_in_flight = false
    let _ = state.update(Message::ProbeFailed);
    assert!(!state.probe_in_flight);

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn help_modal_and_reset_config_confirm() {
    let paths = tmp_paths("help_and_reset");
    // Start with customized non-default config
    let custom_cfg = SilentInputConfig {
        access_control_mode: "whitelist".to_string(),
        token_expire_mode: "never".to_string(),
        whitelist: vec!["100.*".to_string()],
        ..SilentInputConfig::default()
    };
    save_config_at(&paths, &custom_cfg).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert_eq!(state.config.access_control_mode, "whitelist");
    assert_eq!(state.config.token_expire_mode, "never");
    assert_eq!(state.whitelist_input, "100.*");

    // 1. Open and close Help modal
    let _ = state.update(Message::OpenHelp);
    assert!(matches!(state.modal, Some(ModalView::Help)));
    let _ = state.update(Message::CloseModal);
    assert!(state.modal.is_none());

    // 2. Open Reset modal
    let _ = state.update(Message::OpenResetConfig);
    assert!(matches!(state.modal, Some(ModalView::ResetConfigConfirm)));

    // 3. Confirm Reset modal
    let _ = state.update(Message::ConfirmResetConfig);
    assert!(state.modal.is_none());
    assert_eq!(state.config.access_control_mode, "localhost_only");
    assert_eq!(state.config.token_expire_mode, "1h");
    assert_eq!(state.config.auth_token.len(), STRONG_TOKEN_LEN);
    assert!(is_valid_strong_token(&state.config.auth_token));
    assert!(state.whitelist_input.contains("127.0.0.1"));
    assert!(state.whitelist_input.contains("172.16.0.0/12"));
    assert!(state.toast.is_some());

    // Verify persisted to disk
    let disk_cfg = load_config_at(&paths);
    assert_eq!(disk_cfg.access_control_mode, "localhost_only");
    assert_eq!(disk_cfg.token_expire_mode, "1h");
    assert_eq!(disk_cfg.auth_token, state.config.auth_token);

    // 4. Open QR Pairing modal and regenerate key live inside it
    let old_token = state.config.auth_token.clone();
    let _ = state.update(Message::OpenQrPairing);
    let old_uri = match &state.modal {
        Some(ModalView::QrPairing(qr)) => {
            assert!(qr.uri.starts_with("silentinput://pair?v=1&"));
            assert!(qr.uri.contains(&old_token));
            qr.uri.clone()
        }
        other => panic!("expected QrPairing modal, got {other:?}"),
    };
    let _ = state.update(Message::RegenerateToken);
    assert_ne!(state.config.auth_token, old_token);
    match &state.modal {
        Some(ModalView::QrPairing(qr)) => {
            assert_ne!(qr.uri, old_uri);
            assert!(qr.uri.contains(&state.config.auth_token));
        }
        other => panic!("expected updated QrPairing modal, got {other:?}"),
    }
    let _ = state.update(Message::CloseModal);
    assert!(state.modal.is_none());

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn settings_navigation_advanced_subpage_and_acl_flush_on_back() {
    let paths = tmp_paths("nav_settings");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert_eq!(state.page, ActivePage::Home);
    assert!(!state.show_key);

    let _ = state.update(Message::ToggleShowKey);
    assert!(state.show_key);
    let _ = state.update(Message::ToggleShowKey);
    assert!(!state.show_key);

    let _ = state.update(Message::OpenSettings);
    assert_eq!(state.page, ActivePage::Settings);

    // Editing ACL then entering AdvancedSettings flushes pending ACL immediately
    let _ = state.update(Message::WhitelistChanged("192.168.50.*".to_string()));
    assert!(state.pending_acl_save);
    let _ = state.update(Message::OpenAdvancedSettings);
    assert_eq!(state.page, ActivePage::AdvancedSettings);
    assert!(!state.pending_acl_save);
    assert_eq!(load_config_at(&paths).whitelist, vec!["192.168.50.*"]);

    let _ = state.update(Message::OpenSettings);
    assert_eq!(state.page, ActivePage::Settings);
    let _ = state.update(Message::OpenHome);
    assert_eq!(state.page, ActivePage::Home);

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn acl_mode_switch_between_localhost_and_lan_restarts_service() {
    let paths = tmp_paths("acl_restart");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert_eq!(state.config.access_control_mode, "localhost_only");

    let whitelist_opt = super::i18n::find_option(&super::i18n::acl_mode_options(state.locale), "whitelist").unwrap();
    let _ = state.update(Message::AclModeSelected(whitelist_opt));
    assert_eq!(state.config.access_control_mode, "whitelist");
    let restart_toast = state.toast.as_deref().unwrap_or("");
    assert!(
        restart_toast.contains("restart")
            || restart_toast.contains("重启")
            || restart_toast.contains("重啟")
    );

    let blacklist_opt = super::i18n::find_option(&super::i18n::acl_mode_options(state.locale), "blacklist").unwrap();
    let _ = state.update(Message::AclModeSelected(blacklist_opt));
    assert_eq!(state.config.access_control_mode, "blacklist");
    let no_restart_toast = state.toast.as_deref().unwrap_or("");
    assert!(!no_restart_toast.contains("restart"));
    assert!(!no_restart_toast.contains("重启"));
    assert!(!no_restart_toast.contains("重啟"));

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn all_19_theme_presets_roundtrip_and_resolve_distinct_palettes() {
    assert_eq!(LightThemePreset::ALL.len(), 7);
    assert_eq!(DarkThemePreset::ALL.len(), 12);

    let mut light_canvases = Vec::new();
    for preset in LightThemePreset::ALL {
        assert_eq!(LightThemePreset::from_key(preset.key()), *preset);
        let expected = style::light_palette(*preset);
        assert!(!expected.is_dark);
        let theme = style::build_theme(false, *preset, DarkThemePreset::DefaultDark);
        assert!(!style::is_dark_theme(&theme));
        assert_eq!(style::palette_from_theme(&theme), expected);
        light_canvases.push(expected.canvas);
    }
    for i in 0..light_canvases.len() {
        for j in (i + 1)..light_canvases.len() {
            assert_ne!(light_canvases[i], light_canvases[j]);
        }
    }

    let mut dark_canvases = Vec::new();
    for preset in DarkThemePreset::ALL {
        assert_eq!(DarkThemePreset::from_key(preset.key()), *preset);
        let expected = style::dark_palette(*preset);
        assert!(expected.is_dark);
        let theme = style::build_theme(true, LightThemePreset::DefaultLight, *preset);
        assert!(style::is_dark_theme(&theme));
        assert_eq!(style::palette_from_theme(&theme), expected);
        dark_canvases.push(expected.canvas);
    }
    for i in 0..dark_canvases.len() {
        for j in (i + 1)..dark_canvases.len() {
            assert_ne!(dark_canvases[i], dark_canvases[j]);
        }
    }

    assert_eq!(
        LightThemePreset::from_key("unknown_light"),
        LightThemePreset::DefaultLight
    );
    assert_eq!(
        DarkThemePreset::from_key("unknown_dark"),
        DarkThemePreset::DefaultDark
    );
}

#[test]
fn light_and_dark_theme_presets_persist_independently_and_follow_mode() {
    let paths = tmp_paths("theme_presets_persist");
    save_config_at(
        &paths,
        &SilentInputConfig {
            gui_light_theme_preset: "nonexistent".to_string(),
            gui_dark_theme_preset: "nonexistent".to_string(),
            ..SilentInputConfig::default()
        },
    )
    .unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert_eq!(state.light_preset(), LightThemePreset::DefaultLight);
    assert_eq!(state.dark_preset(), DarkThemePreset::DefaultDark);

    // Select a light preset and verify persistence + active palette in light mode
    let light_opts = light_theme_preset_options();
    let cat_light = find_option(&light_opts, "catppuccin").unwrap();
    let _ = state.update(Message::LightThemePresetSelected(cat_light));
    assert_eq!(state.config.gui_light_theme_preset, "catppuccin");
    assert_eq!(load_config_at(&paths).gui_light_theme_preset, "catppuccin");
    assert_eq!(
        state.active_palette(),
        style::light_palette(LightThemePreset::Catppuccin)
    );
    assert_eq!(
        style::palette_from_theme(&state.theme()),
        style::light_palette(LightThemePreset::Catppuccin)
    );

    // Select a dark preset; light stays catppuccin, dark becomes tokyo_night
    let dark_opts = dark_theme_preset_options();
    let tokyo_dark = find_option(&dark_opts, "tokyo_night").unwrap();
    let _ = state.update(Message::DarkThemePresetSelected(tokyo_dark));
    let disk_cfg = load_config_at(&paths);
    assert_eq!(disk_cfg.gui_light_theme_preset, "catppuccin");
    assert_eq!(disk_cfg.gui_dark_theme_preset, "tokyo_night");

    // Switch mode to Dark (via SystemThemeChanged) -> uses Tokyo Night
    let _ = state.update(Message::SystemThemeChanged(Mode::Dark));
    assert_eq!(
        state.active_palette(),
        style::dark_palette(DarkThemePreset::TokyoNight)
    );
    assert_eq!(
        style::palette_from_theme(&state.theme()),
        style::dark_palette(DarkThemePreset::TokyoNight)
    );

    // Manual Light override -> switches back to Catppuccin Light
    let mode_opts = theme_options(state.locale);
    let light_mode = find_option(&mode_opts, "light").unwrap();
    let _ = state.update(Message::ThemeSelected(light_mode));
    assert_eq!(
        state.active_palette(),
        style::light_palette(LightThemePreset::Catppuccin)
    );

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn close_window_flushes_pending_acl_save() {
    let paths = tmp_paths("close_window_flush");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    let _ = state.update(Message::WhitelistChanged("10.20.30.*".to_string()));
    assert!(state.pending_acl_save);

    let _ = state.update(Message::CloseWindow);
    assert!(!state.pending_acl_save);
    assert_eq!(load_config_at(&paths).whitelist, vec!["10.20.30.*"]);

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn active_clients_probe_and_allow_clipboard_read_persist() {
    use silentinput_core::control::ActiveClientInfo;

    let paths = tmp_paths("active_clients_clip");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert!(state.config.allow_clipboard_read);

    let _ = state.update(Message::ToggleAllowClipboardRead(false));
    assert!(!state.config.allow_clipboard_read);
    assert!(!load_config_at(&paths).allow_clipboard_read);

    let snap = ProbeSnapshot {
        gen_before: state.config_generation,
        service_gen_before: state.service_gen,
        autostart_gen_before: state.autostart_gen,
        config: load_config_at(&paths),
        running: true,
        pid: 99,
        autostart: None,
        usb_devices: vec![],
        host_ips: vec![],
        active_clients: vec![ActiveClientInfo {
            id: 5,
            transport: "lan_udp".to_string(),
            peer: "100.118.203.15".to_string(),
            authenticated: true,
            connected_at: 10.0,
        }],
        blocked_ips: vec!["192.168.1.88".to_string()],
        blocked_bt_devices: vec!["AA:BB:CC:11:22:33".to_string()],
    };
    let _ = state.update(Message::ProbeCompleted(Box::new(snap)));
    assert_eq!(state.active_clients.len(), 1);
    assert_eq!(state.active_clients[0].id, 5);
    assert_eq!(state.blocked_ips, vec!["192.168.1.88"]);
    assert_eq!(state.blocked_bt_devices, vec!["AA:BB:CC:11:22:33"]);

    // Disconnect confirmation modal + rotate key updates token cleanly
    let client_info = state.active_clients[0].clone();
    let old_token = state.config.auth_token.clone();
    let _ = state.update(Message::OpenDisconnectClientModal(client_info));
    assert!(matches!(state.modal, Some(ModalView::DisconnectClientConfirm(_))));
    let _ = state.update(Message::ConfirmDisconnectAndRotateKey(5));
    assert!(state.modal.is_none());
    assert!(state.active_clients.is_empty());
    assert_ne!(state.config.auth_token, old_token);

    let stopped_snap = ProbeSnapshot {
        gen_before: state.config_generation,
        service_gen_before: state.service_gen,
        autostart_gen_before: state.autostart_gen,
        config: load_config_at(&paths),
        running: false,
        pid: 0,
        autostart: None,
        usb_devices: vec![],
        host_ips: vec![],
        active_clients: vec![],
        blocked_ips: vec![],
        blocked_bt_devices: vec![],
    };
    let _ = state.update(Message::ProbeCompleted(Box::new(stopped_snap)));
    assert!(state.active_clients.is_empty());
    assert!(state.blocked_ips.is_empty());
    assert!(state.blocked_bt_devices.is_empty());

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn promote_blocked_ip_to_permanent_and_clear_blacklist() {
    let paths = tmp_paths("promote_blacklist");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    state.blocked_ips = vec!["192.168.1.50".to_string()];

    // Promoting localhost is rejected cleanly
    let _ = state.update(Message::PromoteBlockedIpToPermanent("127.0.0.1".to_string()));
    assert!(state.config.blacklist.is_empty());

    // Promoting valid LAN IP saves to blacklist, updates blacklist_input, removes temp entry
    let _ = state.update(Message::PromoteBlockedIpToPermanent(
        "::ffff:192.168.1.50".to_string(),
    ));
    assert_eq!(state.config.blacklist, vec!["192.168.1.50"]);
    assert_eq!(state.blacklist_input, "192.168.1.50");
    assert!(state.blocked_ips.is_empty());
    assert_eq!(load_config_at(&paths).blacklist, vec!["192.168.1.50"]);

    // Clearing blacklist removes both memory and disk entries
    let _ = state.update(Message::ClearBlacklist);
    assert!(state.config.blacklist.is_empty());
    assert!(state.blacklist_input.is_empty());
    assert!(load_config_at(&paths).blacklist.is_empty());

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn toggle_udp_mouse_persists_setting() {
    let paths = tmp_paths("udp_toggle");
    save_config_at(&paths, &SilentInputConfig::default()).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    assert!(state.config.enable_udp_mouse);

    let _ = state.update(Message::ToggleUdpMouse(false));
    assert!(!state.config.enable_udp_mouse);
    assert!(!load_config_at(&paths).enable_udp_mouse);

    let _ = state.update(Message::ToggleUdpMouse(true));
    assert!(state.config.enable_udp_mouse);
    assert!(load_config_at(&paths).enable_udp_mouse);

    let _ = fs::remove_dir_all(&paths.config_dir);
}

#[test]
fn expire_options_follow_chronological_order() {
    let opts = expire_options(Locale::ZhHans);
    let keys: Vec<&str> = opts.iter().map(|o| o.key).collect();
    assert_eq!(keys, vec!["1h", "24h", "7d", "never"]);
}

#[test]
fn bluetooth_permanent_blocklist_is_isolated_from_ip_acl() {
    let paths = tmp_paths("bt_perm_block");
    let cfg = SilentInputConfig {
        access_control_mode: "whitelist".to_string(),
        whitelist: vec!["127.0.0.1".to_string(), "100.64.0.0/10".to_string()],
        ..SilentInputConfig::default()
    };
    save_config_at(&paths, &cfg).unwrap();

    let (mut state, _) = ControlCenterState::new_with_paths(paths.clone());
    state.blocked_bt_devices = vec!["AA:BB:CC:11:22:33".to_string()];

    // Invalid MAC rejected
    let _ = state.update(Message::PromoteBlockedBtToPermanent("not-a-mac".to_string()));
    assert!(state.config.blocked_bluetooth_devices.is_empty());

    // Promoting valid BT MAC saves separately from IP whitelist & blacklist
    let _ = state.update(Message::PromoteBlockedBtToPermanent(
        "aa-bb-cc-11-22-33".to_string(),
    ));
    assert_eq!(
        state.config.blocked_bluetooth_devices,
        vec!["AA:BB:CC:11:22:33"]
    );
    assert!(state.blocked_bt_devices.is_empty());
    assert!(state.config.blacklist.is_empty());
    assert_eq!(
        state.config.whitelist,
        vec!["127.0.0.1", "100.64.0.0/10"]
    );

    // Switching IP ACL mode does not affect BT blocklist
    let bl_opt = find_option(&acl_mode_options(state.locale), "blacklist").unwrap();
    let _ = state.update(Message::AclModeSelected(bl_opt));
    let wl_opt = find_option(&acl_mode_options(state.locale), "whitelist").unwrap();
    let _ = state.update(Message::AclModeSelected(wl_opt));
    assert_eq!(
        load_config_at(&paths).blocked_bluetooth_devices,
        vec!["AA:BB:CC:11:22:33"]
    );

    // Removing single entry and clearing all persist cleanly
    let _ = state.update(Message::PromoteBlockedBtToPermanent(
        "11:22:33:44:55:66".to_string(),
    ));
    assert_eq!(state.config.blocked_bluetooth_devices.len(), 2);
    let _ = state.update(Message::RemovePermanentBlockedBtDevice(
        "aa:bb:cc:11:22:33".to_string(),
    ));
    assert_eq!(
        state.config.blocked_bluetooth_devices,
        vec!["11:22:33:44:55:66"]
    );
    let _ = state.update(Message::ClearPermanentBlockedBtDevices);
    assert!(state.config.blocked_bluetooth_devices.is_empty());
    assert!(load_config_at(&paths).blocked_bluetooth_devices.is_empty());

    let _ = fs::remove_dir_all(&paths.config_dir);
}

