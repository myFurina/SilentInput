package com.silentinput.app.ui

import android.os.Build
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.ExperimentalComposeUiApi
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.drawBehind
import androidx.compose.ui.input.pointer.pointerInteropFilter
import androidx.compose.ui.layout.onSizeChanged
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.unit.IntSize
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.silentinput.app.model.NativeTouchpadKinematics
import com.silentinput.app.model.NativeTouchpadMapper
import com.silentinput.app.model.NativeTouchpadSessionFilter
import com.silentinput.app.model.PointerCoastingEngine
import com.silentinput.app.model.ScrollFlingEngine
import com.silentinput.app.model.TouchpadContact
import com.silentinput.app.model.TouchpadEmitFrame
import com.silentinput.app.model.TrackpadAccumulator
import com.silentinput.app.model.TrackpadGestureProcessor
import com.silentinput.app.model.TrackpadTuningConfig
import com.silentinput.app.model.TrackpadVectorMath
import com.silentinput.app.model.resolvePhysicalDensityFactor
import com.silentinput.app.ui.theme.SilentMotion
import com.silentinput.app.ui.theme.pressScale
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch
import java.util.Locale
import kotlin.math.roundToInt

@Composable
fun TrackpadScreen(
    tuning: TrackpadTuningConfig,
    onTuningChange: (TrackpadTuningConfig) -> Unit,
    onTuningChangeFinished: () -> Unit = {},
    onResetTuning: () -> Unit = {},
    naturalScrolling: Boolean = true,
    hiResScroll: Boolean = false,
    isHapticEnabled: Boolean = false,
    isConnected: Boolean = true,
    isLeftHeld: Boolean = false,
    nativeTouchpadActive: Boolean = false,
    touchpadMaxCoord: Int = NativeTouchpadMapper.LEGACY_MAX_COORD,
    onMouseMove: (dx: Float, dy: Float) -> Unit,
    onMouseClick: (button: String) -> Unit,
    onMouseScroll: (wheel: Float, hwheel: Float) -> Unit,
    onTouchpadFrame: (List<TouchpadContact>, Boolean, Long) -> Unit = { _, _, _ -> },
    onLeftMouseHoldChange: (Boolean) -> Unit = {},
    onSendKey: (String) -> Unit = {}
) {
    val view = LocalView.current
    val strings = LocalAppStrings.current
    val currentIsLeftHeld by rememberUpdatedState(isLeftHeld)
    val currentOnLeftHoldChange by rememberUpdatedState(onLeftMouseHoldChange)
    var showProTuningDeck by rememberSaveable { mutableStateOf(false) }
    val isSurfaceTouchingRef = remember { booleanArrayOf(false) }
    val autoGravityDeg by rememberAutoGravityRotationDeg(
        enabled = tuning.autoGravityRotation,
        isTouchingProvider = { isSurfaceTouchingRef[0] }
    )

    DisposableEffect(view) {
        view.isSoundEffectsEnabled = false
        onDispose {
            if (currentIsLeftHeld) {
                currentOnLeftHoldChange(false)
            }
        }
    }

    fun setLeftHold(held: Boolean) {
        if (held && !isConnected) return
        if (isLeftHeld == held) return
        if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
        onLeftMouseHoldChange(held)
    }

    Column(
        modifier = Modifier
            .fillMaxSize()
            .padding(12.dp)
    ) {
        // Quick selection, screenshot, and pro tuning toolbar
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            val dragSelectInteraction = remember { MutableInteractionSource() }
            val dragSelectEnabled = isConnected || isLeftHeld
            val dragSelectContainer by animateColorAsState(
                targetValue = if (isLeftHeld) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.surfaceVariant,
                animationSpec = tween(SilentMotion.DURATION_STATE_MS),
                label = "dragSelectBg"
            )
            val dragSelectContent by animateColorAsState(
                targetValue = if (isLeftHeld) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onSurface,
                animationSpec = tween(SilentMotion.DURATION_STATE_MS),
                label = "dragSelectFg"
            )
            Button(
                onClick = { setLeftHold(!isLeftHeld) },
                enabled = dragSelectEnabled,
                interactionSource = dragSelectInteraction,
                modifier = Modifier
                    .weight(1.25f)
                    .height(42.dp)
                    .pressScale(dragSelectInteraction, pressedScale = 0.96f, enabled = dragSelectEnabled),
                shape = RoundedCornerShape(10.dp),
                colors = ButtonDefaults.buttonColors(
                    containerColor = dragSelectContainer,
                    contentColor = dragSelectContent
                ),
                contentPadding = PaddingValues(horizontal = 8.dp)
            ) {
                Text(
                    text = if (isLeftHeld) strings.tpHoldingLeftBtn else strings.tpDragSelectBtn,
                    fontSize = 13.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1
                )
            }

            val screenshotInteraction = remember { MutableInteractionSource() }
            OutlinedButton(
                onClick = {
                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    onSendKey("prtsc")
                },
                interactionSource = screenshotInteraction,
                modifier = Modifier
                    .weight(0.85f)
                    .height(42.dp)
                    .pressScale(screenshotInteraction, pressedScale = 0.96f),
                shape = RoundedCornerShape(10.dp),
                contentPadding = PaddingValues(horizontal = 8.dp)
            ) {
                Text(strings.tpScreenshotBtn, fontSize = 13.sp, fontWeight = FontWeight.Medium, maxLines = 1)
            }

            val tuneInteraction = remember { MutableInteractionSource() }
            val tuneBg by animateColorAsState(
                targetValue = if (showProTuningDeck) {
                    MaterialTheme.colorScheme.primaryContainer
                } else {
                    MaterialTheme.colorScheme.surface
                },
                animationSpec = tween(SilentMotion.DURATION_STATE_MS),
                label = "tuneBtnBg"
            )
            OutlinedButton(
                onClick = {
                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    showProTuningDeck = !showProTuningDeck
                },
                interactionSource = tuneInteraction,
                modifier = Modifier
                    .weight(1.05f)
                    .height(42.dp)
                    .pressScale(tuneInteraction, pressedScale = 0.96f),
                shape = RoundedCornerShape(10.dp),
                colors = ButtonDefaults.outlinedButtonColors(
                    containerColor = tuneBg,
                    contentColor = if (showProTuningDeck) {
                        MaterialTheme.colorScheme.onPrimaryContainer
                    } else {
                        MaterialTheme.colorScheme.primary
                    }
                ),
                border = BorderStroke(
                    width = if (showProTuningDeck) 1.5.dp else 1.dp,
                    color = if (showProTuningDeck) {
                        MaterialTheme.colorScheme.primary
                    } else {
                        MaterialTheme.colorScheme.outline.copy(alpha = 0.45f)
                    }
                ),
                contentPadding = PaddingValues(horizontal = 6.dp)
            ) {
                Text(
                    text = "${strings.tpTuning.proTuneBtn} ${String.format(Locale.US, "%.2fx", tuning.pointerSpeed)}",
                    fontSize = 12.sp,
                    fontWeight = FontWeight.SemiBold,
                    maxLines = 1
                )
            }
        }

        TrackpadSurface(
            sensitivity = tuning.toLegacySensitivity(),
            tuning = tuning,
            naturalScrolling = naturalScrolling,
            hiResScroll = hiResScroll,
            isHapticEnabled = isHapticEnabled,
            nativeTouchpadActive = nativeTouchpadActive,
            touchpadMaxCoord = touchpadMaxCoord,
            onMouseMove = onMouseMove,
            onMouseClick = { btn ->
                if (isLeftHeld && btn == "left") {
                    setLeftHold(false)
                } else {
                    onMouseClick(btn)
                }
            },
            onMouseScroll = onMouseScroll,
            onTouchpadFrame = onTouchpadFrame,
            onLeftMouseHoldChange = onLeftMouseHoldChange,
            onSendKey = onSendKey,
            isLeftHeld = isLeftHeld,
            minimalStyle = true,
            showEdgeGuardOverlay = showProTuningDeck,
            externalAutoRotationDeg = autoGravityDeg,
            onTouchingChanged = { isSurfaceTouchingRef[0] = it },
            modifier = Modifier
                .fillMaxWidth()
                .weight(1f),
            hintText = when {
                isLeftHeld -> strings.tpHoldingHint
                nativeTouchpadActive -> strings.tpNativeHint
                else -> strings.tpDefaultHint
            }
        )

        AnimatedVisibility(
            visible = showProTuningDeck,
            enter = SilentMotion.expandSectionTransition(),
            exit = SilentMotion.collapseSectionTransition()
        ) {
            ProTrackpadTuningDeck(
                tuning = tuning,
                isHapticEnabled = isHapticEnabled,
                onTuningChange = onTuningChange,
                onTuningChangeFinished = onTuningChangeFinished,
                onReset = onResetTuning,
                onClose = { showProTuningDeck = false },
                modifier = Modifier.padding(top = 8.dp),
                liveAutoRotationDeg = autoGravityDeg
            )
        }

        Spacer(modifier = Modifier.height(10.dp))

        // Mouse Buttons
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .height(60.dp),
            horizontalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            val leftBtnInteraction = remember { MutableInteractionSource() }
            val leftBtnContainer by animateColorAsState(
                targetValue = if (isLeftHeld) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.primaryContainer,
                animationSpec = tween(SilentMotion.DURATION_STATE_MS),
                label = "leftBtnBg"
            )
            val leftBtnContent by animateColorAsState(
                targetValue = if (isLeftHeld) MaterialTheme.colorScheme.onPrimary else MaterialTheme.colorScheme.onPrimaryContainer,
                animationSpec = tween(SilentMotion.DURATION_STATE_MS),
                label = "leftBtnFg"
            )
            Button(
                onClick = {
                    if (isLeftHeld) {
                        setLeftHold(false)
                    } else {
                        if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                        onMouseClick("left")
                    }
                },
                interactionSource = leftBtnInteraction,
                modifier = Modifier
                    .weight(1f)
                    .fillMaxHeight()
                    .pressScale(leftBtnInteraction, pressedScale = 0.96f),
                shape = RoundedCornerShape(12.dp),
                colors = ButtonDefaults.buttonColors(containerColor = leftBtnContainer)
            ) {
                Text(
                    text = if (isLeftHeld) strings.tpReleaseLeftBtn else strings.tpLeftBtn,
                    fontWeight = FontWeight.Bold,
                    color = leftBtnContent
                )
            }

            val rightBtnInteraction = remember { MutableInteractionSource() }
            Button(
                onClick = {
                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    onMouseClick("right")
                },
                interactionSource = rightBtnInteraction,
                modifier = Modifier
                    .weight(1f)
                    .fillMaxHeight()
                    .pressScale(rightBtnInteraction, pressedScale = 0.96f),
                shape = RoundedCornerShape(12.dp),
                colors = ButtonDefaults.buttonColors(containerColor = MaterialTheme.colorScheme.secondaryContainer)
            ) {
                Text(strings.tpRightBtn, fontWeight = FontWeight.Bold, color = MaterialTheme.colorScheme.onSecondaryContainer)
            }
        }
    }
}

