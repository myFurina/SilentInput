use iced::overlay::menu;
use iced::widget::{button, container, pick_list, scrollable, text_input, toggler};
use iced::{Background, Border, Color, Theme};

use super::palettes::{mix, palette_from_theme};

pub fn swatch_dot_style(fill: Color, border: Color) -> impl Fn(&Theme) -> container::Style {
    move |_theme: &Theme| container::Style {
        background: Some(Background::Color(fill)),
        border: Border {
            color: border,
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn window_frame_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(p.canvas)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 0.0.into(),
        },
        ..Default::default()
    }
}

pub fn window_control_button_style(is_close: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme: &Theme, status: button::Status| {
        let p = palette_from_theme(theme);
        let (bg, text_color) = match status {
            button::Status::Hovered => {
                if is_close {
                    (Some(Background::Color(p.danger_bg)), p.danger)
                } else {
                    (Some(Background::Color(p.subtle)), p.text_primary)
                }
            }
            button::Status::Pressed => {
                if is_close {
                    (Some(Background::Color(p.danger_hover())), p.danger)
                } else {
                    (Some(Background::Color(p.hover())), p.text_primary)
                }
            }
            _ => (None, p.text_muted),
        };
        button::Style {
            background: bg,
            text_color,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn card_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(p.card)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 14.0.into(),
        },
        // Keep Shadow disabled: iced_tiny_skia draws quad shadows without clip_mask,
        // causing unclipped shadow alpha to accumulate across partial damage frames.
        ..Default::default()
    }
}

pub fn hero_card_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(p.card)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 16.0.into(),
        },
        ..Default::default()
    }
}

pub fn qr_paper_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(Color::WHITE)),
        border: Border {
            color: if p.is_dark {
                Color::TRANSPARENT
            } else {
                p.border
            },
            width: if p.is_dark { 0.0 } else { 1.0 },
            radius: 14.0.into(),
        },
        ..Default::default()
    }
}

pub fn qr_dark_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgb(0.05, 0.06, 0.08))),
        ..Default::default()
    }
}

pub fn qr_light_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::WHITE)),
        ..Default::default()
    }
}

pub fn subtle_box_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(p.subtle)),
        text_color: Some(p.text_primary),
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 10.0.into(),
        },
        ..Default::default()
    }
}

pub fn status_pill_style(running: bool) -> impl Fn(&Theme) -> container::Style {
    move |theme: &Theme| {
        let p = palette_from_theme(theme);
        let (bg, text_color) = if running {
            (p.success_bg(), p.success)
        } else {
            (p.subtle, p.text_muted)
        };
        container::Style {
            background: Some(Background::Color(bg)),
            text_color: Some(text_color),
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn toast_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    let (bg, text_color, border) = if p.is_dark {
        (
            p.subtle,
            p.text_primary,
            Border {
                color: p.border,
                width: 1.0,
                radius: 999.0.into(),
            },
        )
    } else {
        (
            p.accent,
            p.on_accent,
            Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: 999.0.into(),
            },
        )
    };
    container::Style {
        background: Some(Background::Color(bg)),
        text_color: Some(text_color),
        border,
        ..Default::default()
    }
}

pub fn modal_backdrop_style(_theme: &Theme) -> container::Style {
    container::Style {
        background: Some(Background::Color(Color::from_rgba(0.0, 0.0, 0.0, 0.55))),
        ..Default::default()
    }
}

pub fn tonal_button_style(radius: f32) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme: &Theme, status: button::Status| {
        let p = palette_from_theme(theme);
        let bg = match status {
            button::Status::Hovered => p.hover(),
            button::Status::Pressed => p.pressed(),
            button::Status::Disabled => {
                if p.is_dark {
                    p.card
                } else {
                    p.subtle
                }
            }
            button::Status::Active => p.subtle,
        };
        let text_color = if matches!(status, button::Status::Disabled) {
            p.text_muted
        } else {
            p.text_primary
        };
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: Border {
                color: Color::TRANSPARENT,
                width: 0.0,
                radius: radius.into(),
            },
            ..Default::default()
        }
    }
}

