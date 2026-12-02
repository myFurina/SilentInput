use std::process::Command;
use std::time::Duration;

use iced::theme::Mode;
use iced::widget::{
    operation, Id,
};
use iced::{window, Font, Task};
use silentinput_core::acl::{
    add_permanent_blacklist_ip, add_permanent_blocked_bluetooth_device, normalize_bluetooth_mac,
    normalize_ip_str, remove_permanent_blocked_bluetooth_device,
};
use silentinput_core::config::{
    generate_pairing_token, load_config_at, regenerate_token_at,
    save_config_at, unix_timestamp_secs, SilentInputConfig,
};
use silentinput_core::control::{
    block_bt_device_at, block_ip_at, disconnect_all_clients_at, disconnect_client_at,
    query_daemon_state_at, unblock_all_bt_devices_at, unblock_all_ips_at, unblock_bt_device_at,
    unblock_ip_at,
};
use silentinput_core::i18n::resolve_locale;
use silentinput_core::logs::read_log_tail_at;
use silentinput_core::paths::SilentInputPaths;
use silentinput_core::process::{
    get_all_host_ips, get_connected_usb_devices_if_server_running, get_package_uninstall_command,
    is_autostart_enabled_at, is_daemon_running_with_config, is_system_package_install,
    service_restart_at, service_start_at, service_stop_at, set_autostart_enabled_at,
};

use crate::helpers::{
    detect_cjk_mono_font_family, format_ip_list, parse_ip_list,
    perform_user_uninstall,
};
use crate::messages;
use crate::style::{DarkThemePreset, LightThemePreset};

use crate::state::*;

impl ControlCenterState {
    pub(crate) fn new_with_paths(paths: SilentInputPaths) -> (Self, Task<Message>) {
        let config = load_config_at(&paths);
        let locale = resolve_locale(&config.gui_language);
        let whitelist_input = format_ip_list(&config.whitelist);
        let blacklist_input = format_ip_list(&config.blacklist);
        let mono_font = detect_cjk_mono_font_family()
            .map(Font::with_name)
            .unwrap_or(Font::MONOSPACE);
        let state = Self {
            paths,
            config,
            locale,
            system_dark: false,
            window_focused: true,
            mono_font,
            page: ActivePage::Home,
            show_key: false,
            running: false,
            pid: 0,
            autostart: false,
            usb_devices: Vec::new(),
            host_ips: Vec::new(),
            active_clients: Vec::new(),
            blocked_ips: Vec::new(),
            blocked_bt_devices: Vec::new(),
            whitelist_input,
            blacklist_input,
            config_generation: 0,
            pending_acl_save: false,
            acl_save_seq: 0,
            service_action_count: 0,
            autostart_action_count: 0,
            service_gen: 0,
            autostart_gen: 0,
            probe_in_flight: false,
            queued_probe: None,
            toast: None,
            toast_seq: 0,
            modal: None,
            log_scroll_id: Id::unique(),
            logs_seq: 0,
            logs_loading: false,
            uninstall_in_flight: false,
        };
        (
            state,
            Task::batch([
                Task::done(Message::BootProbe),
                iced::system::theme().map(Message::SystemThemeChanged),
            ]),
        )
    }

    pub(crate) fn load_logs_async(&mut self) -> Task<Message> {
        self.logs_seq = self.logs_seq.saturating_add(1);
        self.logs_loading = true;
        let seq = self.logs_seq;
        let paths = self.paths.clone();
        let locale = self.locale;
        Task::perform(
            async move { tokio::task::spawn_blocking(move || read_log_tail_at(&paths, locale, 80)).await },
            move |res| match res {
                Ok(text) => Message::LogsLoaded(seq, text),
                Err(_) => Message::LogsLoaded(
                    seq,
                    messages::ERR_READ_LOGS.get(locale).to_string(),
                ),
            },
        )
    }

    pub(crate) fn show_toast(&mut self, msg: impl Into<String>) -> Task<Message> {
        self.toast = Some(msg.into());
        self.toast_seq = self.toast_seq.saturating_add(1);
        let seq = self.toast_seq;
        Task::perform(
            async move {
                tokio::time::sleep(Duration::from_secs(3)).await;
                seq
            },
            Message::DismissToast,
        )
    }

