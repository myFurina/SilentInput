use std::env;
use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Locale {
    ZhHans,
    ZhHant,
    En,
    Pl,
}

pub const ALL_LOCALES: [Locale; 4] = [Locale::ZhHans, Locale::ZhHant, Locale::En, Locale::Pl];

impl Locale {
    /// Canonical config storage tag (preserves `"zh"` for Simplified Chinese compatibility).
    pub const fn as_config_str(self) -> &'static str {
        match self {
            Locale::ZhHans => "zh",
            Locale::ZhHant => "zh-hant",
            Locale::En => "en",
            Locale::Pl => "pl",
        }
    }

    pub const fn bcp47(self) -> &'static str {
        match self {
            Locale::ZhHans => "zh-Hans",
            Locale::ZhHant => "zh-Hant",
            Locale::En => "en",
            Locale::Pl => "pl",
        }
    }

    /// Native endonym displayed in language selectors so users can always recognize it.
    pub const fn native_name(self) -> &'static str {
        match self {
            Locale::ZhHans => "简体中文",
            Locale::ZhHant => "繁體中文",
            Locale::En => "English",
            Locale::Pl => "Polski",
        }
    }

    pub const fn is_cjk(self) -> bool {
        matches!(self, Locale::ZhHans | Locale::ZhHant)
    }

    pub const fn is_zh_hant(self) -> bool {
        matches!(self, Locale::ZhHant)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LanguagePreference {
    System,
    Fixed(Locale),
}

impl LanguagePreference {
    pub const fn as_str(&self) -> &'static str {
        match self {
            LanguagePreference::System => "system",
            LanguagePreference::Fixed(loc) => loc.as_config_str(),
        }
    }

    pub fn from_config_str(value: &str) -> Self {
        let lower = value.trim().to_ascii_lowercase().replace('_', "-");
        if lower.is_empty() || lower == "system" {
            return LanguagePreference::System;
        }
        if let Some(loc) = parse_locale_tag(&lower) {
            LanguagePreference::Fixed(loc)
        } else {
            LanguagePreference::System
        }
    }
}

/// Parses a POSIX or BCP-47 locale tag (e.g. `zh_TW.UTF-8`, `pl_PL@euro`, `zh-Hant`).
/// Returns `None` for neutral POSIX/C locales so callers can continue fallback probing.
pub fn parse_locale_tag(raw: &str) -> Option<Locale> {
    let base = raw
        .trim()
        .split(['.', '@'])
        .next()
        .unwrap_or("")
        .trim()
        .to_ascii_lowercase()
        .replace('_', "-");
    if base.is_empty() || matches!(base.as_str(), "c" | "posix") {
        return None;
    }
    if base.starts_with("zh") {
        if base.contains("hant")
            || base.contains("-tw")
            || base.contains("-hk")
            || base.contains("-mo")
        {
            return Some(Locale::ZhHant);
        }
        return Some(Locale::ZhHans);
    }
    if base == "pl" || base.starts_with("pl-") {
        return Some(Locale::Pl);
    }
    Some(Locale::En)
}

pub fn detect_locale_from_env_vars<'a>(values: impl IntoIterator<Item = &'a str>) -> Locale {
    for raw in values {
        for part in raw.split(':') {
            if let Some(loc) = parse_locale_tag(part) {
                return loc;
            }
        }
    }
    Locale::ZhHans
}

pub fn detect_system_locale() -> Locale {
    let mut candidates = Vec::new();
    for key in ["LC_ALL", "LC_MESSAGES", "LANG", "LANGUAGE"] {
        if let Ok(val) = env::var(key) {
            if !val.trim().is_empty() {
                candidates.push(val);
            }
        }
    }
    detect_locale_from_env_vars(candidates.iter().map(String::as_str))
}