pub fn pill_button_style(theme: &Theme, status: button::Status) -> button::Style {
    tonal_button_style(999.0)(theme, status)
}

pub fn secondary_button_style(theme: &Theme, status: button::Status) -> button::Style {
    tonal_button_style(12.0)(theme, status)
}

pub fn warning_pill_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let p = palette_from_theme(theme);
    let bg = match status {
        button::Status::Hovered => p.warning_hover(),
        button::Status::Pressed => p.warning_pressed(),
        _ => p.warning_bg(),
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color: p.warning,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn ghost_row_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let p = palette_from_theme(theme);
    let bg = match status {
        button::Status::Hovered => Some(Background::Color(if p.is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.04)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.03)
        })),
        button::Status::Pressed => Some(Background::Color(if p.is_dark {
            Color::from_rgba(1.0, 1.0, 1.0, 0.08)
        } else {
            Color::from_rgba(0.0, 0.0, 0.0, 0.06)
        })),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: p.text_primary,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 14.0.into(),
        },
        ..Default::default()
    }
}

pub fn primary_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let p = palette_from_theme(theme);
    let bg = match status {
        button::Status::Hovered => p.accent_hover(),
        button::Status::Pressed => p.accent_pressed(),
        button::Status::Disabled => p.subtle,
        button::Status::Active => p.accent,
    };
    let text_color = if matches!(status, button::Status::Disabled) {
        p.text_muted
    } else {
        p.on_accent
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn danger_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let p = palette_from_theme(theme);
    let bg = match status {
        button::Status::Hovered => p.danger_hover(),
        button::Status::Pressed => p.danger_pressed(),
        button::Status::Disabled => p.subtle,
        button::Status::Active => p.danger_bg,
    };
    let text_color = if matches!(status, button::Status::Disabled) {
        p.text_muted
    } else {
        p.danger
    };
    button::Style {
        background: Some(Background::Color(bg)),
        text_color,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn input_style(theme: &Theme, status: text_input::Status) -> text_input::Style {
    let p = palette_from_theme(theme);
    let (border_color, border_width) = match status {
        text_input::Status::Focused { .. } => (p.accent, 1.5),
        _ => (p.border, 1.0),
    };
    text_input::Style {
        background: Background::Color(p.subtle),
        border: Border {
            color: border_color,
            width: border_width,
            radius: 10.0.into(),
        },
        icon: p.text_muted,
        placeholder: p.text_muted,
        value: p.text_primary,
        selection: Color::from_rgba(p.accent.r, p.accent.g, p.accent.b, 0.28),
    }
}

pub fn toggler_style(theme: &Theme, status: toggler::Status) -> toggler::Style {
    let p = palette_from_theme(theme);
    let (track, thumb) = match status {
        toggler::Status::Active { is_toggled } | toggler::Status::Hovered { is_toggled } => {
            let hovered = matches!(status, toggler::Status::Hovered { .. });
            if is_toggled {
                (
                    if hovered {
                        p.accent_hover()
                    } else {
                        p.accent
                    },
                    p.on_accent,
                )
            } else {
                (
                    if hovered {
                        mix(p.border, p.text_muted, 0.25)
                    } else {
                        mix(p.subtle, p.border, 0.65)
                    },
                    if p.is_dark { p.text_muted } else { p.card },
                )
            }
        }
        toggler::Status::Disabled { is_toggled } => {
            if is_toggled {
                (p.text_muted, p.on_accent)
            } else {
                (p.subtle, p.text_muted)
            }
        }
    };
    toggler::Style {
        background: Background::Color(track),
        background_border_width: 0.0,
        background_border_color: Color::TRANSPARENT,
        foreground: Background::Color(thumb),
        foreground_border_width: 0.0,
        foreground_border_color: Color::TRANSPARENT,
        text_color: None,
        border_radius: None,
        padding_ratio: 0.14,
    }
}

pub fn pick_list_style(theme: &Theme, status: pick_list::Status) -> pick_list::Style {
    let p = palette_from_theme(theme);
    let bg = match status {
        pick_list::Status::Hovered | pick_list::Status::Opened { .. } => p.hover(),
        pick_list::Status::Active => p.subtle,
    };
    pick_list::Style {
        text_color: p.text_primary,
        placeholder_color: p.text_muted,
        handle_color: p.text_muted,
        background: Background::Color(bg),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 10.0.into(),
        },
    }
}

pub fn pick_list_menu_style(theme: &Theme) -> menu::Style {
    let p = palette_from_theme(theme);
    menu::Style {
        background: Background::Color(if p.is_dark { p.subtle } else { p.card }),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 10.0.into(),
        },
        text_color: p.text_primary,
        selected_text_color: p.on_accent,
        selected_background: Background::Color(p.accent),
        shadow: Default::default(),
    }
}

