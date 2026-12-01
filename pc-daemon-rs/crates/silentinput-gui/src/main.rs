mod actions;
mod clip_guard;
mod helpers;
mod i18n;
mod icons;
mod messages;
mod state;
mod style;
mod views;
#[cfg(test)]
mod tests;

use iced::window;
use iced::{Font, Size};
use silentinput_core::config::load_config_at;
use silentinput_core::i18n::resolve_locale;
use silentinput_core::paths::SilentInputPaths;

use crate::helpers::detect_cjk_font_family_for;
use crate::state::ControlCenterState;

pub fn main() -> iced::Result {
    let paths = SilentInputPaths::system();
    let initial_locale = resolve_locale(&load_config_at(&paths).gui_language);
    let cjk_font = detect_cjk_font_family_for(initial_locale)
        .map(Font::with_name)
        .unwrap_or(Font::DEFAULT);

    iced::application(
        move || ControlCenterState::new_with_paths(paths.clone()),
        ControlCenterState::update,
        ControlCenterState::view,
    )
    .title(ControlCenterState::title)
    .subscription(ControlCenterState::subscription)
    .theme(ControlCenterState::theme)
    .default_font(cjk_font)
    .window(window::Settings {
        size: Size::new(480.0, 560.0),
        min_size: Some(Size::new(400.0, 480.0)),
        decorations: false,
        exit_on_close_request: false,
        platform_specific: window::settings::PlatformSpecific {
            application_id: "com.silentinput.controlcenter".to_string(),
            ..Default::default()
        },
        ..Default::default()
    })
    .run()
}

