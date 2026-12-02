
use iced::widget::{
    button, column, container, mouse_area, row, scrollable, space,
    text, toggler,
};
use iced::{Alignment, Element, Length, Padding};
use silentinput_core::config::unix_timestamp_secs;
use silentinput_core::control::format_elapsed_duration;

use crate::icons::{icon, IconKind};
use crate::messages;
use crate::style::{self};
use crate::state::*;
use super::{icon_button_with_tooltip, modals::build_qr_code_element};

impl ControlCenterState {
    pub(crate) fn view_home(&self) -> Element<'_, Message> {
        let locale = self.locale;
        let palette = self.active_palette();
        let primary = palette.text_primary;
        let muted = palette.text_muted;

        let header = row![
            icon(IconKind::BrandMark, 24.0, primary),
            text("SilentInput").size(19),
            self.status_pill(),
            toggler(self.running)
                .on_toggle_maybe(if self.service_action_count == 0 {
                    Some(Message::ToggleService)
                } else {
                    None
                })
                .style(style::toggler_style)
                .size(22),
            space::horizontal(),
            icon_button_with_tooltip(
                IconKind::Logs,
                primary,
                messages::TOOLTIP_LOGS.get(locale),
                Message::OpenLogs,
            ),
            icon_button_with_tooltip(
                IconKind::Help,
                primary,
                messages::TOOLTIP_HELP.get(locale),
                Message::OpenHelp,
            ),
            icon_button_with_tooltip(
                IconKind::Settings,
                primary,
                messages::TOOLTIP_SETTINGS.get(locale),
                Message::OpenSettings,
            ),
        ]
        .spacing(8)
        .align_y(Alignment::Center);

