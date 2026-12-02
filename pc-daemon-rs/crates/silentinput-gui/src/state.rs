use std::time::Duration;

use iced::keyboard;
use iced::theme::Mode;
use iced::widget::Id;
use iced::{window, Font, Subscription, Theme};
use silentinput_core::certs::format_short_fingerprint;
use silentinput_core::config::SilentInputConfig;
use silentinput_core::control::ActiveClientInfo;
use silentinput_core::i18n::Locale;
use silentinput_core::pairing::{build_pairing_payload_at, build_pairing_uri};
use silentinput_core::paths::SilentInputPaths;

use crate::i18n::PickOption;
use crate::messages;
use crate::style::{self, DarkThemePreset, GuiPalette, LightThemePreset};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) struct ProbeOptions {
    pub(crate) include_autostart: bool,
}

#[derive(Debug, Clone)]
pub(crate) struct ProbeSnapshot {
    pub(crate) gen_before: u64,
    pub(crate) service_gen_before: u64,
    pub(crate) autostart_gen_before: u64,
    pub(crate) config: SilentInputConfig,
    pub(crate) running: bool,
    pub(crate) pid: i32,
    pub(crate) autostart: Option<bool>,
    pub(crate) usb_devices: Vec<String>,
    pub(crate) host_ips: Vec<String>,
    pub(crate) active_clients: Vec<ActiveClientInfo>,
    pub(crate) blocked_ips: Vec<String>,
    pub(crate) blocked_bt_devices: Vec<String>,
}

#[derive(Debug, Clone)]
pub(crate) struct QrPairingData {
    pub(crate) name: String,
    pub(crate) ips: Vec<String>,
    pub(crate) port: u16,
    pub(crate) tls: bool,
    pub(crate) fingerprint_short: Option<String>,
    pub(crate) uri: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub(crate) enum ActivePage {
    #[default]
    Home,
    Settings,
    AdvancedSettings,
}

#[derive(Debug, Clone)]
pub(crate) enum ModalView {
    QrPairing(QrPairingData),
    Help,
    ResetConfigConfirm,
    DisconnectClientConfirm(ActiveClientInfo),
    Logs(String),
    UninstallPackage(String),
    UninstallUserConfirm,
}

#[derive(Debug, Clone)]
pub(crate) enum Message {
    BootProbe,
    TickProbe,
    ProbeCompleted(Box<ProbeSnapshot>),
    ProbeFailed,
    WindowFocused,
    WindowUnfocused,
    OpenHome,
    OpenSettings,
    OpenAdvancedSettings,
    ToggleService(bool),
    ServiceActionFinished(bool, String),
    ToggleAutostart(bool),
    AutostartActionFinished(bool, String),
    ToggleShowKey,
    CopyToken,
    RegenerateToken,
    #[cfg_attr(not(test), allow(dead_code))]
    OpenQrPairing,
    ExpireModeSelected(PickOption),
    ToggleUsbNoAuth(bool),
    ToggleRestoreClipboard(bool),
    ToggleAllowClipboardRead(bool),
    ToggleUdpMouse(bool),
    ToggleTls(bool),
    OpenDisconnectClientModal(ActiveClientInfo),
    ConfirmDisconnectClientOnly(u64),
    ConfirmDisconnectAndBlockIp { id: u64, ip: String },
    ConfirmDisconnectAndBlockBt { id: u64, mac: String },
    ConfirmDisconnectAndRotateKey(u64),
    DisconnectAllClients,
    PromoteBlockedIpToPermanent(String),
    PromoteBlockedBtToPermanent(String),
    ClearBlacklist,
    RemovePermanentBlockedBtDevice(String),
    ClearPermanentBlockedBtDevices,
    UnblockIp(String),
    UnblockBtDevice(String),
    UnblockAllBlocked,
    CopyIp(String),
    OpenExternalUrl(&'static str),
    AclModeSelected(PickOption),
    WhitelistChanged(String),
    BlacklistChanged(String),
    FlushAclSave(u64),
    LanguageSelected(PickOption),
    ThemeSelected(PickOption),
    LightThemePresetSelected(PickOption),
    DarkThemePresetSelected(PickOption),
    SystemThemeChanged(Mode),
    RestartService,
    RestartActionFinished,
    OpenHelp,
    OpenResetConfig,
    ConfirmResetConfig,
    OpenLogs,
    RefreshLogs,
    LogsLoaded(u64, String),
    CloseModal,
    OpenUninstall,
    StopServiceAndQuit,
    ConfirmUserUninstall,
    FinishedAndQuit,
    DismissToast(u64),
    DragWindow,
    MinimizeWindow,
    CloseWindow,
    WindowCloseRequested(window::Id),
}

pub(crate) struct ControlCenterState {
    pub(crate) paths: SilentInputPaths,
    pub(crate) config: SilentInputConfig,
    pub(crate) locale: Locale,
    pub(crate) system_dark: bool,
    pub(crate) window_focused: bool,
    pub(crate) mono_font: Font,
    pub(crate) page: ActivePage,
    pub(crate) show_key: bool,
    pub(crate) running: bool,
    pub(crate) pid: i32,
    pub(crate) autostart: bool,
    pub(crate) usb_devices: Vec<String>,
    pub(crate) host_ips: Vec<String>,
    pub(crate) active_clients: Vec<ActiveClientInfo>,
    pub(crate) blocked_ips: Vec<String>,
    pub(crate) blocked_bt_devices: Vec<String>,
    pub(crate) whitelist_input: String,
    pub(crate) blacklist_input: String,
    pub(crate) config_generation: u64,
    pub(crate) pending_acl_save: bool,
    pub(crate) acl_save_seq: u64,
    pub(crate) service_action_count: u32,
    pub(crate) autostart_action_count: u32,
    pub(crate) service_gen: u64,
    pub(crate) autostart_gen: u64,
    pub(crate) probe_in_flight: bool,
    pub(crate) queued_probe: Option<ProbeOptions>,
    pub(crate) toast: Option<String>,
    pub(crate) toast_seq: u64,
    pub(crate) modal: Option<ModalView>,
    pub(crate) log_scroll_id: Id,
    pub(crate) logs_seq: u64,
    pub(crate) logs_loading: bool,
    pub(crate) uninstall_in_flight: bool,
}

impl ControlCenterState {
    pub(crate) fn is_dark(&self) -> bool {
        match self.config.gui_theme.as_str() {
            "dark" => true,
            "light" => false,
            _ => self.system_dark,
        }
    }

