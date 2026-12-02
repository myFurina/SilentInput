package com.silentinput.app.model

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class AppThemePresetTest {

    @Test
    fun `theme modes have unique keys, default to system, and resolve dark state`() {
        val values = AppThemeMode.values()
        assertEquals(3, values.size)
        assertEquals(3, values.map { it.prefValue }.toSet().size)
        for (mode in values) {
            assertTrue(mode.prefValue.isNotBlank())
            assertEquals(mode, AppThemeMode.fromPref(mode.prefValue))
        }
        assertEquals(AppThemeMode.SYSTEM, AppThemeMode.fromPref(null))
        assertEquals(AppThemeMode.SYSTEM, AppThemeMode.fromPref("unknown"))

        assertTrue(AppThemeMode.SYSTEM.resolveDark(true))
        assertFalse(AppThemeMode.SYSTEM.resolveDark(false))
        assertFalse(AppThemeMode.LIGHT.resolveDark(true))
        assertFalse(AppThemeMode.LIGHT.resolveDark(false))
        assertTrue(AppThemeMode.DARK.resolveDark(true))
        assertTrue(AppThemeMode.DARK.resolveDark(false))

        assertEquals(AppThemeMode.SYSTEM, AppThemeMode.fromLegacyDarkMode(null, null))
        assertEquals(AppThemeMode.DARK, AppThemeMode.fromLegacyDarkMode(null, true))
        assertEquals(AppThemeMode.LIGHT, AppThemeMode.fromLegacyDarkMode(null, false))
        assertEquals(AppThemeMode.SYSTEM, AppThemeMode.fromLegacyDarkMode("system", true))
        assertEquals(AppThemeMode.LIGHT, AppThemeMode.fromLegacyDarkMode("light", true))
    }

    @Test
    fun `all 7 light theme presets have unique keys and roundtrip safely`() {
        val values = LightThemePreset.values()
        assertEquals(7, values.size)
        assertEquals(7, values.map { it.prefValue }.toSet().size)
        for (preset in values) {
            assertTrue(preset.prefValue.isNotBlank())
            assertTrue(preset.displayName.isNotBlank())
            assertEquals(preset, LightThemePreset.fromPref(preset.prefValue))
        }
        assertEquals(LightThemePreset.DEFAULT_LIGHT, LightThemePreset.fromPref(null))
        assertEquals(LightThemePreset.DEFAULT_LIGHT, LightThemePreset.fromPref("nonexistent"))
    }

    @Test
    fun `all 12 dark theme presets have unique keys and roundtrip safely`() {
        val values = DarkThemePreset.values()
        assertEquals(12, values.size)
        assertEquals(12, values.map { it.prefValue }.toSet().size)
        for (preset in values) {
            assertTrue(preset.prefValue.isNotBlank())
            assertTrue(preset.displayName.isNotBlank())
            assertEquals(preset, DarkThemePreset.fromPref(preset.prefValue))
        }
        assertEquals(DarkThemePreset.DEFAULT_DARK, DarkThemePreset.fromPref(null))
        assertEquals(DarkThemePreset.DEFAULT_DARK, DarkThemePreset.fromPref("nonexistent"))
    }

    @Test
    fun `theme strings are non-blank in both chinese and english`() {
        assertTrue(AppStrings.ZH.lightThemeTitle.isNotBlank())
        assertTrue(AppStrings.ZH.darkThemeTitle.isNotBlank())
        assertTrue(AppStrings.EN.lightThemeTitle.isNotBlank())
        assertTrue(AppStrings.EN.darkThemeTitle.isNotBlank())
    }
}