pub fn divider_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(Color::from_rgba(
            p.border.r, p.border.g, p.border.b, 0.55,
        ))),
        ..Default::default()
    }
}

pub fn segmented_track_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(p.subtle)),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 999.0.into(),
        },
        ..Default::default()
    }
}

pub fn segmented_item_style(selected: bool) -> impl Fn(&Theme, button::Status) -> button::Style {
    move |theme: &Theme, status: button::Status| {
        let p = palette_from_theme(theme);
        let bg = if selected {
            Some(Background::Color(p.card))
        } else if matches!(status, button::Status::Hovered | button::Status::Pressed) {
            Some(Background::Color(p.hover()))
        } else {
            None
        };
        button::Style {
            background: bg,
            text_color: if selected { p.accent } else { p.text_muted },
            border: Border {
                color: if selected { p.border } else { Color::TRANSPARENT },
                width: if selected { 1.0 } else { 0.0 },
                radius: 999.0.into(),
            },
            ..Default::default()
        }
    }
}

pub fn tooltip_style(theme: &Theme) -> container::Style {
    let p = palette_from_theme(theme);
    container::Style {
        background: Some(Background::Color(p.card)),
        text_color: Some(p.text_primary),
        border: Border {
            color: p.border,
            width: 1.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn link_button_style(theme: &Theme, status: button::Status) -> button::Style {
    let p = palette_from_theme(theme);
    let bg = match status {
        button::Status::Hovered | button::Status::Pressed => Some(Background::Color(p.subtle)),
        _ => None,
    };
    button::Style {
        background: bg,
        text_color: p.accent,
        border: Border {
            color: Color::TRANSPARENT,
            width: 0.0,
            radius: 8.0.into(),
        },
        ..Default::default()
    }
}

pub fn slim_scrollable_style(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
    let p = palette_from_theme(theme);
    let mut base = scrollable::default(theme, status);
    let scroller_alpha = match status {
        scrollable::Status::Hovered {
            is_vertical_scrollbar_hovered: true,
            ..
        }
        | scrollable::Status::Dragged {
            is_vertical_scrollbar_dragged: true,
            ..
        } => 0.45,
        _ => 0.22,
    };
    let scroller_color = Color::from_rgba(
        p.text_muted.r,
        p.text_muted.g,
        p.text_muted.b,
        scroller_alpha,
    );
    base.vertical_rail.background = None;
    base.vertical_rail.border = Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: 999.0.into(),
    };
    base.vertical_rail.scroller.background = Background::Color(scroller_color);
    base.vertical_rail.scroller.border = Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: 999.0.into(),
    };
    base.horizontal_rail.background = None;
    base.horizontal_rail.border = Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: 999.0.into(),
    };
    base.horizontal_rail.scroller.background = Background::Color(scroller_color);
    base.horizontal_rail.scroller.border = Border {
        color: Color::TRANSPARENT,
        width: 0.0,
        radius: 999.0.into(),
    };
    base
}
