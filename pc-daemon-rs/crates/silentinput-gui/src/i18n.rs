use std::fmt;

use silentinput_core::i18n::Locale;

use crate::messages;
use crate::style::{DarkThemePreset, LightThemePreset};

#[derive(Debug, Clone)]
pub struct PickOption {
    pub key: &'static str,
    pub label: &'static str,
}

impl PartialEq for PickOption {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key
    }
}

impl Eq for PickOption {}

impl fmt::Display for PickOption {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.label)
    }
}

pub fn expire_options(locale: Locale) -> Vec<PickOption> {
    vec![
        PickOption {
            key: "never",
            label: messages::OPT_EXPIRE_NEVER.get(locale),
        },
        PickOption {
            key: "24h",
            label: messages::OPT_EXPIRE_24H.get(locale),
        },
        PickOption {
            key: "7d",
            label: messages::OPT_EXPIRE_7D.get(locale),
        },
        PickOption {
            key: "1h",
            label: messages::OPT_EXPIRE_1H.get(locale),
        },
    ]
}

pub fn acl_mode_options(locale: Locale) -> Vec<PickOption> {
    vec![
        PickOption {
            key: "whitelist",
            label: messages::OPT_ACL_WHITELIST.get(locale),
        },
        PickOption {
            key: "blacklist",
            label: messages::OPT_ACL_BLACKLIST.get(locale),
        },
        PickOption {
            key: "all",
            label: messages::OPT_ACL_ALL.get(locale),
        },
        PickOption {
            key: "localhost_only",
            label: messages::OPT_ACL_LOCALHOST.get(locale),
        },
    ]
}

pub fn language_options(locale: Locale) -> Vec<PickOption> {
    vec![
        PickOption {
            key: "system",
            label: messages::OPT_FOLLOW_SYSTEM.get(locale),
        },
        PickOption {
            key: "zh",
            label: Locale::ZhHans.native_name(),
        },
        PickOption {
            key: "zh-hant",
            label: Locale::ZhHant.native_name(),
        },
        PickOption {
            key: "en",
            label: Locale::En.native_name(),
        },
        PickOption {
            key: "pl",
            label: Locale::Pl.native_name(),
        },
    ]
}

pub fn theme_options(locale: Locale) -> Vec<PickOption> {
    vec![
        PickOption {
            key: "system",
            label: messages::OPT_FOLLOW_SYSTEM.get(locale),
        },
        PickOption {
            key: "light",
            label: messages::OPT_THEME_LIGHT.get(locale),
        },
        PickOption {
            key: "dark",
            label: messages::OPT_THEME_DARK.get(locale),
        },
    ]
}

pub fn light_theme_preset_options() -> Vec<PickOption> {
    LightThemePreset::ALL
        .iter()
        .map(|preset| PickOption {
            key: preset.key(),
            label: preset.display_name(),
        })
        .collect()
}

pub fn dark_theme_preset_options() -> Vec<PickOption> {
    DarkThemePreset::ALL
        .iter()
        .map(|preset| PickOption {
            key: preset.key(),
            label: preset.display_name(),
        })
        .collect()
}

pub fn find_option(options: &[PickOption], key: &str) -> Option<PickOption> {
    options
        .iter()
        .find(|o| o.key == key)
        .cloned()
        .or_else(|| options.first().cloned())
}
