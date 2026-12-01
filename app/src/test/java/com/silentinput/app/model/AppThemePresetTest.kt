package com.silentinput.app.model

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

class AppThemePresetTest {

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
