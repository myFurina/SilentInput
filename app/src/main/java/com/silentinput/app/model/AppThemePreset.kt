package com.silentinput.app.model

enum class LightThemePreset(val prefValue: String, val displayName: String) {
    DEFAULT_LIGHT("default_light", "Default Light"),
    LEGACY_LIGHT("legacy_light", "Legacy Light"),
    CATPPUCCIN("catppuccin", "Catppuccin"),
    EVERFOREST("everforest", "Everforest"),
    GRUVBOX_MATERIAL("gruvbox_material", "Gruvbox Material"),
    ONE_LIGHT("one_light", "One Light"),
    SOLARIZED_LIGHT("solarized_light", "Solarized Light");

    companion object {
        fun fromPref(value: String?): LightThemePreset {
            return values().firstOrNull { it.prefValue == value } ?: DEFAULT_LIGHT
        }
    }
}

enum class DarkThemePreset(val prefValue: String, val displayName: String) {
    DEFAULT_DARK("default_dark", "Default Dark"),
    LEGACY_DARK("legacy_dark", "Legacy Dark"),
    CATPPUCCIN("catppuccin", "Catppuccin"),
    DRACULA("dracula", "Dracula"),
    EVERFOREST("everforest", "Everforest"),
    GRUVBOX_MATERIAL("gruvbox_material", "Gruvbox Material"),
    MONOKAI("monokai", "Monokai"),
    NORD("nord", "Nord"),
    ONE_DARK_PRO("one_dark_pro", "One Dark Pro"),
    TOKYO_NIGHT("tokyo_night", "Tokyo Night"),
    SOLARIZED_DARK("solarized_dark", "Solarized Dark"),
    VESPER("vesper", "Vesper");

    companion object {
        fun fromPref(value: String?): DarkThemePreset {
            return values().firstOrNull { it.prefValue == value } ?: DEFAULT_DARK
        }
    }
}
