mod home;
mod modals;
mod settings;


use iced::widget::{
    button, column, container, opaque, row, space, text, tooltip, Stack,
};
use iced::{Alignment, Element, Length, Padding};

use crate::icons::{icon, status_dot, IconKind};
use crate::messages;
use crate::style::{self, GuiPalette};
use crate::state::*;

impl ControlCenterState {
    pub(crate) fn status_pill(&self) -> Element<'_, Message> {
        let locale = self.locale;
        let palette = self.active_palette();
        let dot_color = if self.running {
            palette.success
        } else {
            palette.text_muted
        };
        let label = if self.running {
            messages::STATUS_RUNNING.get(locale)
        } else {
            messages::STATUS_STOPPED.get(locale)
        };

        container(
            row![status_dot(7.0, dot_color), text(label).size(12)]
                .spacing(6)
                .align_y(Alignment::Center),
        )
        .style(style::status_pill_style(self.running))
        .padding([4, 10])
        .into()
    }


    pub(crate) fn view(&self) -> Element<'_, Message> {

        let page_view = match self.page {
            ActivePage::Home => self.view_home(),
            ActivePage::Settings => self.view_settings(),
            ActivePage::AdvancedSettings => self.view_advanced_settings(),
        };

        let base_col = column![
            self.view_titlebar(),
            container(page_view).height(Length::Fill),
        ]
        .height(Length::Fill);

        let base: Element<'_, Message> = container(base_col)
            .style(style::window_frame_style)
            .width(Length::Fill)
            .height(Length::Fill)
            .into();

        if self.modal.is_none() && self.toast.is_none() {
            return base;
        }

        let mut layers = Stack::new().push(base);

        if let Some(modal) = &self.modal {
            let dialog: Element<'_, Message> = self.view_modal(modal);

            let backdrop = opaque(
                container(
                    container(dialog)
                        .width(Length::Fill)
                        .height(Length::Fill)
                        .center_x(Length::Fill)
                        .center_y(Length::Fill),
                )
                .style(style::modal_backdrop_style)
                .width(Length::Fill)
                .height(Length::Fill),
            );

            layers = layers.push(backdrop);
        }

        if let Some(toast_msg) = &self.toast {
            let toast_layer = container(
                container(text(toast_msg.clone()).size(13))
                    .style(style::toast_style)
                    .padding([8, 16]),
            )
            .width(Length::Fill)
            .height(Length::Fill)
            .align_x(Alignment::Center)
            .align_y(Alignment::End)
            .padding(Padding {
                top: 0.0,
                right: 16.0,
                bottom: 14.0,
                left: 16.0,
            });
            layers = layers.push(toast_layer);
        }

        layers.into()
    }
}

pub(crate) fn circle_icon_button<'a>(
    kind: IconKind,
    color: iced::Color,
    msg: Message,
) -> Element<'a, Message> {
    button(icon(kind, 16.0, color))
        .style(style::pill_button_style)
        .padding(9)
        .on_press(msg)
        .into()
}

pub(crate) fn icon_button_with_tooltip<'a>(
    kind: IconKind,
    color: iced::Color,
    tip: &'a str,
    msg: Message,
) -> Element<'a, Message> {
    tooltip(
        circle_icon_button(kind, color, msg),
        text(tip).size(12),
        tooltip::Position::Bottom,
    )
    .style(style::tooltip_style)
    .gap(6.0)
    .padding(6.0)
    .into()
}

pub(crate) fn setting_row<'a>(
    label: &'a str,
    control: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    row![
        text(label).size(14).width(Length::Fill),
        control.into(),
    ]
    .align_y(Alignment::Center)
    .into()
}

pub(crate) fn section_header<'a>(title: &'a str, muted: iced::Color) -> Element<'a, Message> {
    container(text(title).size(12).color(muted))
        .padding(Padding {
            top: 0.0,
            right: 4.0,
            bottom: 6.0,
            left: 4.0,
        })
        .into()
}

pub(crate) fn card_shell<'a>(body: impl Into<Element<'a, Message>>) -> Element<'a, Message> {
    container(body)
        .style(style::card_style)
        .padding([12, 16])
        .width(Length::Fill)
        .into()
}

pub(crate) fn row_divider<'a>() -> Element<'a, Message> {
    container(space().width(Length::Fill).height(Length::Fixed(1.0)))
        .style(style::divider_style)
        .width(Length::Fill)
        .into()
}

pub(crate) fn section_card<'a>(
    title: &'a str,
    muted: iced::Color,
    body: impl Into<Element<'a, Message>>,
) -> Element<'a, Message> {
    column![section_header(title, muted), card_shell(body)]
        .spacing(0)
        .width(Length::Fill)
        .into()
}

pub(crate) fn theme_swatch_dots<'a>(palette: GuiPalette) -> Element<'a, Message> {
    let border = palette.border;
    let mut r = row![].spacing(4).align_y(Alignment::Center);
    for swatch in palette.preview_swatches() {
        r = r.push(
            container(space().width(Length::Fixed(10.0)).height(Length::Fixed(10.0)))
                .width(Length::Fixed(10.0))
                .height(Length::Fixed(10.0))
                .style(style::swatch_dot_style(swatch, border)),
        );
    }
    r.into()
}

