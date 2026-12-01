package com.silentinput.app.ui.theme

import androidx.compose.ui.graphics.Color
import com.silentinput.app.model.DarkThemePreset
import com.silentinput.app.model.LightThemePreset

data class ThemePaletteSpec(
    val background: Color,
    val surface: Color,
    val surfaceVariant: Color,
    val outline: Color,
    val primary: Color,
    val onPrimary: Color,
    val primaryContainer: Color,
    val onPrimaryContainer: Color,
    val secondaryContainer: Color,
    val onSecondaryContainer: Color,
    val tertiary: Color,
    val onSurface: Color,
    val onSurfaceVariant: Color,
    val error: Color,
    val errorContainer: Color,
    val onErrorContainer: Color
) {
    val previewSwatches: List<Color>
        get() = listOf(background, surfaceVariant, primary)
}

fun lightPaletteFor(preset: LightThemePreset): ThemePaletteSpec = when (preset) {
    LightThemePreset.DEFAULT_LIGHT -> ThemePaletteSpec(
        background = Color(0xFFF4F5F7),
        surface = Color(0xFFFFFFFF),
        surfaceVariant = Color(0xFFECEEF1),
        outline = Color(0xFFD4D8E0),
        primary = Color(0xFF111318),
        onPrimary = Color(0xFFFFFFFF),
        primaryContainer = Color(0xFFE2E5EC),
        onPrimaryContainer = Color(0xFF111318),
        secondaryContainer = Color(0xFFF0F2F5),
        onSecondaryContainer = Color(0xFF374151),
        tertiary = Color(0xFF475569),
        onSurface = Color(0xFF111318),
        onSurfaceVariant = Color(0xFF5B6270),
        error = Color(0xFFD12727),
        errorContainer = Color(0xFFFEE2E2),
        onErrorContainer = Color(0xFF7F1D1D)
    )

    LightThemePreset.LEGACY_LIGHT -> ThemePaletteSpec(
        background = Color(0xFFFAFAFA),
        surface = Color(0xFFFFFFFF),
        surfaceVariant = Color(0xFFF0F0F0),
        outline = Color(0xFFD4D4D4),
        primary = Color(0xFF000000),
        onPrimary = Color(0xFFFFFFFF),
        primaryContainer = Color(0xFFE5E5E5),
        onPrimaryContainer = Color(0xFF000000),
        secondaryContainer = Color(0xFFF5F5F5),
        onSecondaryContainer = Color(0xFF404040),
        tertiary = Color(0xFF525252),
        onSurface = Color(0xFF000000),
        onSurfaceVariant = Color(0xFF525252),
        error = Color(0xFF404040),
        errorContainer = Color(0xFFE5E5E5),
        onErrorContainer = Color(0xFF000000)
    )

    LightThemePreset.CATPPUCCIN -> ThemePaletteSpec(
        background = Color(0xFFEFF1F5),
        surface = Color(0xFFFFFFFF),
        surfaceVariant = Color(0xFFE6E9EF),
        outline = Color(0xFFBCC0CC),
        primary = Color(0xFF8839EF),
        onPrimary = Color(0xFFFFFFFF),
        primaryContainer = Color(0xFFE6DDF7),
        onPrimaryContainer = Color(0xFF4C4F69),
        secondaryContainer = Color(0xFFDCE0E8),
        onSecondaryContainer = Color(0xFF4C4F69),
        tertiary = Color(0xFF179299),
        onSurface = Color(0xFF4C4F69),
        onSurfaceVariant = Color(0xFF6C6F85),
        error = Color(0xFFD20F39),
        errorContainer = Color(0xFFF9D8E0),
        onErrorContainer = Color(0xFF7A0A22)
    )

    LightThemePreset.EVERFOREST -> ThemePaletteSpec(
        background = Color(0xFFF4F0D9),
        surface = Color(0xFFFDF6E3),
        surfaceVariant = Color(0xFFE8E2C8),
        outline = Color(0xFFD1C9AC),
        primary = Color(0xFF5C7E10),
        onPrimary = Color(0xFFFDF6E3),
        primaryContainer = Color(0xFFDCE2C4),
        onPrimaryContainer = Color(0xFF3C474D),
        secondaryContainer = Color(0xFFEAE4CA),
        onSecondaryContainer = Color(0xFF5C6A72),
        tertiary = Color(0xFF35A77C),
        onSurface = Color(0xFF5C6A72),
        onSurfaceVariant = Color(0xFF7A8478),
        error = Color(0xFFD85C60),
        errorContainer = Color(0xFFF6D9D5),
        onErrorContainer = Color(0xFF7D2B2E)
    )

    LightThemePreset.GRUVBOX_MATERIAL -> ThemePaletteSpec(
        background = Color(0xFFF2E5BC),
        surface = Color(0xFFFBF1C7),
        surfaceVariant = Color(0xFFEBDBB2),
        outline = Color(0xFFD5C4A1),
        primary = Color(0xFFAF3A03),
        onPrimary = Color(0xFFFBF1C7),
        primaryContainer = Color(0xFFE9CFA8),
        onPrimaryContainer = Color(0xFF3C3836),
        secondaryContainer = Color(0xFFE6D5A9),
        onSecondaryContainer = Color(0xFF504945),
        tertiary = Color(0xFF427B58),
        onSurface = Color(0xFF3C3836),
        onSurfaceVariant = Color(0xFF665C54),
        error = Color(0xFFC14A4A),
        errorContainer = Color(0xFFF2D0C8),
        onErrorContainer = Color(0xFF7A2020)
    )

    LightThemePreset.ONE_LIGHT -> ThemePaletteSpec(
        background = Color(0xFFF4F4F6),
        surface = Color(0xFFFFFFFF),
        surfaceVariant = Color(0xFFE9E9ED),
        outline = Color(0xFFCFD1D8),
        primary = Color(0xFF4078F2),
        onPrimary = Color(0xFFFFFFFF),
        primaryContainer = Color(0xFFDCE6FC),
        onPrimaryContainer = Color(0xFF1E3A7A),
        secondaryContainer = Color(0xFFECEEF2),
        onSecondaryContainer = Color(0xFF383A42),
        tertiary = Color(0xFF0184BC),
        onSurface = Color(0xFF383A42),
        onSurfaceVariant = Color(0xFF696C77),
        error = Color(0xFFE45649),
        errorContainer = Color(0xFFFADCD9),
        onErrorContainer = Color(0xFF842018)
    )

    LightThemePreset.SOLARIZED_LIGHT -> ThemePaletteSpec(
        background = Color(0xFFEEE8D5),
        surface = Color(0xFFFDF6E3),
        surfaceVariant = Color(0xFFE6DFCB),
        outline = Color(0xFFD3CBB5),
        primary = Color(0xFF268BD2),
        onPrimary = Color(0xFFFDF6E3),
        primaryContainer = Color(0xFFD6E7F2),
        onPrimaryContainer = Color(0xFF073642),
        secondaryContainer = Color(0xFFE8E1CE),
        onSecondaryContainer = Color(0xFF586E75),
        tertiary = Color(0xFF2AA198),
        onSurface = Color(0xFF073642),
        onSurfaceVariant = Color(0xFF657B83),
        error = Color(0xFFDC322F),
        errorContainer = Color(0xFFF5D5D0),
        onErrorContainer = Color(0xFF7C1816)
    )
}

