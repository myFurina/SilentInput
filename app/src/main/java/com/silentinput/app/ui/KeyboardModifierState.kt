package com.silentinput.app.ui

import android.view.HapticFeedbackConstants
import androidx.compose.runtime.Composable
import androidx.compose.runtime.Stable
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.saveable.Saver
import androidx.compose.runtime.saveable.listSaver
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalView
import com.silentinput.app.model.ProtocolPayloads

/**
 * Shared sticky modifier state and key-dispatch helper for portrait and landscape virtual keyboards.
 */
@Stable
class KeyboardModifierState internal constructor(
    initialCtrl: Boolean = false,
    initialAlt: Boolean = false,
    initialShift: Boolean = false,
    initialSuper: Boolean = false
) {
    var ctrlActive by mutableStateOf(initialCtrl)
    var altActive by mutableStateOf(initialAlt)
    var shiftActive by mutableStateOf(initialShift)
    var superActive by mutableStateOf(initialSuper)

    val hasAnyModifier: Boolean
        get() = ctrlActive || altActive || shiftActive || superActive

    fun clearModifiers() {
        ctrlActive = false
        altActive = false
        shiftActive = false
        superActive = false
    }

    fun formatWithModifiers(keyName: String): String =
        ProtocolPayloads.formatKeyWithModifiers(
            keyName = keyName,
            ctrl = ctrlActive,
            alt = altActive,
            shift = shiftActive,
            superKey = superActive
        )

    fun modifierPrefixLabel(): String = buildString {
        if (ctrlActive) append("Ctrl+")
        if (altActive) append("Alt+")
        if (shiftActive) append("Shift+")
        if (superActive) append("Win+")
    }

    companion object {
        val Saver: Saver<KeyboardModifierState, Any> = listSaver(
            save = { listOf(it.ctrlActive, it.altActive, it.shiftActive, it.superActive) },
            restore = {
                KeyboardModifierState(
                    initialCtrl = it.getOrElse(0) { false },
                    initialAlt = it.getOrElse(1) { false },
                    initialShift = it.getOrElse(2) { false },
                    initialSuper = it.getOrElse(3) { false }
                )
            }
        )
    }
}

@Composable
fun rememberKeyboardModifierState(): KeyboardModifierState {
    return rememberSaveable(saver = KeyboardModifierState.Saver) {
        KeyboardModifierState()
    }
}

@Composable
fun rememberKeyboardKeyDispatcher(
    isHapticEnabled: Boolean,
    modifierState: KeyboardModifierState,
    onSendKey: (String) -> Unit
): KeyboardKeyDispatcher {
    val view = LocalView.current
    return remember(view, isHapticEnabled, modifierState, onSendKey) {
        KeyboardKeyDispatcher(
            triggerTapHaptic = {
                if (isHapticEnabled) {
                    view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                }
            },
            triggerLongPressHaptic = {
                if (isHapticEnabled) {
                    view.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
                }
            },
            modifierState = modifierState,
            onSendKey = onSendKey
        )
    }
}

class KeyboardKeyDispatcher(
    val triggerTapHaptic: () -> Unit,
    val triggerLongPressHaptic: () -> Unit,
    private val modifierState: KeyboardModifierState,
    private val onSendKey: (String) -> Unit
) {
    fun sendKey(keyName: String, clearModifiersAfter: Boolean = true) {
        triggerTapHaptic()
        onSendKey(modifierState.formatWithModifiers(keyName))
        if (clearModifiersAfter) {
            modifierState.clearModifiers()
        }
    }

    fun sendDirectShortcut(name: String) {
        triggerTapHaptic()
        onSendKey(name)
    }
}
