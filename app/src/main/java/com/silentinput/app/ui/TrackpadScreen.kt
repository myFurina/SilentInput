package com.silentinput.app.ui

import android.os.Build
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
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
    hiResScroll: Boolean = false,
    isHapticEnabled: Boolean = false,
    isConnected: Boolean = true,
    isLeftHeld: Boolean = false,
    heldModifiers: Set<String> = emptySet(),
    nativeTouchpadActive: Boolean = false,
    touchpadMaxCoord: Int = NativeTouchpadMapper.LEGACY_MAX_COORD,
    onMouseMove: (dx: Float, dy: Float) -> Unit,
    onMouseClick: (button: String) -> Unit,
    onMouseScroll: (wheel: Float, hwheel: Float) -> Unit,
    onTouchpadFrame: (List<TouchpadContact>, Boolean, Long) -> Unit = { _, _, _ -> },
    onLeftMouseHoldChange: (Boolean) -> Unit = {},
    onToggleModifierHold: (String) -> Unit = {},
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
        // Unified quick modifiers, drag selection, screenshot, and pro tuning toolbar
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .padding(bottom = 10.dp),
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            val ctrlHeld = "ctrl" in heldModifiers
            val shiftHeld = "shift" in heldModifiers
            val dragSelectEnabled = isConnected || isLeftHeld

            TrackpadToolbarButton(
                label = "Ctrl",
                active = ctrlHeld,
                enabled = isConnected || ctrlHeld,
                modifier = Modifier.weight(0.62f),
                onClick = {
                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    onToggleModifierHold("ctrl")
                }
            )
            TrackpadToolbarButton(
                label = "Shift",
                active = shiftHeld,
                enabled = isConnected || shiftHeld,
                modifier = Modifier.weight(0.68f),
                onClick = {
                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    onToggleModifierHold("shift")
                }
            )
            TrackpadToolbarButton(
                label = if (isLeftHeld) strings.tpHoldingLeftBtn else strings.tpDragSelectBtn,
                active = isLeftHeld,
                enabled = dragSelectEnabled,
                modifier = Modifier.weight(1.05f),
                onClick = { setLeftHold(!isLeftHeld) }
            )
            TrackpadToolbarButton(
                label = strings.tpScreenshotBtn,
                active = false,
                enabled = true,
                modifier = Modifier.weight(0.72f),
                onClick = {
                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    onSendKey("prtsc")
                }
            )
            TrackpadToolbarButton(
                label = "${strings.tpTuning.proTuneBtn} ${String.format(Locale.US, "%.2fx", tuning.pointerSpeed)}",
                active = showProTuningDeck,
                enabled = true,
                modifier = Modifier.weight(1.15f),
                onClick = {
                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    showProTuningDeck = !showProTuningDeck
                }
            )
        }

        TrackpadSurface(
            sensitivity = tuning.toLegacySensitivity(),
            tuning = tuning,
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

        // Unified Laptop-Style Split Mouse Click Bar
        val leftBtnInteraction = remember { MutableInteractionSource() }
        val rightBtnInteraction = remember { MutableInteractionSource() }
        val leftHalfBg by animateColorAsState(
            targetValue = if (isLeftHeld) {
                MaterialTheme.colorScheme.primary
            } else {
                Color.Transparent
            },
            animationSpec = tween(SilentMotion.DURATION_STATE_MS),
            label = "leftSplitBg"
        )
        val leftHalfFg by animateColorAsState(
            targetValue = if (isLeftHeld) {
                MaterialTheme.colorScheme.onPrimary
            } else {
                MaterialTheme.colorScheme.onSurface
            },
            animationSpec = tween(SilentMotion.DURATION_STATE_MS),
            label = "leftSplitFg"
        )
        val clickBarShape = RoundedCornerShape(14.dp)
        Surface(
            modifier = Modifier
                .fillMaxWidth()
                .height(58.dp),
            shape = clickBarShape,
            color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.62f),
            border = BorderStroke(
                width = if (isLeftHeld) 1.5.dp else 1.dp,
                color = if (isLeftHeld) {
                    MaterialTheme.colorScheme.primary.copy(alpha = 0.65f)
                } else {
                    MaterialTheme.colorScheme.outline.copy(alpha = 0.24f)
                }
            )
        ) {
            Row(
                modifier = Modifier.fillMaxSize(),
                verticalAlignment = Alignment.CenterVertically
            ) {
                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .pressScale(leftBtnInteraction, pressedScale = 0.97f)
                        .background(leftHalfBg)
                        .clickable(
                            interactionSource = leftBtnInteraction,
                            indication = LocalIndication.current,
                            onClick = {
                                if (isLeftHeld) {
                                    setLeftHold(false)
                                } else {
                                    if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                                    onMouseClick("left")
                                }
                            }
                        )
                        .padding(horizontal = 10.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        text = if (isLeftHeld) strings.tpReleaseLeftBtn else strings.tpLeftBtn,
                        fontSize = 14.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = leftHalfFg,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }

                Box(
                    modifier = Modifier
                        .width(1.dp)
                        .fillMaxHeight(0.54f)
                        .background(MaterialTheme.colorScheme.outline.copy(alpha = 0.28f))
                )

                Box(
                    modifier = Modifier
                        .weight(1f)
                        .fillMaxHeight()
                        .pressScale(rightBtnInteraction, pressedScale = 0.97f)
                        .clickable(
                            interactionSource = rightBtnInteraction,
                            indication = LocalIndication.current,
                            onClick = {
                                if (isHapticEnabled) view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                                onMouseClick("right")
                            }
                        )
                        .padding(horizontal = 10.dp),
                    contentAlignment = Alignment.Center
                ) {
                    Text(
                        text = strings.tpRightBtn,
                        fontSize = 14.sp,
                        fontWeight = FontWeight.SemiBold,
                        color = MaterialTheme.colorScheme.onSurface,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                }
            }
        }
    }
}