    pub(crate) fn request_probe(&mut self, opts: ProbeOptions) -> Task<Message> {
        if self.probe_in_flight {
            let queued = self.queued_probe.get_or_insert(ProbeOptions::default());
            queued.include_autostart |= opts.include_autostart;
            return Task::none();
        }
        self.run_probe_with(opts)
    }

    pub(crate) fn run_probe_with(&mut self, opts: ProbeOptions) -> Task<Message> {
        self.probe_in_flight = true;
        let paths = self.paths.clone();
        let gen_before = self.config_generation;
        let service_gen_before = self.service_gen;
        let autostart_gen_before = self.autostart_gen;
        Task::perform(
            async move {
                tokio::task::spawn_blocking(move || {
                    let cfg = load_config_at(&paths);
                    let (running, pid) = is_daemon_running_with_config(&paths, &cfg);
                    let autostart = opts
                        .include_autostart
                        .then(|| is_autostart_enabled_at(&paths));
                    let usb_devices = get_connected_usb_devices_if_server_running();
                    let host_ips = get_all_host_ips();
                    let daemon_state = if running {
                        query_daemon_state_at(&paths).unwrap_or_default()
                    } else {
                        Default::default()
                    };
                    ProbeSnapshot {
                        gen_before,
                        service_gen_before,
                        autostart_gen_before,
                        config: cfg,
                        running,
                        pid,
                        autostart,
                        usb_devices,
                        host_ips,
                        active_clients: daemon_state.clients,
                        blocked_ips: daemon_state.blocked_ips,
                        blocked_bt_devices: daemon_state.blocked_bt_devices,
                    }
                })
                .await
            },
            |res| match res {
                Ok(snap) => Message::ProbeCompleted(Box::new(snap)),
                Err(_) => Message::ProbeFailed,
            },
        )
    }

    pub(crate) fn flush_acl_if_pending(&mut self) {
        if self.pending_acl_save {
            self.pending_acl_save = false;
            self.config.whitelist = parse_ip_list(&self.whitelist_input);
            self.config.blacklist = parse_ip_list(&self.blacklist_input);
            let _ = save_config_at(&self.paths, &self.config);
        }
    }

