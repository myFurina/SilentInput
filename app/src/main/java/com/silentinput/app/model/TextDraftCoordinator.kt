package com.silentinput.app.model

import android.content.SharedPreferences

/**
 * Coordinates the ordinary persistent text composer buffer (shared by Terminal/App modes)
 * separately from the ephemeral in-memory Password mode buffer so accidental mode taps never
 * discard ordinary text and passwords are never persisted to SharedPreferences.
 */
class TextDraftCoordinator(
    private val prefs: SharedPreferences,
    private val draftPrefKey: String
) {
    var longText: String = prefs.getString(draftPrefKey, "") ?: ""
        private set

    var passwordText: String = ""
        private set

    fun updateLongText(text: String) {
        longText = text
        if (text.isEmpty()) {
            prefs.edit().remove(draftPrefKey).apply()
        }
    }

    fun updatePasswordText(text: String) {
        passwordText = text
    }

    fun onTargetModeChanged(prevMode: String, nextMode: String) {
        if (prevMode == SendTargetMode.KEYS.wireValue && nextMode != SendTargetMode.KEYS.wireValue) {
            passwordText = ""
        }
    }

    fun onSendSucceeded(mode: String, clearOrdinaryOnSend: Boolean) {
        if (mode == SendTargetMode.KEYS.wireValue) {
            passwordText = ""
        } else if (clearOrdinaryOnSend) {
            longText = ""
            prefs.edit().remove(draftPrefKey).apply()
        }
    }

    fun insertPulledClipboard(mode: String, text: String) {
        if (text.isEmpty()) return
        if (mode == SendTargetMode.KEYS.wireValue) {
            val updated = if (passwordText.isBlank()) text else "$passwordText\n$text"
            updatePasswordText(updated)
        } else {
            val updated = if (longText.isBlank()) text else "$longText\n$text"
            updateLongText(updated)
        }
    }

    fun clearPasswordOnly() {
        passwordText = ""
    }

    fun onBackgrounded() {
        passwordText = ""
        if (longText.isEmpty()) {
            prefs.edit().remove(draftPrefKey).apply()
        } else {
            prefs.edit().putString(draftPrefKey, longText).apply()
        }
    }
}