pub fn resolve_locale(lang_pref: &str) -> Locale {
    match LanguagePreference::from_config_str(lang_pref) {
        LanguagePreference::Fixed(loc) => loc,
        LanguagePreference::System => detect_system_locale(),
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LocalizedText {
    pub zh_hans: &'static str,
    pub zh_hant: &'static str,
    pub en: &'static str,
    pub pl: &'static str,
}

impl LocalizedText {
    pub const fn new(
        zh_hans: &'static str,
        zh_hant: &'static str,
        en: &'static str,
        pl: &'static str,
    ) -> Self {
        Self {
            zh_hans,
            zh_hant,
            en,
            pl,
        }
    }

    pub const fn get(&self, locale: Locale) -> &'static str {
        match locale {
            Locale::ZhHans => self.zh_hans,
            Locale::ZhHant => self.zh_hant,
            Locale::En => self.en,
            Locale::Pl => self.pl,
        }
    }

    pub fn fmt(&self, locale: Locale, args: &[&dyn Display]) -> String {
        let mut out = self.get(locale).to_string();
        for (idx, arg) in args.iter().enumerate() {
            let marker = format!("{{{idx}}}");
            out = out.replace(&marker, &arg.to_string());
        }
        out
    }

    pub fn fmt1(&self, locale: Locale, a: &dyn Display) -> String {
        self.fmt(locale, &[a])
    }

    pub fn fmt2(&self, locale: Locale, a: &dyn Display, b: &dyn Display) -> String {
        self.fmt(locale, &[a, b])
    }

    pub fn fmt3(
        &self,
        locale: Locale,
        a: &dyn Display,
        b: &dyn Display,
        c: &dyn Display,
    ) -> String {
        self.fmt(locale, &[a, b, c])
    }
}

#[inline]
pub const fn ltxt(
    zh_hans: &'static str,
    zh_hant: &'static str,
    en: &'static str,
    pl: &'static str,
) -> LocalizedText {
    LocalizedText::new(zh_hans, zh_hant, en, pl)
}

#[inline]
pub const fn tr<'a>(
    locale: Locale,
    zh_hans: &'a str,
    zh_hant: &'a str,
    en: &'a str,
    pl: &'a str,
) -> &'a str {
    match locale {
        Locale::ZhHans => zh_hans,
        Locale::ZhHant => zh_hant,
        Locale::En => en,
        Locale::Pl => pl,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_locale_tag_resolves_variants_and_skips_posix() {
        assert_eq!(parse_locale_tag("zh_CN.UTF-8"), Some(Locale::ZhHans));
        assert_eq!(parse_locale_tag("zh-Hans"), Some(Locale::ZhHans));
        assert_eq!(parse_locale_tag("zh_TW.UTF-8"), Some(Locale::ZhHant));
        assert_eq!(parse_locale_tag("zh_HK"), Some(Locale::ZhHant));
        assert_eq!(parse_locale_tag("zh-Hant-TW"), Some(Locale::ZhHant));
        assert_eq!(parse_locale_tag("pl_PL.UTF-8"), Some(Locale::Pl));
        assert_eq!(parse_locale_tag("pl"), Some(Locale::Pl));
        assert_eq!(parse_locale_tag("en_US.UTF-8"), Some(Locale::En));
        assert_eq!(parse_locale_tag("de_DE.UTF-8"), Some(Locale::En));
        assert_eq!(parse_locale_tag("C.UTF-8"), None);
        assert_eq!(parse_locale_tag("POSIX"), None);
    }

    #[test]
    fn detect_locale_respects_priority_and_language_colon_list() {
        assert_eq!(
            detect_locale_from_env_vars(["C.UTF-8", "pl_PL.UTF-8:en_US"]),
            Locale::Pl
        );
        assert_eq!(
            detect_locale_from_env_vars(["zh_HK.UTF-8"]),
            Locale::ZhHant
        );
        assert_eq!(
            LanguagePreference::from_config_str("zh-hant"),
            LanguagePreference::Fixed(Locale::ZhHant)
        );
        assert_eq!(
            LanguagePreference::from_config_str("zh"),
            LanguagePreference::Fixed(Locale::ZhHans)
        );
        assert_eq!(
            LanguagePreference::from_config_str("pl"),
            LanguagePreference::Fixed(Locale::Pl)
        );
    }
}
