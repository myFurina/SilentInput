use iced::widget::{
    button, column, container, pick_list, row, scrollable, space, text, text_input, toggler,
    tooltip,
};
use iced::{Alignment, Element, Length, Padding};
use silentinput_core::acl::find_invalid_ip_patterns;
use silentinput_core::config::get_token_remaining_text;
use silentinput_core::i18n::LanguagePreference;

use crate::clip_guard::clip_text_guard;
use crate::helpers::parse_ip_list;
use crate::i18n::{
    acl_mode_options, dark_theme_preset_options, expire_options, find_option, language_options,
    light_theme_preset_options, theme_options,
};
use crate::icons::{icon, IconKind};
use crate::messages;
use crate::state::*;
use crate::style::{self};

use super::{
    card_shell, icon_button_with_tooltip, row_divider, section_card, setting_row,
    theme_swatch_dots,
};

const PICK_LIST_WIDTH: f32 = 152.0;

impl ControlCenterState {
    pub(crate) fn view_settings(&self) -> Element<'_, Message> {
        let locale = self.locale;
        let is_dark = self.is_dark();
        let palette = self.active_palette();
        let primary = palette.text_primary;
        let accent = palette.accent;
        let muted = palette.text_muted;
        let warning = palette.warning;

        let acl_opts = acl_mode_options(locale);
        let lang_opts = language_options(locale);
        let theme_opts = theme_options(locale);

