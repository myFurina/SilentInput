
use iced::widget::{
    button, column, container, row, scrollable, space,
    text,
};
use iced::{Alignment, Element, Length};
use silentinput_core::acl::is_localhost_ip;
use silentinput_core::pairing::get_qr_matrix;

use crate::icons::{icon, IconKind};
use crate::messages;
use crate::style::{self};
use crate::state::*;

const GITHUB_REPO_URL: &str = "https://github.com/myFurina/SilentInput";
const GITHUB_RELEASES_URL: &str = "https://github.com/myFurina/SilentInput/releases";
const GITHUB_ISSUES_URL: &str = "https://github.com/myFurina/SilentInput/issues";

impl ControlCenterState {
    pub(super) fn view_modal(&self, modal: &ModalView) -> Element<'_, Message> {
        let locale = self.locale;
        let palette = self.active_palette();
        let primary = palette.text_primary;
        let muted = palette.text_muted;
        let warning = palette.warning;
        match modal {
            ModalView::QrPairing(qr_data) => {
                let ips_str = if qr_data.ips.is_empty() {
                    messages::SETTINGS_NO_LAN_IP.get(locale).to_string()
                } else {
                    qr_data.ips.join(", ")
                };
                let tls_line = if qr_data.tls {
                    match &qr_data.fingerprint_short {
                        Some(fp) => messages::MODAL_TLS_ON_FP.fmt1(locale, fp),
                        None => messages::MODAL_TLS_ON.get(locale).to_string(),
                    }
                } else {
                    messages::MODAL_TLS_OFF.get(locale).to_string()
                };

                let mut body = column![
                    row![
                        text(messages::MODAL_QR_TITLE.get(locale)).size(17),
                        space::horizontal(),
                        button(text(messages::HOME_NEW_KEY.get(locale)).size(12))
                            .style(style::secondary_button_style)
                            .padding([5, 10])
                            .on_press(Message::RegenerateToken),
                        button(text(messages::MODAL_CLOSE.get(locale)).size(12))
                            .style(style::primary_button_style)
                            .padding([5, 12])
                            .on_press(Message::CloseModal),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    container(build_qr_code_element(&qr_data.uri))
                        .width(Length::Fill)
                        .center_x(Length::Fill),
                    text(messages::MODAL_QR_HINT.get(locale))
                        .size(12)
                        .color(muted),
                    container(
                        column![
                            text(format!(
                                "{}: {}",
                                messages::MODAL_HOST.get(locale),
                                qr_data.name
                            ))
                            .size(12),
                            text(format!(
                                "{}: {ips_str}:{}",
                                messages::MODAL_ADDRESS.get(locale),
                                qr_data.port
                            ))
                            .font(self.mono_font)
                            .size(12),
                            text(tls_line).font(self.mono_font).size(11).color(muted),
                        ]
                        .spacing(4),
                    )
                    .style(style::subtle_box_style)
                    .padding(10)
                    .width(Length::Fill),
                ]
                .spacing(12);

                if self.config.access_control_mode == "localhost_only" {
                    body = body.push(
                        text(messages::MODAL_QR_LOCALHOST_WARN.get(locale))
                            .size(12)
                            .color(warning),
                    );
                }

                container(body)
                    .style(style::card_style)
                    .padding(18)
                    .width(Length::Fixed(390.0))
                    .into()
            }

            ModalView::Help => {
                let version_text =
                    messages::HELP_ABOUT_VERSION.fmt1(locale, &env!("CARGO_PKG_VERSION"));
                container(
                    column![
                        row![
                            text(messages::MODAL_HELP_TITLE.get(locale)).size(17),
                            space::horizontal(),
                            button(text(messages::MODAL_CLOSE.get(locale)).size(12))
                                .style(style::primary_button_style)
                                .padding([5, 12])
                                .on_press(Message::CloseModal),
                        ]
                        .align_y(Alignment::Center),
                        column![
                            icon(IconKind::BrandMark, 28.0, primary),
                            text(version_text).size(13).color(muted),
                            row![
                                button(text(messages::HELP_REPO_LABEL.get(locale)).size(12))
                                    .style(style::link_button_style)
                                    .padding([4, 8])
                                    .on_press(Message::OpenExternalUrl(GITHUB_REPO_URL)),
                                text("·").size(12).color(muted),
                                button(text(messages::HELP_RELEASES_LABEL.get(locale)).size(12))
                                    .style(style::link_button_style)
                                    .padding([4, 8])
                                    .on_press(Message::OpenExternalUrl(GITHUB_RELEASES_URL)),
                                text("·").size(12).color(muted),
                                button(text(messages::HELP_ISSUES_LABEL.get(locale)).size(12))
                                    .style(style::link_button_style)
                                    .padding([4, 8])
                                    .on_press(Message::OpenExternalUrl(GITHUB_ISSUES_URL)),
                            ]
                            .spacing(4)
                            .align_y(Alignment::Center),
                        ]
                        .spacing(6)
                        .align_x(Alignment::Center)
                        .width(Length::Fill),
                        container(
                            scrollable(
                                column![
                                    text(messages::MODAL_HELP_1_TITLE.get(locale)).size(14),
                                    text(messages::MODAL_HELP_1_BODY.get(locale))
                                        .size(12)
                                        .color(muted),

                                    space::vertical().height(6),
                                    text(messages::MODAL_HELP_2_TITLE.get(locale)).size(14),
                                    text(messages::MODAL_HELP_2_BODY.get(locale))
                                        .size(12)
                                        .color(muted),

                                    space::vertical().height(6),
                                    text(messages::MODAL_HELP_3_TITLE.get(locale)).size(14),
                                    text(messages::MODAL_HELP_3_BODY.get(locale))
                                        .size(12)
                                        .color(muted),

                                    space::vertical().height(6),
                                    text(messages::MODAL_HELP_4_TITLE.get(locale)).size(14),
                                    text(messages::MODAL_HELP_4_BODY.get(locale))
                                        .size(12)
                                        .color(muted),
                                ]
                                .spacing(6),
                            )
                            .style(style::slim_scrollable_style)
                            .height(Length::Fill),
                        )
                        .style(style::subtle_box_style)
                        .padding(12)
                        .width(Length::Fill)
                        .height(Length::Fixed(245.0)),
                    ]
                    .spacing(12),
                )
                .style(style::card_style)
                .padding(18)
                .width(Length::Fixed(460.0))
                .into()
            }

            ModalView::ResetConfigConfirm => container(
                column![
                    text(messages::MODAL_RESET_TITLE.get(locale)).size(17),
                    text(messages::MODAL_RESET_BODY.get(locale))
                        .size(13)
                        .color(muted),
                    row![
                        space::horizontal(),
                        button(text(messages::MODAL_CANCEL.get(locale)).size(13))
                            .style(style::secondary_button_style)
                            .padding([7, 14])
                            .on_press(Message::CloseModal),
                        button(text(messages::MODAL_RESET_CONFIRM.get(locale)).size(13))
                            .style(style::danger_button_style)
                            .padding([7, 14])
                            .on_press(Message::ConfirmResetConfig),
                    ]
                    .spacing(8),
                ]
                .spacing(14),
            )
            .style(style::card_style)
            .padding(18)
            .width(Length::Fixed(440.0))
            .into(),

            ModalView::DisconnectClientConfirm(client) => {
                let is_bt = client.transport == "bluetooth";
                let is_lan = client.transport != "usb"
                    && !is_bt
                    && !is_localhost_ip(&client.peer);
                let kind = match client.transport.as_str() {
                    "usb" => "USB",
                    "lan_udp" => "LAN · UDP",
                    "lan_tcp" => "LAN · TCP",
                    "bluetooth" => messages::TRANSPORT_BLUETOOTH.get(locale),
                    other => other,
                };
                let subtitle = messages::MODAL_KICK_TARGET.fmt2(locale, &client.peer, &kind);
                let desc = if is_lan {
                    messages::MODAL_KICK_DESC_LAN.get(locale)
                } else if is_bt {
                    messages::MODAL_KICK_DESC_BT.get(locale)
                } else {
                    messages::MODAL_KICK_DESC_LOCAL.get(locale)
                };

                let mut actions = column![
                    button(text(messages::MODAL_KICK_ONLY.get(locale)).size(13))
                        .style(style::secondary_button_style)
                        .padding([8, 14])
                        .width(Length::Fill)
                        .on_press(Message::ConfirmDisconnectClientOnly(client.id)),
                ]
                .spacing(8);

                if is_bt {
                    actions = actions.push(
                        button(text(messages::MODAL_KICK_BLOCK_BT.get(locale)).size(13))
                            .style(style::warning_pill_button_style)
                            .padding([8, 14])
                            .width(Length::Fill)
                            .on_press(Message::ConfirmDisconnectAndBlockBt {
                                id: client.id,
                                mac: client.peer.clone(),
                            }),
                    );
                }

                if is_lan {
                    actions = actions.push(
                        button(text(messages::MODAL_KICK_BLOCK_IP.get(locale)).size(13))
                            .style(style::warning_pill_button_style)
                            .padding([8, 14])
                            .width(Length::Fill)
                            .on_press(Message::ConfirmDisconnectAndBlockIp {
                                id: client.id,
                                ip: client.peer.clone(),
                            }),
                    );
                    actions = actions.push(
                        button(text(messages::MODAL_KICK_ROTATE.get(locale)).size(13))
                            .style(style::danger_button_style)
                            .padding([8, 14])
                            .width(Length::Fill)
                            .on_press(Message::ConfirmDisconnectAndRotateKey(client.id)),
                    );
                }

                container(
                    column![
                        row![
                            text(messages::MODAL_KICK_TITLE.get(locale)).size(17),
                            space::horizontal(),
                            button(text(messages::MODAL_CANCEL.get(locale)).size(12))
                                .style(style::secondary_button_style)
                                .padding([5, 12])
                                .on_press(Message::CloseModal),
                        ]
                        .align_y(Alignment::Center),
                        text(subtitle).font(self.mono_font).size(12),
                        text(desc).size(12).color(muted),
                        actions,
                    ]
                    .spacing(12),
                )
                .style(style::card_style)
                .padding(18)
                .width(Length::Fixed(430.0))
                .into()
            }

            ModalView::Logs(log_text) => container(
                column![
                    row![
                        text(messages::MODAL_LOGS_TITLE.get(locale)).size(16),
                        space::horizontal(),
                        button(text(messages::MODAL_REFRESH.get(locale)).size(12))
                            .style(style::secondary_button_style)
                            .padding([5, 10])
                            .on_press_maybe(if self.logs_loading {
                                None
                            } else {
                                Some(Message::RefreshLogs)
                            }),
                        button(text(messages::MODAL_CLOSE.get(locale)).size(12))
                            .style(style::primary_button_style)
                            .padding([5, 12])
                            .on_press(Message::CloseModal),
                    ]
                    .spacing(8)
                    .align_y(Alignment::Center),
                    container(
                        scrollable(
                            text(log_text.clone())
                                .font(self.mono_font)
                                .size(12),
                        )
                        .id(self.log_scroll_id.clone())
                        .style(style::slim_scrollable_style)
                        .height(Length::Fill),
                    )
                    .style(style::subtle_box_style)
                    .padding(10)
                    .width(Length::Fill)
                    .height(Length::Fixed(340.0)),
                ]
                .spacing(12),
            )
            .style(style::card_style)
            .padding(16)
            .width(Length::Fixed(480.0))
            .into(),

            ModalView::UninstallPackage(cmd_hint) => {
                let body = messages::MODAL_UNINSTALL_PKG_BODY.fmt1(locale, cmd_hint);
                container(
                    column![
                        text(messages::MODAL_UNINSTALL_PKG_TITLE.get(locale)).size(17),
                        text(body).size(13).color(muted),
                        row![
                            space::horizontal(),
                            button(text(messages::MODAL_CLOSE.get(locale)).size(13))
                                .style(style::secondary_button_style)
                                .padding([7, 14])
                                .on_press_maybe(if self.uninstall_in_flight {
                                    None
                                } else {
                                    Some(Message::CloseModal)
                                }),
                            button(text(messages::MODAL_STOP_AND_QUIT.get(locale)).size(13))
                                .style(style::primary_button_style)
                                .padding([7, 14])
                                .on_press_maybe(if self.uninstall_in_flight {
                                    None
                                } else {
                                    Some(Message::StopServiceAndQuit)
                                }),
                        ]
                        .spacing(8),
                    ]
                    .spacing(14),
                )
                .style(style::card_style)
                .padding(18)
                .width(Length::Fixed(420.0))
                .into()
            }

            ModalView::UninstallUserConfirm => container(
                column![
                    text(messages::MODAL_UNINSTALL_USER_TITLE.get(locale)).size(17),
                    text(messages::MODAL_UNINSTALL_USER_BODY.get(locale))
                        .size(13)
                        .color(muted),
                    row![
                        space::horizontal(),
                        button(text(messages::MODAL_CANCEL.get(locale)).size(13))
                            .style(style::secondary_button_style)
                            .padding([7, 14])
                            .on_press_maybe(if self.uninstall_in_flight {
                                None
                            } else {
                                Some(Message::CloseModal)
                            }),
                        button(text(messages::MODAL_UNINSTALL_CONFIRM.get(locale)).size(13))
                            .style(style::danger_button_style)
                            .padding([7, 14])
                            .on_press_maybe(if self.uninstall_in_flight {
                                None
                            } else {
                                Some(Message::ConfirmUserUninstall)
                            }),
                    ]
                    .spacing(8),
                ]
                .spacing(14),
            )
            .style(style::card_style)
            .padding(18)
            .width(Length::Fixed(400.0))
            .into(),
        }
    }
}

pub(super) fn build_qr_code_element<'a>(uri: &str) -> Element<'a, Message> {
    let Some((mods, dark_cells)) = get_qr_matrix(uri) else {
        return text("QR error").size(12).into();
    };
    let target_px = 216.0_f32;
    let module_px = (target_px / mods as f32).floor().clamp(3.0, 7.0);
    let mut rows_col = column![].spacing(0);
    for y in 0..mods {
        let mut r = row![].spacing(0);
        let mut x = 0;
        while x < mods {
            let is_dark = dark_cells[y * mods + x];
            let mut run = 1;
            while x + run < mods && dark_cells[y * mods + x + run] == is_dark {
                run += 1;
            }
            let cell_style = if is_dark {
                style::qr_dark_style
            } else {
                style::qr_light_style
            };
            r = r.push(
                container(space().width(Length::Fill).height(Length::Fill))
                    .width(Length::Fixed(run as f32 * module_px))
                    .height(Length::Fixed(module_px))
                    .style(cell_style),
            );
            x += run;
        }
        rows_col = rows_col.push(r);
    }
    container(rows_col)
        .style(style::qr_paper_style)
        .padding(14)
        .into()
}

