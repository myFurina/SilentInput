package com.silentinput.app.model

import android.content.SharedPreferences
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class TextDraftCoordinatorTest {

    private class FakePrefs : SharedPreferences {
        val store = linkedMapOf<String, Any?>()

        override fun getAll(): MutableMap<String, *> = store.toMutableMap()
        override fun getString(key: String?, defValue: String?): String? =
            (store[key] as? String) ?: defValue
        @Suppress("UNCHECKED_CAST")
        override fun getStringSet(key: String?, defValues: MutableSet<String>?): MutableSet<String>? =
            (store[key] as? Set<String>)?.toMutableSet() ?: defValues
        override fun getInt(key: String?, defValue: Int): Int = (store[key] as? Int) ?: defValue
        override fun getLong(key: String?, defValue: Long): Long = (store[key] as? Long) ?: defValue
        override fun getFloat(key: String?, defValue: Float): Float = (store[key] as? Float) ?: defValue
        override fun getBoolean(key: String?, defValue: Boolean): Boolean = (store[key] as? Boolean) ?: defValue
        override fun contains(key: String?): Boolean = store.containsKey(key)
        override fun registerOnSharedPreferenceChangeListener(listener: SharedPreferences.OnSharedPreferenceChangeListener?) {}
        override fun unregisterOnSharedPreferenceChangeListener(listener: SharedPreferences.OnSharedPreferenceChangeListener?) {}

        override fun edit(): SharedPreferences.Editor = object : SharedPreferences.Editor {
            private val updates = linkedMapOf<String, Any?>()
            private var cleared = false

            override fun putString(key: String?, value: String?) = apply { if (key != null) updates[key] = value }
            override fun putStringSet(key: String?, values: MutableSet<String>?) = apply { if (key != null) updates[key] = values?.toSet() }
            override fun putInt(key: String?, value: Int) = apply { if (key != null) updates[key] = value }
            override fun putLong(key: String?, value: Long) = apply { if (key != null) updates[key] = value }
            override fun putFloat(key: String?, value: Float) = apply { if (key != null) updates[key] = value }
            override fun putBoolean(key: String?, value: Boolean) = apply { if (key != null) updates[key] = value }
            override fun remove(key: String?) = apply { if (key != null) updates[key] = null }
            override fun clear() = apply { cleared = true }

            override fun commit(): Boolean {
                apply()
                return true
            }

            override fun apply() {
                if (cleared) store.clear()
                updates.forEach { (k, v) ->
                    if (v == null) store.remove(k) else store[k] = v
                }
            }
        }
    }

    @Test
    fun `accidental switch from gui to password and back preserves ordinary text without persisting password`() {
        val prefs = FakePrefs()
        val coordinator = TextDraftCoordinator(prefs, "long_text_draft")

        coordinator.updateLongText("hello draft")
        coordinator.onBackgrounded()
        assertEquals("hello draft", prefs.getString("long_text_draft", null))

        // Accidental tap from gui -> keys (Password mode)
        coordinator.onTargetModeChanged("gui", "keys")
        assertEquals("", coordinator.passwordText)
        assertEquals("hello draft", coordinator.longText)
        assertEquals("hello draft", prefs.getString("long_text_draft", null))

        // Switching back immediately restores ordinary text intact
        coordinator.onTargetModeChanged("keys", "gui")
        assertEquals("hello draft", coordinator.longText)
        assertEquals("", coordinator.passwordText)
    }

    @Test
    fun `password never touches prefs and is wiped on switch out send or background`() {
        val prefs = FakePrefs()
        val coordinator = TextDraftCoordinator(prefs, "long_text_draft")

        coordinator.updateLongText("keep me")
        coordinator.onTargetModeChanged("terminal", "keys")
        coordinator.updatePasswordText("S3cretPass!")
        assertNull(prefs.getString("long_text_draft", null))

        // Leaving Password mode wipes password only, keeps longText
        coordinator.onTargetModeChanged("keys", "terminal")
        assertEquals("", coordinator.passwordText)
        assertEquals("keep me", coordinator.longText)

        // Sending in Password mode wipes password without touching longText
        coordinator.updatePasswordText("AnotherSecret")
        coordinator.onSendSucceeded("keys", clearOrdinaryOnSend = true)
        assertEquals("", coordinator.passwordText)
        assertEquals("keep me", coordinator.longText)

        // Backgrounding wipes ephemeral password while persisting ordinary draft
        coordinator.updatePasswordText("UnsentSecret")
        coordinator.onBackgrounded()
        assertEquals("", coordinator.passwordText)
        assertEquals("keep me", prefs.getString("long_text_draft", null))
    }
}
