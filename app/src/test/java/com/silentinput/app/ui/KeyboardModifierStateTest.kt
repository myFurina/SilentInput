package com.silentinput.app.ui

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

class KeyboardModifierStateTest {

    @Test
    fun `modifier state formats combos builds prefix label and clears all modifiers`() {
        val state = KeyboardModifierState()
        assertFalse(state.hasAnyModifier)
        assertEquals("", state.modifierPrefixLabel())
        assertEquals("a", state.formatWithModifiers("a"))

        state.ctrlActive = true
        state.shiftActive = true
        assertTrue(state.hasAnyModifier)
        assertEquals("Ctrl+Shift+", state.modifierPrefixLabel())
        assertEquals("ctrl+shift+c", state.formatWithModifiers("c"))

        state.altActive = true
        state.superActive = true
        assertEquals("Ctrl+Alt+Shift+Win+", state.modifierPrefixLabel())

        state.clearModifiers()
        assertFalse(state.hasAnyModifier)
        assertEquals("", state.modifierPrefixLabel())
    }
}