        let qr_data = self.build_qr_data();
        let mut qr_card_col = column![
            build_qr_code_element(&qr_data.uri),
            text(messages::HOME_SCAN_PAIR.get(locale))
            .size(13)
            .color(muted),
            row![
                button(
                    row![
                        icon(IconKind::Eye, 15.0, primary),
                        text(if self.show_key {
                            messages::HOME_HIDE_KEY.get(locale)
                        } else {
                            messages::HOME_SHOW_KEY.get(locale)
                        })
                        .size(13),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .style(style::pill_button_style)
                .padding([9, 18])
                .on_press(Message::ToggleShowKey),
                button(
                    row![
                        icon(IconKind::Refresh, 15.0, primary),
                        text(messages::HOME_NEW_KEY.get(locale)).size(13),
                    ]
                    .spacing(7)
                    .align_y(Alignment::Center),
                )
                .style(style::pill_button_style)
                .padding([9, 18])
                .on_press(Message::RegenerateToken),
            ]
            .spacing(12)
            .align_y(Alignment::Center),
        ]
        .spacing(16)
        .align_x(Alignment::Center);

        if self.config.access_control_mode == "localhost_only" {
            qr_card_col = qr_card_col.push(
                button(
                    text(messages::HOME_LOCALHOST_BANNER.get(locale))
                    .size(12),
                )
                .style(style::warning_pill_button_style)
                .padding([6, 14])
                .on_press(Message::OpenSettings),
            );
        }

        let hero_card = container(
            container(qr_card_col)
                .width(Length::Fill)
                .center_x(Length::Fill),
        )
        .style(style::hero_card_style)
        .padding([24, 22])
        .width(Length::Fill);

        let mut home_col = column![header, hero_card].spacing(14);
        if self.show_key {
            let key_card = container(
                row![
                    text(self.config.auth_token.as_str())
                        .font(self.mono_font)
                        .size(12)
                        .color(primary)
                        .wrapping(text::Wrapping::Glyph)
                        .width(Length::Fill),
                    button(
                        row![
                            icon(IconKind::Copy, 14.0, primary),
                            text(messages::HOME_COPY.get(locale)).size(12),
                        ]
                        .spacing(5)
                        .align_y(Alignment::Center),
                    )
                    .style(style::pill_button_style)
                    .padding([7, 14])
                    .on_press(Message::CopyToken),
                ]
                .spacing(12)
                .align_y(Alignment::Center),
            )
            .style(style::card_style)
            .padding([12, 16])
            .width(Length::Fill);
            home_col = home_col.push(key_card);
        }

        if self.running && !self.active_clients.is_empty() {
            let now = unix_timestamp_secs();
            let title = messages::HOME_ACTIVE_CONNECTIONS.fmt1(locale, &self.active_clients.len());
            let mut conn_header = row![
                text(title).size(12).color(muted),
                space::horizontal(),
            ]
            .align_y(Alignment::Center);
            if self.active_clients.len() > 1 {
                conn_header = conn_header.push(
                    button(text(messages::HOME_DISCONNECT_ALL.get(locale)).size(11))
                        .style(style::danger_button_style)
                        .padding([4, 10])
                        .on_press(Message::DisconnectAllClients),
                );
            }

            let mut conn_rows = column![conn_header].spacing(10);
            for client in &self.active_clients {
                let kind = match client.transport.as_str() {
                    "usb" => "USB",
                    "lan_udp" => "LAN · UDP",
                    "lan_tcp" => "LAN · TCP",
                    "bluetooth" => messages::TRANSPORT_BLUETOOTH.get(locale),
                    other => other,
                };
                let secs = (now - client.connected_at).max(0.0) as u64;
                let dur = format_elapsed_duration(secs, locale);
                let auth_tag = if client.authenticated {
                    messages::AUTH_VERIFIED.get(locale)
                } else {
                    messages::AUTH_PENDING.get(locale)
                };
                let sub = format!("{kind} · {auth_tag} · {dur}");

                conn_rows = conn_rows.push(
                    row![
                        column![
                            text(client.peer.as_str())
                                .font(self.mono_font)
                                .size(13)
                                .color(primary),
                            text(sub).size(11).color(muted),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        button(text(messages::HOME_KICK.get(locale)).size(12))
                            .style(style::danger_button_style)
                            .padding([6, 12])
                            .on_press(Message::OpenDisconnectClientModal(client.clone())),
                    ]
                    .spacing(10)
                    .align_y(Alignment::Center),
                );
            }

            let conn_card = container(conn_rows)
                .style(style::card_style)
                .padding([14, 16])
                .width(Length::Fill);
            home_col = home_col.push(conn_card);
        }

        let total_blocked = self.blocked_ips.len() + self.blocked_bt_devices.len();
        if self.running && total_blocked > 0 {
            let title = messages::HOME_BLOCKED_DEVICES.fmt1(locale, &total_blocked);
            let mut blk_header = row![
                text(title).size(12).color(muted),
                space::horizontal(),
            ]
            .align_y(Alignment::Center);
            if total_blocked > 1 {
                blk_header = blk_header.push(
                    button(text(messages::HOME_UNBLOCK_ALL.get(locale)).size(11))
                        .style(style::pill_button_style)
                        .padding([4, 10])
                        .on_press(Message::UnblockAllBlocked),
                );
            }
            let mut blk_rows = column![blk_header].spacing(10);
            for ip in &self.blocked_ips {
                blk_rows = blk_rows.push(
                    row![
                        column![
                            text(ip.as_str())
                                .font(self.mono_font)
                                .size(13)
                                .color(primary),
                            text(messages::HOME_TAG_LAN_TEMP.get(locale))
                                .size(11)
                                .color(muted),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        button(text(messages::HOME_PERMANENT_BLOCK.get(locale)).size(12))
                            .style(style::danger_button_style)
                            .padding([6, 10])
                            .on_press(Message::PromoteBlockedIpToPermanent(ip.clone())),
                        button(text(messages::HOME_UNBLOCK.get(locale)).size(12))
                            .style(style::pill_button_style)
                            .padding([6, 10])
                            .on_press(Message::UnblockIp(ip.clone())),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                );
            }
            for mac in &self.blocked_bt_devices {
                blk_rows = blk_rows.push(
                    row![
                        column![
                            text(mac.as_str())
                                .font(self.mono_font)
                                .size(13)
                                .color(primary),
                            text(messages::HOME_TAG_BT_TEMP.get(locale))
                                .size(11)
                                .color(muted),
                        ]
                        .spacing(2)
                        .width(Length::Fill),
                        button(text(messages::HOME_PERMANENT_BLOCK.get(locale)).size(12))
                            .style(style::danger_button_style)
                            .padding([6, 10])
                            .on_press(Message::PromoteBlockedBtToPermanent(mac.clone())),
                        button(text(messages::HOME_UNBLOCK.get(locale)).size(12))
                            .style(style::pill_button_style)
                            .padding([6, 10])
                            .on_press(Message::UnblockBtDevice(mac.clone())),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                );
            }
            let blk_card = container(blk_rows)
                .style(style::card_style)
                .padding([14, 16])
                .width(Length::Fill);
            home_col = home_col.push(blk_card);
        }

        container(
            scrollable(
                home_col.padding(Padding {
                    top: 4.0,
                    right: 22.0,
                    bottom: 18.0,
                    left: 22.0,
                }),
            )
            .style(style::slim_scrollable_style)
            .height(Length::Fill),
        )
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
    }

    pub(crate) fn view_titlebar(&self) -> Element<'_, Message> {
        let muted = self.active_palette().text_muted;
        let drag_region = mouse_area(
            container(space().width(Length::Fill).height(Length::Fixed(30.0)))
                .width(Length::Fill),
        )
        .on_press(Message::DragWindow);

        container(
            row![
                drag_region,
                button(icon(IconKind::Minimize, 15.0, muted))
                    .style(style::window_control_button_style(false))
                    .padding([5, 8])
                    .on_press(Message::MinimizeWindow),
                button(icon(IconKind::Close, 15.0, muted))
                    .style(style::window_control_button_style(true))
                    .padding([5, 8])
                    .on_press(Message::CloseWindow),
            ]
            .spacing(4)
            .align_y(Alignment::Center),
        )
        .padding(Padding {
            top: 6.0,
            right: 10.0,
            bottom: 0.0,
            left: 10.0,
        })
        .width(Length::Fill)
        .into()
    }

}