    pub(crate) fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::BootProbe => self.request_probe(ProbeOptions {
                include_autostart: true,
            }),
            Message::TickProbe => self.request_probe(ProbeOptions {
                include_autostart: false,
            }),
            Message::ProbeFailed => {
                self.probe_in_flight = false;
                if let Some(queued) = self.queued_probe.take() {
                    return self.run_probe_with(queued);
                }
                Task::none()
            }
            Message::WindowFocused => {
                let was_unfocused = !self.window_focused;
                self.window_focused = true;
                if was_unfocused {
                    self.request_probe(ProbeOptions {
                        include_autostart: true,
                    })
                } else {
                    Task::none()
                }
            }
            Message::WindowUnfocused => {
                self.window_focused = false;
                Task::none()
            }
            Message::OpenHome => {
                self.flush_acl_if_pending();
                self.page = ActivePage::Home;
                Task::none()
            }
            Message::OpenSettings => {
                self.page = ActivePage::Settings;
                Task::none()
            }
            Message::OpenAdvancedSettings => {
                self.flush_acl_if_pending();
                self.page = ActivePage::AdvancedSettings;
                Task::none()
            }
            Message::ProbeCompleted(snap) => {
                self.probe_in_flight = false;
                if snap.gen_before == self.config_generation && !self.pending_acl_save {
                    self.config = snap.config;
                    self.locale = resolve_locale(&self.config.gui_language);
                    self.whitelist_input = format_ip_list(&self.config.whitelist);
                    self.blacklist_input = format_ip_list(&self.config.blacklist);
                }
                if self.service_action_count == 0
                    && snap.service_gen_before == self.service_gen
                {
                    self.running = snap.running;
                    self.pid = snap.pid;
                    if snap.running {
                        self.active_clients = snap.active_clients;
                        self.blocked_ips = snap.blocked_ips;
                        self.blocked_bt_devices = snap.blocked_bt_devices;
                    } else {
                        self.active_clients.clear();
                        self.blocked_ips.clear();
                        self.blocked_bt_devices.clear();
                    }
                }
                if let Some(autostart) = snap.autostart {
                    if self.autostart_action_count == 0
                        && snap.autostart_gen_before == self.autostart_gen
                    {
                        self.autostart = autostart;
                    }
                }
                self.usb_devices = snap.usb_devices;
                self.host_ips = snap.host_ips;

                if let Some(queued) = self.queued_probe.take() {
                    return self.run_probe_with(queued);
                }
                Task::none()
            }
            Message::ToggleService(enable) => {
                if self.service_action_count > 0 {
                    return Task::none();
                }
                self.service_action_count += 1;
                self.service_gen = self.service_gen.saturating_add(1);
                self.running = enable;
                let paths = self.paths.clone();
                let locale = self.locale;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            if enable {
                                service_start_at(&paths)
                            } else {
                                service_stop_at(&paths)
                            }
                        })
                        .await
                    },
                    move |res| match res {
                        Ok((ok, msg)) => Message::ServiceActionFinished(ok, msg),
                        Err(_) => Message::ServiceActionFinished(
                            false,
                            messages::ERR_WORKER_FAILED.get(locale).to_string(),
                        ),
                    },
                )
            }
            Message::ServiceActionFinished(ok, msg) => {
                self.service_action_count = self.service_action_count.saturating_sub(1);
                let toast_task = if !ok && !msg.is_empty() {
                    self.show_toast(msg)
                } else {
                    Task::none()
                };
                Task::batch([
                    toast_task,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::ToggleAutostart(enable) => {
                if self.autostart_action_count > 0 {
                    return Task::none();
                }
                self.autostart_action_count += 1;
                self.autostart_gen = self.autostart_gen.saturating_add(1);
                self.autostart = enable;
                let paths = self.paths.clone();
                let locale = self.locale;
                Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            set_autostart_enabled_at(&paths, enable, locale)
                        })
                        .await
                    },
                    |res| match res {
                        Ok((ok, msg)) => Message::AutostartActionFinished(ok, msg),
                        Err(_) => Message::AutostartActionFinished(false, String::new()),
                    },
                )
            }
            Message::AutostartActionFinished(_ok, msg) => {
                self.autostart_action_count = self.autostart_action_count.saturating_sub(1);
                let mut tasks = Vec::new();
                if !msg.is_empty() {
                    tasks.push(self.show_toast(msg));
                }
                tasks.push(self.request_probe(ProbeOptions {
                    include_autostart: true,
                }));
                Task::batch(tasks)
            }
            Message::CopyToken => {
                let tok = self.config.auth_token.clone();
                if tok.is_empty() {
                    return Task::none();
                }
                let toast = self.show_toast(messages::TOAST_KEY_COPIED.get(self.locale));
                Task::batch([iced::clipboard::write(tok), toast])
            }
            Message::ToggleShowKey => {
                self.show_key = !self.show_key;
                Task::none()
            }
            Message::RegenerateToken => {
                self.config_generation += 1;
                let new_tok = regenerate_token_at(&self.paths);
                self.config = load_config_at(&self.paths);
                if matches!(self.modal, Some(ModalView::QrPairing(_))) {
                    self.modal = Some(ModalView::QrPairing(self.build_qr_data()));
                }
                let prefix: String = new_tok.chars().take(12).collect();
                let msg = messages::TOAST_NEW_KEY.fmt1(self.locale, &prefix);
                self.show_toast(msg)
            }
            Message::OpenQrPairing => {
                self.modal = Some(ModalView::QrPairing(self.build_qr_data()));
                Task::none()
            }
            Message::ExpireModeSelected(opt) => {
                self.config_generation += 1;
                self.config.token_expire_mode = opt.key.to_string();
                self.config.token_created_at = unix_timestamp_secs();
                let _ = save_config_at(&self.paths, &self.config);
                let msg = messages::TOAST_EXPIRE_SET.fmt1(self.locale, &opt.label);
                self.show_toast(msg)
            }
            Message::ToggleUsbNoAuth(enable) => {
                self.config_generation += 1;
                self.config.allow_usb_unauthenticated = enable;
                let _ = save_config_at(&self.paths, &self.config);
                Task::none()
            }
            Message::ToggleRestoreClipboard(enable) => {
                self.config_generation += 1;
                self.config.restore_clipboard = enable;
                let _ = save_config_at(&self.paths, &self.config);
                Task::none()
            }
            Message::ToggleAllowClipboardRead(enable) => {
                self.config_generation += 1;
                self.config.allow_clipboard_read = enable;
                let _ = save_config_at(&self.paths, &self.config);
                Task::none()
            }
            Message::OpenDisconnectClientModal(client) => {
                self.modal = Some(ModalView::DisconnectClientConfirm(client));
                Task::none()
            }
            Message::ConfirmDisconnectClientOnly(id) => {
                self.modal = None;
                let paths = self.paths.clone();
                let locale = self.locale;
                let kicked = disconnect_client_at(&paths, id);
                self.active_clients.retain(|c| c.id != id);
                let toast = match kicked {
                    Some(n) if n > 0 => self.show_toast(messages::TOAST_DISCONNECTED.get(locale)),
                    _ => self.show_toast(messages::TOAST_CLIENT_OFFLINE.get(locale)),
                };
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::ConfirmDisconnectAndBlockIp { id, ip } => {
                self.modal = None;
                let paths = self.paths.clone();
                let locale = self.locale;
                let res = block_ip_at(&paths, &ip);
                self.active_clients.retain(|c| c.id != id && c.peer != ip);
                let toast = match res {
                    Ok(_) => {
                        if !self.blocked_ips.contains(&ip) {
                            self.blocked_ips.push(ip.clone());
                            self.blocked_ips.sort();
                        }
                        self.show_toast(messages::TOAST_DISCONNECTED_BLOCKED_IP.fmt1(locale, &ip))
                    }
                    Err(err) => self.show_toast(err),
                };
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::ConfirmDisconnectAndBlockBt { id, mac } => {
                self.modal = None;
                let paths = self.paths.clone();
                let locale = self.locale;
                let norm = normalize_bluetooth_mac(&mac);
                let res = block_bt_device_at(&paths, &norm);
                self.active_clients.retain(|c| {
                    c.id != id
                        && !(c.transport == "bluetooth"
                            && normalize_bluetooth_mac(&c.peer) == norm)
                });
                let toast = match res {
                    Ok(_) => {
                        if !self.blocked_bt_devices.contains(&norm) {
                            self.blocked_bt_devices.push(norm.clone());
                            self.blocked_bt_devices.sort();
                        }
                        self.show_toast(
                            messages::TOAST_DISCONNECTED_BLOCKED_BT.fmt1(locale, &norm),
                        )
                    }
                    Err(err) => self.show_toast(err),
                };
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::ConfirmDisconnectAndRotateKey(id) => {
                self.modal = None;
                self.config_generation += 1;
                let _new_tok = regenerate_token_at(&self.paths);
                self.config = load_config_at(&self.paths);
                let _ = disconnect_client_at(&self.paths, id);
                self.active_clients.retain(|c| c.id != id);
                let toast = self.show_toast(messages::TOAST_DISCONNECTED_ROTATED.get(self.locale));
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::PromoteBlockedIpToPermanent(ip) => {
                self.flush_acl_if_pending();
                let toast = match add_permanent_blacklist_ip(&mut self.config.blacklist, &ip) {
                    Ok(_) => {
                        self.config_generation += 1;
                        self.blacklist_input = format_ip_list(&self.config.blacklist);
                        let _ = save_config_at(&self.paths, &self.config);
                        let _ = unblock_ip_at(&self.paths, &ip);
                        let norm = normalize_ip_str(&ip);
                        self.blocked_ips.retain(|x| normalize_ip_str(x) != norm);
                        self.show_toast(
                            messages::TOAST_ADDED_PERMANENT_BLACKLIST.fmt1(self.locale, &norm),
                        )
                    }
                    Err(err) => self.show_toast(err),
                };
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::PromoteBlockedBtToPermanent(mac) => {
                let norm = normalize_bluetooth_mac(&mac);
                let toast = match add_permanent_blocked_bluetooth_device(
                    &mut self.config.blocked_bluetooth_devices,
                    &norm,
                ) {
                    Ok(_) => {
                        self.config_generation += 1;
                        let _ = save_config_at(&self.paths, &self.config);
                        let _ = unblock_bt_device_at(&self.paths, &norm);
                        self.blocked_bt_devices
                            .retain(|x| normalize_bluetooth_mac(x) != norm);
                        self.show_toast(
                            messages::TOAST_ADDED_PERMANENT_BT_BLOCKLIST.fmt1(self.locale, &norm),
                        )
                    }
                    Err(err) => self.show_toast(err),
                };
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::ClearBlacklist => {
                self.pending_acl_save = false;
                self.config_generation += 1;
                self.blacklist_input.clear();
                self.config.blacklist.clear();
                let _ = save_config_at(&self.paths, &self.config);
                self.show_toast(messages::TOAST_CLEARED_BLACKLIST.get(self.locale))
            }
            Message::RemovePermanentBlockedBtDevice(mac) => {
                let norm = normalize_bluetooth_mac(&mac);
                if remove_permanent_blocked_bluetooth_device(
                    &mut self.config.blocked_bluetooth_devices,
                    &norm,
                ) {
                    self.config_generation += 1;
                    let _ = save_config_at(&self.paths, &self.config);
                }
                self.show_toast(
                    messages::TOAST_REMOVED_PERMANENT_BT_BLOCKLIST.fmt1(self.locale, &norm),
                )
            }
            Message::ClearPermanentBlockedBtDevices => {
                self.config_generation += 1;
                self.config.blocked_bluetooth_devices.clear();
                let _ = save_config_at(&self.paths, &self.config);
                self.show_toast(messages::TOAST_CLEARED_BT_BLOCKLIST.get(self.locale))
            }
            Message::UnblockIp(ip) => {
                let paths = self.paths.clone();
                let locale = self.locale;
                let _ = unblock_ip_at(&paths, &ip);
                self.blocked_ips.retain(|x| x != &ip);
                let toast = self.show_toast(messages::TOAST_UNBLOCKED_IP.fmt1(locale, &ip));
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::UnblockBtDevice(mac) => {
                let paths = self.paths.clone();
                let locale = self.locale;
                let norm = normalize_bluetooth_mac(&mac);
                let _ = unblock_bt_device_at(&paths, &norm);
                self.blocked_bt_devices
                    .retain(|x| normalize_bluetooth_mac(x) != norm);
                let toast = self.show_toast(messages::TOAST_UNBLOCKED_BT.fmt1(locale, &norm));
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::UnblockAllBlocked => {
                let paths = self.paths.clone();
                let locale = self.locale;
                let _ = unblock_all_ips_at(&paths);
                let _ = unblock_all_bt_devices_at(&paths);
                self.blocked_ips.clear();
                self.blocked_bt_devices.clear();
                let toast = self.show_toast(messages::TOAST_UNBLOCKED_ALL.get(locale));
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::DisconnectAllClients => {
                let paths = self.paths.clone();
                let locale = self.locale;
                let kicked = disconnect_all_clients_at(&paths);
                self.active_clients.clear();
                let toast = if kicked.unwrap_or(0) > 0 {
                    self.show_toast(messages::TOAST_DISCONNECTED_ALL.get(locale))
                } else {
                    Task::none()
                };
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::ToggleUdpMouse(enable) => {
                if self.service_action_count > 0 {
                    return Task::none();
                }
                self.config_generation += 1;
                self.config.enable_udp_mouse = enable;
                let _ = save_config_at(&self.paths, &self.config);
                if self.running && self.config.access_control_mode != "localhost_only" {
                    let toast =
                        self.show_toast(messages::TOAST_TRANSPORT_RESTARTING.get(self.locale));
                    Task::batch([toast, Task::done(Message::RestartService)])
                } else {
                    self.show_toast(messages::TOAST_TRANSPORT_SAVED.get(self.locale))
                }
            }
            Message::ToggleTls(enable) => {
                if self.service_action_count > 0 {
                    return Task::none();
                }
                self.config_generation += 1;
                self.config.enable_tls = enable;
                let _ = save_config_at(&self.paths, &self.config);
                let toast = self.show_toast(messages::TOAST_TLS_RESTARTING.get(self.locale));
                Task::batch([toast, Task::done(Message::RestartService)])
            }
            Message::CopyIp(ip) => {
                let msg = messages::TOAST_IP_COPIED.fmt1(self.locale, &ip);
                Task::batch([iced::clipboard::write(ip), self.show_toast(msg)])
            }
            Message::OpenExternalUrl(url) => {
                if Command::new("xdg-open").arg(url).spawn().is_err() {
                    let msg = messages::TOAST_URL_COPIED.fmt1(self.locale, &url);
                    Task::batch([iced::clipboard::write(url.to_string()), self.show_toast(msg)])
                } else {
                    Task::none()
                }
            }
            Message::AclModeSelected(opt) => {
                let was_localhost = self.config.access_control_mode == "localhost_only";
                let now_localhost = opt.key == "localhost_only";
                self.config_generation += 1;
                self.config.access_control_mode = opt.key.to_string();
                let _ = save_config_at(&self.paths, &self.config);
                if was_localhost != now_localhost && self.service_action_count == 0 {
                    let toast = self.show_toast(messages::TOAST_ACL_RESTARTING.get(self.locale));
                    Task::batch([toast, Task::done(Message::RestartService)])
                } else {
                    self.show_toast(messages::TOAST_ACL_UPDATED.get(self.locale))
                }
            }
            Message::WhitelistChanged(val) => {
                self.whitelist_input = val;
                self.config.whitelist = parse_ip_list(&self.whitelist_input);
                self.schedule_acl_debounce()
            }
            Message::BlacklistChanged(val) => {
                self.blacklist_input = val;
                self.config.blacklist = parse_ip_list(&self.blacklist_input);
                self.schedule_acl_debounce()
            }
            Message::FlushAclSave(seq) => {
                if seq == self.acl_save_seq && self.pending_acl_save {
                    self.flush_acl_if_pending();
                }
                Task::none()
            }
            Message::LanguageSelected(opt) => {
                if opt.key == self.config.gui_language {
                    return Task::none();
                }
                self.config_generation += 1;
                self.config.gui_language = opt.key.to_string();
                let _ = save_config_at(&self.paths, &self.config);
                self.locale = resolve_locale(&self.config.gui_language);
                self.show_toast(messages::TOAST_LANGUAGE_UPDATED.get(self.locale))
            }
            Message::ThemeSelected(opt) => {
                if opt.key == self.config.gui_theme {
                    return Task::none();
                }
                self.config_generation += 1;
                self.config.gui_theme = opt.key.to_string();
                let _ = save_config_at(&self.paths, &self.config);
                self.show_toast(messages::TOAST_THEME_UPDATED.get(self.locale))
            }
            Message::LightThemePresetSelected(opt) => {
                let preset = LightThemePreset::from_key(opt.key);
                if preset.key() == self.light_preset().key()
                    && self.config.gui_light_theme_preset == preset.key()
                {
                    return Task::none();
                }
                self.config_generation += 1;
                self.config.gui_light_theme_preset = preset.key().to_string();
                let _ = save_config_at(&self.paths, &self.config);
                let msg = messages::TOAST_LIGHT_PRESET.fmt1(self.locale, &preset.display_name());
                self.show_toast(msg)
            }
            Message::DarkThemePresetSelected(opt) => {
                let preset = DarkThemePreset::from_key(opt.key);
                if preset.key() == self.dark_preset().key()
                    && self.config.gui_dark_theme_preset == preset.key()
                {
                    return Task::none();
                }
                self.config_generation += 1;
                self.config.gui_dark_theme_preset = preset.key().to_string();
                let _ = save_config_at(&self.paths, &self.config);
                let msg = messages::TOAST_DARK_PRESET.fmt1(self.locale, &preset.display_name());
                self.show_toast(msg)
            }
            Message::SystemThemeChanged(mode) => {
                self.system_dark = matches!(mode, Mode::Dark);
                Task::none()
            }
            Message::RestartService => {
                if self.service_action_count > 0 {
                    return Task::none();
                }
                self.service_action_count += 1;
                self.service_gen = self.service_gen.saturating_add(1);
                let paths = self.paths.clone();
                let toast = self.show_toast(messages::TOAST_RESTARTING_SERVICE.get(self.locale));
                let restart_task = Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            let _ = service_restart_at(&paths);
                        })
                        .await
                    },
                    |_| Message::RestartActionFinished,
                );
                Task::batch([toast, restart_task])
            }
            Message::RestartActionFinished => {
                self.service_action_count = self.service_action_count.saturating_sub(1);
                let toast = self.show_toast(messages::TOAST_SERVICE_RESTARTED.get(self.locale));
                Task::batch([
                    toast,
                    self.request_probe(ProbeOptions {
                        include_autostart: false,
                    }),
                ])
            }
            Message::OpenLogs => {
                self.modal = Some(ModalView::Logs(
                    messages::LOADING_LOGS.get(self.locale).to_string(),
                ));
                self.load_logs_async()
            }
            Message::RefreshLogs => {
                if self.logs_loading {
                    return Task::none();
                }
                self.load_logs_async()
            }
            Message::LogsLoaded(seq, text) => {
                if seq != self.logs_seq {
                    return Task::none();
                }
                self.logs_loading = false;
                if matches!(self.modal, Some(ModalView::Logs(_))) {
                    self.modal = Some(ModalView::Logs(text));
                    operation::snap_to_end(self.log_scroll_id.clone())
                } else {
                    Task::none()
                }
            }
            Message::OpenHelp => {
                self.modal = Some(ModalView::Help);
                Task::none()
            }
            Message::OpenResetConfig => {
                self.modal = Some(ModalView::ResetConfigConfirm);
                Task::none()
            }
            Message::ConfirmResetConfig => {
                self.modal = None;
                let default_cfg = SilentInputConfig {
                    auth_token: generate_pairing_token(),
                    token_created_at: unix_timestamp_secs(),
                    ..SilentInputConfig::default()
                };
                self.config = default_cfg;
                self.whitelist_input = format_ip_list(&self.config.whitelist);
                self.blacklist_input = format_ip_list(&self.config.blacklist);
                let _ = save_config_at(&self.paths, &self.config);
                self.config_generation += 1;
                self.pending_acl_save = false;

                self.service_action_count += 1;
                self.service_gen += 1;
                let paths = self.paths.clone();
                let locale = self.locale;
                let restart_task = Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || service_restart_at(&paths)).await
                    },
                    move |res| match res {
                        Ok((ok, msg)) => Message::ServiceActionFinished(ok, msg),
                        Err(_) => Message::ServiceActionFinished(
                            false,
                            messages::ERR_RESTART_FAILED.get(locale).to_string(),
                        ),
                    },
                );
                let toast = self.show_toast(messages::TOAST_FACTORY_RESET.get(self.locale));
                Task::batch([toast, restart_task])
            }
            Message::CloseModal => {
                if self.uninstall_in_flight {
                    return Task::none();
                }
                self.modal = None;
                self.logs_loading = false;
                Task::none()
            }
            Message::OpenUninstall => {
                let pkg_cmd = get_package_uninstall_command();
                if is_system_package_install() || pkg_cmd.is_some() {
                    let hint = pkg_cmd.unwrap_or("sudo apt remove silentinput").to_string();
                    self.modal = Some(ModalView::UninstallPackage(hint));
                } else {
                    self.modal = Some(ModalView::UninstallUserConfirm);
                }
                Task::none()
            }
            Message::StopServiceAndQuit => {
                if self.uninstall_in_flight {
                    return Task::none();
                }
                self.uninstall_in_flight = true;
                let paths = self.paths.clone();
                let toast = self.show_toast(messages::TOAST_STOPPING_SERVICE.get(self.locale));
                let stop_task = Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            let _ = service_stop_at(&paths);
                        })
                        .await
                    },
                    |_| Message::FinishedAndQuit,
                );
                Task::batch([toast, stop_task])
            }
            Message::ConfirmUserUninstall => {
                if self.uninstall_in_flight {
                    return Task::none();
                }
                self.uninstall_in_flight = true;
                let toast = self.show_toast(messages::TOAST_UNINSTALLING.get(self.locale));
                let paths = self.paths.clone();
                let task = Task::perform(
                    async move {
                        tokio::task::spawn_blocking(move || {
                            let script = paths.home_dir.join(".local/share/silentinput/uninstall.sh");
                            if script.exists() {
                                let _ = Command::new("bash").arg(script).status();
                            } else {
                                perform_user_uninstall();
                            }
                        })
                        .await
                    },
                    |_| Message::FinishedAndQuit,
                );
                Task::batch([toast, task])
            }
            Message::FinishedAndQuit => {
                self.uninstall_in_flight = false;
                self.modal = None;
                self.flush_acl_if_pending();
                iced::exit()
            }
            Message::DismissToast(seq) => {
                if seq == self.toast_seq {
                    self.toast = None;
                }
                Task::none()
            }
            Message::DragWindow => window::oldest().and_then(window::drag),
            Message::MinimizeWindow => {
                window::oldest().and_then(|id| window::minimize(id, true))
            }
            Message::CloseWindow => {
                self.flush_acl_if_pending();
                window::oldest().and_then(window::close)
            }
            Message::WindowCloseRequested(id) => {
                self.flush_acl_if_pending();
                window::close(id)
            }
        }
    }

    pub(crate) fn schedule_acl_debounce(&mut self) -> Task<Message> {
        self.config_generation += 1;
        self.pending_acl_save = true;
        self.acl_save_seq = self.acl_save_seq.saturating_add(1);
        let seq = self.acl_save_seq;
        Task::perform(
            async move {
                tokio::time::sleep(Duration::from_millis(400)).await;
                seq
            },
            Message::FlushAclSave,
        )
    }

}