fun darkPaletteFor(preset: DarkThemePreset): ThemePaletteSpec = when (preset) {
    DarkThemePreset.DEFAULT_DARK -> ThemePaletteSpec(
        background = Color(0xFF0B0C0F),
        surface = Color(0xFF15171D),
        surfaceVariant = Color(0xFF20232B),
        outline = Color(0xFF2E3340),
        primary = Color(0xFFF3F4F6),
        onPrimary = Color(0xFF0B0C0F),
        primaryContainer = Color(0xFF2A2F3A),
        onPrimaryContainer = Color(0xFFF3F4F6),
        secondaryContainer = Color(0xFF1A1D24),
        onSecondaryContainer = Color(0xFFD1D5DB),
        tertiary = Color(0xFF94A3B8),
        onSurface = Color(0xFFF3F4F6),
        onSurfaceVariant = Color(0xFF9CA3AF),
        error = Color(0xFFF87171),
        errorContainer = Color(0xFF3B1D22),
        onErrorContainer = Color(0xFFFECACA)
    )

    DarkThemePreset.LEGACY_DARK -> ThemePaletteSpec(
        background = Color(0xFF000000),
        surface = Color(0xFF121212),
        surfaceVariant = Color(0xFF1E1E1E),
        outline = Color(0xFF333333),
        primary = Color(0xFFFFFFFF),
        onPrimary = Color(0xFF000000),
        primaryContainer = Color(0xFF2C2C2C),
        onPrimaryContainer = Color(0xFFFFFFFF),
        secondaryContainer = Color(0xFF181818),
        onSecondaryContainer = Color(0xFFD4D4D4),
        tertiary = Color(0xFFA3A3A3),
        onSurface = Color(0xFFFFFFFF),
        onSurfaceVariant = Color(0xFFA3A3A3),
        error = Color(0xFFD4D4D4),
        errorContainer = Color(0xFF262626),
        onErrorContainer = Color(0xFFFFFFFF)
    )

    DarkThemePreset.CATPPUCCIN -> ThemePaletteSpec(
        background = Color(0xFF181825),
        surface = Color(0xFF1E1E2E),
        surfaceVariant = Color(0xFF313244),
        outline = Color(0xFF45475A),
        primary = Color(0xFFCBA6F7),
        onPrimary = Color(0xFF11111B),
        primaryContainer = Color(0xFF3B3452),
        onPrimaryContainer = Color(0xFFCDD6F4),
        secondaryContainer = Color(0xFF26263A),
        onSecondaryContainer = Color(0xFFBAC2DE),
        tertiary = Color(0xFF94E2D5),
        onSurface = Color(0xFFCDD6F4),
        onSurfaceVariant = Color(0xFFA6ADC8),
        error = Color(0xFFF38BA8),
        errorContainer = Color(0xFF452534),
        onErrorContainer = Color(0xFFF9D5DF)
    )

    DarkThemePreset.DRACULA -> ThemePaletteSpec(
        background = Color(0xFF1E1F29),
        surface = Color(0xFF282A36),
        surfaceVariant = Color(0xFF343746),
        outline = Color(0xFF44475A),
        primary = Color(0xFFBD93F9),
        onPrimary = Color(0xFF191A21),
        primaryContainer = Color(0xFF3E3557),
        onPrimaryContainer = Color(0xFFF8F8F2),
        secondaryContainer = Color(0xFF2F3140),
        onSecondaryContainer = Color(0xFFD6D8E8),
        tertiary = Color(0xFF50FA7B),
        onSurface = Color(0xFFF8F8F2),
        onSurfaceVariant = Color(0xFFA4B0D6),
        error = Color(0xFFFF5555),
        errorContainer = Color(0xFF4D232A),
        onErrorContainer = Color(0xFFFFD6D6)
    )

    DarkThemePreset.EVERFOREST -> ThemePaletteSpec(
        background = Color(0xFF232A2E),
        surface = Color(0xFF2D353B),
        surfaceVariant = Color(0xFF374145),
        outline = Color(0xFF4F585E),
        primary = Color(0xFFA7C080),
        onPrimary = Color(0xFF232A2E),
        primaryContainer = Color(0xFF3C4841),
        onPrimaryContainer = Color(0xFFD3C6AA),
        secondaryContainer = Color(0xFF323C41),
        onSecondaryContainer = Color(0xFFC5B99E),
        tertiary = Color(0xFF83C092),
        onSurface = Color(0xFFD3C6AA),
        onSurfaceVariant = Color(0xFF9DA9A0),
        error = Color(0xFFE67E80),
        errorContainer = Color(0xFF4C373A),
        onErrorContainer = Color(0xFFF5CECE)
    )

    DarkThemePreset.GRUVBOX_MATERIAL -> ThemePaletteSpec(
        background = Color(0xFF1D2021),
        surface = Color(0xFF282828),
        surfaceVariant = Color(0xFF32302F),
        outline = Color(0xFF504945),
        primary = Color(0xFFD8A657),
        onPrimary = Color(0xFF1D2021),
        primaryContainer = Color(0xFF463A26),
        onPrimaryContainer = Color(0xFFEBDBB2),
        secondaryContainer = Color(0xFF302D2C),
        onSecondaryContainer = Color(0xFFD4BE98),
        tertiary = Color(0xFF89B482),
        onSurface = Color(0xFFD4BE98),
        onSurfaceVariant = Color(0xFFA89984),
        error = Color(0xFFEA6962),
        errorContainer = Color(0xFF4C2927),
        onErrorContainer = Color(0xFFF6CFCB)
    )

    DarkThemePreset.MONOKAI -> ThemePaletteSpec(
        background = Color(0xFF1E1F1A),
        surface = Color(0xFF272822),
        surfaceVariant = Color(0xFF36372F),
        outline = Color(0xFF49483E),
        primary = Color(0xFFA6E22E),
        onPrimary = Color(0xFF1E1F1A),
        primaryContainer = Color(0xFF3B4426),
        onPrimaryContainer = Color(0xFFF8F8F2),
        secondaryContainer = Color(0xFF2F3029),
        onSecondaryContainer = Color(0xFFD8D8CE),
        tertiary = Color(0xFF66D9EF),
        onSurface = Color(0xFFF8F8F2),
        onSurfaceVariant = Color(0xFFA5A394),
        error = Color(0xFFF92672),
        errorContainer = Color(0xFF4D1F32),
        onErrorContainer = Color(0xFFFFD1E0)
    )

    DarkThemePreset.NORD -> ThemePaletteSpec(
        background = Color(0xFF242933),
        surface = Color(0xFF2E3440),
        surfaceVariant = Color(0xFF3B4252),
        outline = Color(0xFF4C566A),
        primary = Color(0xFF88C0D0),
        onPrimary = Color(0xFF1D222B),
        primaryContainer = Color(0xFF354957),
        onPrimaryContainer = Color(0xFFECEFF4),
        secondaryContainer = Color(0xFF333A48),
        onSecondaryContainer = Color(0xFFD8DEE9),
        tertiary = Color(0xFFEBCB8B),
        onSurface = Color(0xFFECEFF4),
        onSurfaceVariant = Color(0xFFAEB7C7),
        error = Color(0xFFBF616A),
        errorContainer = Color(0xFF462B31),
        onErrorContainer = Color(0xFFF3D4D7)
    )

    DarkThemePreset.ONE_DARK_PRO -> ThemePaletteSpec(
        background = Color(0xFF1E2127),
        surface = Color(0xFF282C34),
        surfaceVariant = Color(0xFF333842),
        outline = Color(0xFF434A57),
        primary = Color(0xFF61AFEF),
        onPrimary = Color(0xFF181B20),
        primaryContainer = Color(0xFF2B3E52),
        onPrimaryContainer = Color(0xFFE5E9F0),
        secondaryContainer = Color(0xFF2C313A),
        onSecondaryContainer = Color(0xFFC8CCD4),
        tertiary = Color(0xFF98C379),
        onSurface = Color(0xFFD7DAE0),
        onSurfaceVariant = Color(0xFF8B93A3),
        error = Color(0xFFE06C75),
        errorContainer = Color(0xFF492B30),
        onErrorContainer = Color(0xFFF7D5D8)
    )

    DarkThemePreset.TOKYO_NIGHT -> ThemePaletteSpec(
        background = Color(0xFF16161E),
        surface = Color(0xFF1A1B26),
        surfaceVariant = Color(0xFF24283B),
        outline = Color(0xFF3B4261),
        primary = Color(0xFF7AA2F7),
        onPrimary = Color(0xFF15161E),
        primaryContainer = Color(0xFF283457),
        onPrimaryContainer = Color(0xFFC0CAF5),
        secondaryContainer = Color(0xFF1F2335),
        onSecondaryContainer = Color(0xFFA9B1D6),
        tertiary = Color(0xFFBB9AF7),
        onSurface = Color(0xFFC0CAF5),
        onSurfaceVariant = Color(0xFF8B95C0),
        error = Color(0xFFF7768E),
        errorContainer = Color(0xFF4A2433),
        onErrorContainer = Color(0xFFFCD5DD)
    )

    DarkThemePreset.SOLARIZED_DARK -> ThemePaletteSpec(
        background = Color(0xFF00212B),
        surface = Color(0xFF002B36),
        surfaceVariant = Color(0xFF073642),
        outline = Color(0xFF1A4E5C),
        primary = Color(0xFF2AA198),
        onPrimary = Color(0xFF001F27),
        primaryContainer = Color(0xFF0B474D),
        onPrimaryContainer = Color(0xFFEEE8D5),
        secondaryContainer = Color(0xFF05313C),
        onSecondaryContainer = Color(0xFFC2CFCB),
        tertiary = Color(0xFFB58900),
        onSurface = Color(0xFFEEE8D5),
        onSurfaceVariant = Color(0xFF93A1A1),
        error = Color(0xFFDC322F),
        errorContainer = Color(0xFF492023),
        onErrorContainer = Color(0xFFF5CFCB)
    )

    DarkThemePreset.VESPER -> ThemePaletteSpec(
        background = Color(0xFF101010),
        surface = Color(0xFF161616),
        surfaceVariant = Color(0xFF222222),
        outline = Color(0xFF303030),
        primary = Color(0xFFFFC799),
        onPrimary = Color(0xFF101010),
        primaryContainer = Color(0xFF332920),
        onPrimaryContainer = Color(0xFFFFE4CC),
        secondaryContainer = Color(0xFF1C1C1C),
        onSecondaryContainer = Color(0xFFD4D4D4),
        tertiary = Color(0xFF99FFE4),
        onSurface = Color(0xFFFFFFFF),
        onSurfaceVariant = Color(0xFFA0A0A0),
        error = Color(0xFFFF8080),
        errorContainer = Color(0xFF3D1E1E),
        onErrorContainer = Color(0xFFFFD6D6)
    )
}