        let header = row![
            icon_button_with_tooltip(
                IconKind::Back,
                primary,
                messages::TOOLTIP_BACK.get(locale),
                Message::OpenHome,
            ),
            text(messages::SETTINGS_TITLE.get(locale)).size(19),
            space::horizontal(),
            self.status_pill(),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        // Group 1: Connection & Access
        let selected_acl = find_option(&acl_opts, &self.config.access_control_mode);
        let mut access_col = column![setting_row(
            messages::SETTINGS_ACCESS_MODE.get(locale),
            clip_text_guard(
                pick_list(acl_opts, selected_acl, Message::AclModeSelected)
                    .width(Length::Fixed(PICK_LIST_WIDTH))
                    .style(style::pick_list_style)
                    .menu_style(style::pick_list_menu_style)
                    .text_size(13)
                    .padding([7, 12]),
            ),
        )]
        .spacing(10);

        if self.config.access_control_mode == "whitelist" {
            let invalid = find_invalid_ip_patterns(&parse_ip_list(&self.whitelist_input));
            let mut wl_col = column![
                text(messages::SETTINGS_WHITELIST_LABEL.get(locale))
                    .size(12)
                    .color(muted),
                text_input("127.0.0.1, 192.168.*, 172.16.0.0/12", &self.whitelist_input)
                    .on_input(Message::WhitelistChanged)
                    .style(style::input_style)
                    .font(self.mono_font)
                    .padding([8, 12])
                    .size(13),
            ]
            .spacing(6);

            if !invalid.is_empty() {
                let err_items = invalid
                    .iter()
                    .map(|(p, _)| format!("\"{p}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                wl_col = wl_col.push(
                    text(messages::SETTINGS_INVALID_SUBNET.fmt1(locale, &err_items))
                        .size(12)
                        .color(warning),
                );
            }
            access_col = access_col.push(wl_col);
        }

        if self.config.access_control_mode == "blacklist"
            || !self.config.blacklist.is_empty()
            || !self.blacklist_input.trim().is_empty()
        {
            let invalid = find_invalid_ip_patterns(&parse_ip_list(&self.blacklist_input));
            let bl_label = if self.config.access_control_mode == "blacklist" {
                messages::SETTINGS_BLACKLIST_LABEL.get(locale)
            } else {
                messages::SETTINGS_PERMANENT_BLACKLIST_LABEL.get(locale)
            };
            let mut bl_header = row![text(bl_label).size(12).color(muted), space::horizontal()]
                .align_y(Alignment::Center);
            if !self.blacklist_input.trim().is_empty() {
                bl_header = bl_header.push(
                    button(text(messages::SETTINGS_CLEAR.get(locale)).size(11))
                        .style(style::pill_button_style)
                        .padding([3, 9])
                        .on_press(Message::ClearBlacklist),
                );
            }
            let mut bl_col = column![
                bl_header,
                text_input("192.168.1.50", &self.blacklist_input)
                    .on_input(Message::BlacklistChanged)
                    .style(style::input_style)
                    .font(self.mono_font)
                    .padding([8, 12])
                    .size(13),
            ]
            .spacing(6);

            if !invalid.is_empty() {
                let err_items = invalid
                    .iter()
                    .map(|(p, _)| format!("\"{p}\""))
                    .collect::<Vec<_>>()
                    .join(", ");
                bl_col = bl_col.push(
                    text(messages::SETTINGS_INVALID_SUBNET.fmt1(locale, &err_items))
                        .size(12)
                        .color(warning),
                );
            }
            access_col = access_col.push(bl_col);
        }

        if !self.config.blocked_bluetooth_devices.is_empty() {
            let bt_header = row![
                text(messages::SETTINGS_PERMANENT_BT_BLOCKLIST.get(locale))
                    .size(12)
                    .color(muted),
                space::horizontal(),
                button(text(messages::SETTINGS_CLEAR.get(locale)).size(11))
                    .style(style::pill_button_style)
                    .padding([3, 9])
                    .on_press(Message::ClearPermanentBlockedBtDevices),
            ]
            .align_y(Alignment::Center);

            let mut mac_rows = column![].spacing(6);
            for pair in self.config.blocked_bluetooth_devices.chunks(2) {
                let mut r = row![].spacing(8);
                for mac in pair {
                    r = r.push(
                        button(
                            row![
                                text(mac.clone()).font(self.mono_font).size(12),
                                icon(IconKind::Close, 12.0, muted),
                            ]
                            .spacing(6)
                            .align_y(Alignment::Center),
                        )
                        .style(style::pill_button_style)
                        .padding([5, 10])
                        .on_press(Message::RemovePermanentBlockedBtDevice(mac.clone())),
                    );
                }
                mac_rows = mac_rows.push(r);
            }
            access_col = access_col.push(column![bt_header, mac_rows].spacing(6));
        }

        access_col = access_col.push(row_divider());
        access_col = access_col.push(setting_row(
            messages::SETTINGS_START_AT_LOGIN.get(locale),
            toggler(self.autostart)
                .on_toggle_maybe(if self.autostart_action_count == 0 {
                    Some(Message::ToggleAutostart)
                } else {
                    None
                })
                .style(style::toggler_style)
                .size(22),
        ));

        let access_card = section_card(
            messages::SETTINGS_SECTION_ACCESS.get(locale),
            muted,
            access_col,
        );

        // Group 2: Interface & Theme
        let normalized_lang_pref = LanguagePreference::from_config_str(&self.config.gui_language);
        let selected_lang = find_option(&lang_opts, normalized_lang_pref.as_str());
        let (preset_label, preset_picker): (&'static str, Element<'_, Message>) = if is_dark {
            let dark_opts = dark_theme_preset_options();
            let selected_dark = find_option(&dark_opts, self.dark_preset().key());
            (
                messages::SETTINGS_DARK_PRESET.get(locale),
                clip_text_guard(
                    pick_list(dark_opts, selected_dark, Message::DarkThemePresetSelected)
                        .width(Length::Fixed(PICK_LIST_WIDTH))
                        .style(style::pick_list_style)
                        .menu_style(style::pick_list_menu_style)
                        .text_size(13)
                        .padding([7, 12]),
                ),
            )
        } else {
            let light_opts = light_theme_preset_options();
            let selected_light = find_option(&light_opts, self.light_preset().key());
            (
                messages::SETTINGS_LIGHT_PRESET.get(locale),
                clip_text_guard(
                    pick_list(light_opts, selected_light, Message::LightThemePresetSelected)
                        .width(Length::Fixed(PICK_LIST_WIDTH))
                        .style(style::pick_list_style)
                        .menu_style(style::pick_list_menu_style)
                        .text_size(13)
                        .padding([7, 12]),
                ),
            )
        };

        let active_theme_key = match self.config.gui_theme.as_str() {
            "light" | "dark" => self.config.gui_theme.as_str(),
            _ => "system",
        };
        let theme_segments: [(&str, IconKind); 3] = [
            ("system", IconKind::ThemeSystem),
            ("light", IconKind::ThemeLight),
            ("dark", IconKind::ThemeDark),
        ];
        let mut seg_row = row![].spacing(2);
        for (key, kind) in theme_segments {
            let selected = active_theme_key == key;
            let opt = find_option(&theme_opts, key);
            let label = opt.as_ref().map(|o| o.label).unwrap_or(key);
            let seg_btn = button(
                container(icon(kind, 15.0, if selected { accent } else { muted }))
                    .width(Length::Fixed(24.0))
                    .height(Length::Fixed(20.0))
                    .center_x(Length::Fixed(24.0))
                    .center_y(Length::Fixed(20.0)),
            )
            .style(style::segmented_item_style(selected))
            .padding([3, 6])
            .on_press_maybe(opt.map(Message::ThemeSelected));

            seg_row = seg_row.push(
                tooltip(seg_btn, text(label).size(12), tooltip::Position::Top)
                    .style(style::tooltip_style)
                    .gap(6.0)
                    .padding(6.0),
            );
        }
        let theme_segmented = container(seg_row)
            .style(style::segmented_track_style)
            .padding(2);

        let swatch_dots = theme_swatch_dots(palette);
        let appearance_card = section_card(
            messages::SETTINGS_SECTION_INTERFACE.get(locale),
            muted,
            column![
                setting_row(
                    messages::SETTINGS_LANGUAGE.get(locale),
                    clip_text_guard(
                        pick_list(lang_opts, selected_lang, Message::LanguageSelected)
                            .width(Length::Fixed(PICK_LIST_WIDTH))
                            .style(style::pick_list_style)
                            .menu_style(style::pick_list_menu_style)
                            .text_size(13)
                            .padding([7, 12]),
                    ),
                ),
                row_divider(),
                setting_row(messages::SETTINGS_THEME.get(locale), theme_segmented),
                row_divider(),
                setting_row(
                    preset_label,
                    row![swatch_dots, preset_picker]
                        .spacing(8)
                        .align_y(Alignment::Center),
                ),
            ]
            .spacing(10),
        );

        // Group 3: Clean single-row navigation to More Settings (no subtitle)
        let more_entry_card = card_shell(
            button(
                row![
                    text(messages::SETTINGS_MORE_TITLE.get(locale)).size(14),
                    space::horizontal(),
                    icon(IconKind::ChevronRight, 14.0, muted),
                ]
                .align_y(Alignment::Center)
                .width(Length::Fill),
            )
            .style(style::ghost_row_button_style)
            .padding([4, 2])
            .width(Length::Fill)
            .on_press(Message::OpenAdvancedSettings),
        );

        let body = scrollable(
            column![access_card, appearance_card, more_entry_card]
                .spacing(14)
                .padding(Padding {
                    top: 4.0,
                    right: 22.0,
                    bottom: 22.0,
                    left: 22.0,
                }),
        )
        .style(style::slim_scrollable_style)
        .height(Length::Fill);

        container(
            column![
                container(header).padding(Padding {
                    top: 4.0,
                    right: 22.0,
                    bottom: 0.0,
                    left: 22.0,
                }),
                body,
            ]
            .spacing(14),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    pub(crate) fn view_advanced_settings(&self) -> Element<'_, Message> {
        let locale = self.locale;
        let palette = self.active_palette();
        let primary = palette.text_primary;
        let muted = palette.text_muted;
        let success = palette.success;
        let exp_opts = expire_options(locale);

        let header = row![
            icon_button_with_tooltip(
                IconKind::Back,
                primary,
                messages::TOOLTIP_BACK.get(locale),
                Message::OpenSettings,
            ),
            text(messages::SETTINGS_MORE_TITLE.get(locale)).size(19),
            space::horizontal(),
            self.status_pill(),
        ]
        .spacing(10)
        .align_y(Alignment::Center);

        // Group 1: Security & Transport
        let selected_expire = find_option(&exp_opts, &self.config.token_expire_mode);
        let mut exp_block = column![setting_row(
            messages::SETTINGS_KEY_EXPIRATION.get(locale),
            clip_text_guard(
                pick_list(exp_opts, selected_expire, Message::ExpireModeSelected)
                    .width(Length::Fixed(PICK_LIST_WIDTH))
                    .style(style::pick_list_style)
                    .menu_style(style::pick_list_menu_style)
                    .text_size(13)
                    .padding([7, 12]),
            ),
        )]
        .spacing(3);
        if let Some(remaining) = get_token_remaining_text(&self.config, locale) {
            exp_block = exp_block.push(text(remaining).size(12).color(muted));
        }

        let security_card = section_card(
            messages::SETTINGS_SECTION_SECURITY.get(locale),
            muted,
            column![
                exp_block,
                row_divider(),
                setting_row(
                    messages::SETTINGS_TLS_WSS.get(locale),
                    toggler(self.config.enable_tls)
                        .on_toggle_maybe(if self.service_action_count == 0 {
                            Some(Message::ToggleTls)
                        } else {
                            None
                        })
                        .style(style::toggler_style)
                        .size(22),
                ),
                row_divider(),
                row![
                    column![
                        text(messages::SETTINGS_UDP_MOUSE.get(locale)).size(14),
                        text(messages::SETTINGS_UDP_MOUSE_SUB.get(locale))
                            .size(12)
                            .color(muted),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    toggler(self.config.enable_udp_mouse)
                        .on_toggle_maybe(if self.service_action_count == 0 {
                            Some(Message::ToggleUdpMouse)
                        } else {
                            None
                        })
                        .style(style::toggler_style)
                        .size(22),
                ]
                .align_y(Alignment::Center),
            ]
            .spacing(10),
        );

        // Group 2: Clipboard & USB
        let usb_sub = if self.usb_devices.is_empty() {
            messages::SETTINGS_NO_USB.get(locale).to_string()
        } else {
            messages::SETTINGS_USB_CONNECTED.fmt1(locale, &self.usb_devices.join(", "))
        };
        let usb_color = if self.usb_devices.is_empty() {
            muted
        } else {
            success
        };

        let clipboard_usb_card = section_card(
            messages::SETTINGS_SECTION_CLIPBOARD_USB.get(locale),
            muted,
            column![
                row![
                    column![
                        text(messages::SETTINGS_USB_DIRECT.get(locale)).size(14),
                        text(usb_sub).size(12).color(usb_color),
                    ]
                    .spacing(2)
                    .width(Length::Fill),
                    toggler(self.config.allow_usb_unauthenticated)
                        .on_toggle(Message::ToggleUsbNoAuth)
                        .style(style::toggler_style)
                        .size(22),
                ]
                .align_y(Alignment::Center),
                row_divider(),
                setting_row(
                    messages::SETTINGS_RESTORE_CLIPBOARD.get(locale),
                    toggler(self.config.restore_clipboard)
                        .on_toggle(Message::ToggleRestoreClipboard)
                        .style(style::toggler_style)
                        .size(22),
                ),
                row_divider(),
                setting_row(
                    messages::SETTINGS_ALLOW_CLIPBOARD_READ.get(locale),
                    toggler(self.config.allow_clipboard_read)
                        .on_toggle(Message::ToggleAllowClipboardRead)
                        .style(style::toggler_style)
                        .size(22),
                ),
            ]
            .spacing(10),
        );

        // Group 3: Network & Maintenance
        let mut ip_section = column![
            text(messages::SETTINGS_HOST_IPS.get(locale))
                .size(12)
                .color(muted),
        ]
        .spacing(6);

        if self.host_ips.is_empty() {
            ip_section = ip_section.push(
                text(messages::SETTINGS_NO_LAN_IP.get(locale))
                    .size(12)
                    .color(muted),
            );
        } else {
            let mut rows = column![].spacing(6);
            for pair in self.host_ips.chunks(2) {
                let mut r = row![].spacing(8);
                for ip in pair {
                    r = r.push(
                        button(text(ip.clone()).font(self.mono_font).size(12))
                            .style(style::pill_button_style)
                            .padding([6, 12])
                            .on_press(Message::CopyIp(ip.clone())),
                    );
                }
                rows = rows.push(r);
            }
            ip_section = ip_section.push(rows);
        }

        let actions_row = row![
            button(text(messages::SETTINGS_RESTART.get(locale)).size(12))
                .style(style::pill_button_style)
                .padding([7, 13])
                .on_press_maybe(if self.service_action_count == 0 {
                    Some(Message::RestartService)
                } else {
                    None
                }),
            button(text(messages::SETTINGS_RESET.get(locale)).size(12))
                .style(style::pill_button_style)
                .padding([7, 13])
                .on_press_maybe(if self.service_action_count == 0 {
                    Some(Message::OpenResetConfig)
                } else {
                    None
                }),
            space::horizontal(),
            button(text(messages::SETTINGS_UNINSTALL.get(locale)).size(12))
                .style(style::danger_button_style)
                .padding([7, 14])
                .on_press(Message::OpenUninstall),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let maintenance_card = section_card(
            messages::SETTINGS_SECTION_NETWORK_MAINT.get(locale),
            muted,
            column![ip_section, row_divider(), actions_row].spacing(10),
        );

        let body = scrollable(
            column![security_card, clipboard_usb_card, maintenance_card]
                .spacing(14)
                .padding(Padding {
                    top: 4.0,
                    right: 22.0,
                    bottom: 22.0,
                    left: 22.0,
                }),
        )
        .style(style::slim_scrollable_style)
        .height(Length::Fill);

        container(
            column![
                container(header).padding(Padding {
                    top: 4.0,
                    right: 22.0,
                    bottom: 0.0,
                    left: 22.0,
                }),
                body,
            ]
            .spacing(14),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }
}