    pub(crate) fn light_preset(&self) -> LightThemePreset {
        LightThemePreset::from_key(&self.config.gui_light_theme_preset)
    }

    pub(crate) fn dark_preset(&self) -> DarkThemePreset {
        DarkThemePreset::from_key(&self.config.gui_dark_theme_preset)
    }

    pub(crate) fn active_palette(&self) -> GuiPalette {
        if self.is_dark() {
            style::dark_palette(self.dark_preset())
        } else {
            style::light_palette(self.light_preset())
        }
    }

    pub(crate) fn build_qr_data(&self) -> QrPairingData {
        let payload = build_pairing_payload_at(&self.paths, &self.config);
        let uri = build_pairing_uri(&payload);
        let fingerprint_short = payload
            .fingerprint
            .as_deref()
            .map(format_short_fingerprint);
        QrPairingData {
            name: payload.name,
            ips: payload.ips,
            port: payload.port,
            tls: payload.tls,
            fingerprint_short,
            uri,
        }
    }

}

impl ControlCenterState {
    pub(crate) fn title(&self) -> String {
        // Keep Wayland/X11 CSD window title ASCII so sctk-adwaita's Latin-only renderer never draws tofu.
        "SilentInput Control Center".to_string()
    }

    #[cfg_attr(not(test), allow(dead_code))]
    pub(crate) fn header_title(&self) -> &'static str {
        messages::HEADER_TITLE.get(self.locale)
    }

    pub(crate) fn theme(&self) -> Theme {
        style::build_theme(self.is_dark(), self.light_preset(), self.dark_preset())
    }

    pub(crate) fn subscription(&self) -> Subscription<Message> {
        let probe_interval = if self.window_focused {
            Duration::from_secs(3)
        } else {
            Duration::from_secs(15)
        };

        let esc_sub = if !self.uninstall_in_flight && self.modal.is_some() {
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                } => Some(Message::CloseModal),
                _ => None,
            })
        } else if !self.uninstall_in_flight && self.page == ActivePage::AdvancedSettings {
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                } => Some(Message::OpenSettings),
                _ => None,
            })
        } else if !self.uninstall_in_flight && self.page == ActivePage::Settings {
            keyboard::listen().filter_map(|event| match event {
                keyboard::Event::KeyPressed {
                    key: keyboard::Key::Named(keyboard::key::Named::Escape),
                    ..
                } => Some(Message::OpenHome),
                _ => None,
            })
        } else {
            Subscription::none()
        };

        Subscription::batch([
            iced::time::every(probe_interval).map(|_| Message::TickProbe),
            iced::system::theme_changes().map(Message::SystemThemeChanged),
            window::events().filter_map(|(_id, event)| match event {
                window::Event::Focused => Some(Message::WindowFocused),
                window::Event::Unfocused => Some(Message::WindowUnfocused),
                _ => None,
            }),
            window::close_requests().map(Message::WindowCloseRequested),
            esc_sub,
        ])
    }

}