@Composable
private fun TrackpadToolbarButton(
    label: String,
    active: Boolean,
    enabled: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val interactionSource = remember { MutableInteractionSource() }
    val bgColor by animateColorAsState(
        targetValue = if (active) {
            MaterialTheme.colorScheme.primaryContainer
        } else {
            MaterialTheme.colorScheme.surface
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "toolbarBtnBg"
    )
    val fgColor by animateColorAsState(
        targetValue = if (active) {
            MaterialTheme.colorScheme.onPrimaryContainer
        } else {
            MaterialTheme.colorScheme.onSurface
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "toolbarBtnFg"
    )
    val borderColor by animateColorAsState(
        targetValue = if (active) {
            MaterialTheme.colorScheme.primary
        } else {
            MaterialTheme.colorScheme.outline.copy(alpha = 0.24f)
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "toolbarBtnBorder"
    )
    OutlinedButton(
        onClick = onClick,
        enabled = enabled,
        interactionSource = interactionSource,
        modifier = modifier
            .height(38.dp)
            .pressScale(interactionSource, pressedScale = 0.96f, enabled = enabled),
        shape = RoundedCornerShape(10.dp),
        colors = ButtonDefaults.outlinedButtonColors(
            containerColor = bgColor,
            contentColor = fgColor,
            disabledContainerColor = MaterialTheme.colorScheme.surface.copy(alpha = 0.55f),
            disabledContentColor = MaterialTheme.colorScheme.onSurface.copy(alpha = 0.38f)
        ),
        border = BorderStroke(if (active) 1.25.dp else 1.dp, borderColor),
        contentPadding = PaddingValues(horizontal = 4.dp)
    ) {
        Text(
            text = label,
            fontSize = 12.sp,
            fontWeight = if (active) FontWeight.SemiBold else FontWeight.Medium,
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
    }
}

