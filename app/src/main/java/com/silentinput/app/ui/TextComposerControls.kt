package com.silentinput.app.ui

import android.graphics.Rect
import android.os.SystemClock
import android.view.HapticFeedbackConstants
import android.view.ViewTreeObserver
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.animateDpAsState
import androidx.compose.animation.core.tween
import androidx.compose.animation.expandVertically
import androidx.compose.animation.fadeIn
import androidx.compose.animation.fadeOut
import androidx.compose.animation.scaleIn
import androidx.compose.animation.scaleOut
import androidx.compose.animation.shrinkVertically
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.ExperimentalFoundationApi
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.clickable
import androidx.compose.foundation.combinedClickable
import androidx.compose.foundation.gestures.snapping.rememberSnapFlingBehavior
import androidx.compose.foundation.horizontalScroll
import androidx.compose.foundation.indication
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.lazy.LazyRow
import androidx.compose.foundation.lazy.items
import androidx.compose.foundation.lazy.itemsIndexed
import androidx.compose.foundation.lazy.rememberLazyListState
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.text.KeyboardOptions
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.KeyboardReturn
import androidx.compose.material.icons.automirrored.filled.Send
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.ContentPaste
import androidx.compose.material.icons.filled.Keyboard
import androidx.compose.material.icons.filled.Visibility
import androidx.compose.material.icons.filled.VisibilityOff
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.draw.clipToBounds
import androidx.compose.ui.focus.FocusRequester
import androidx.compose.ui.focus.focusRequester
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalSoftwareKeyboardController
import androidx.compose.ui.platform.LocalView
import androidx.compose.ui.semantics.Role
import androidx.compose.ui.semantics.onClick
import androidx.compose.ui.semantics.role
import androidx.compose.ui.semantics.semantics
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.input.KeyboardType
import androidx.compose.ui.text.input.PasswordVisualTransformation
import androidx.compose.ui.text.input.VisualTransformation
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import androidx.core.view.ViewCompat
import androidx.core.view.WindowInsetsCompat
import com.silentinput.app.model.ImeSwitchShortcut
import com.silentinput.app.model.NativeTouchpadMapper
import com.silentinput.app.model.QuickEditKeys
import com.silentinput.app.model.TouchpadContact
import com.silentinput.app.model.TrackpadTuningConfig
import com.silentinput.app.ui.theme.SilentMotion
import com.silentinput.app.ui.theme.pressScale

@OptIn(ExperimentalFoundationApi::class)

@Composable
internal fun rememberIsImeVisible(): Boolean {
    val view = LocalView.current
    var isImeVisible by remember { mutableStateOf(false) }

    DisposableEffect(view) {
        fun checkImeVisible(): Boolean {
            val insets = ViewCompat.getRootWindowInsets(view)
            val imeFromInsets = insets?.isVisible(WindowInsetsCompat.Type.ime()) == true
            val rect = Rect()
            view.getWindowVisibleDisplayFrame(rect)
            val rootHeight = view.rootView.height
            val imeFromResize = rootHeight > 0 && (rootHeight - rect.bottom) > rootHeight * 0.18f
            return imeFromInsets || imeFromResize
        }

        isImeVisible = checkImeVisible()
        val listener = ViewTreeObserver.OnGlobalLayoutListener {
            val visible = checkImeVisible()
            if (isImeVisible != visible) {
                isImeVisible = visible
            }
        }
        view.viewTreeObserver.addOnGlobalLayoutListener(listener)
        onDispose {
            view.viewTreeObserver.removeOnGlobalLayoutListener(listener)
        }
    }

    return isImeVisible
}

@Composable
internal fun ConnectedModeSegment(
    label: String,
    selected: Boolean,
    onClick: () -> Unit
) {
    val interactionSource = remember { MutableInteractionSource() }
    val bg by animateColorAsState(
        targetValue = if (selected) MaterialTheme.colorScheme.surface else Color.Transparent,
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "modeSegBg"
    )
    val fg by animateColorAsState(
        targetValue = if (selected) MaterialTheme.colorScheme.primary else MaterialTheme.colorScheme.onSurfaceVariant,
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "modeSegFg"
    )
    Surface(
        modifier = Modifier
            .clip(CircleShape)
            .clickable(
                interactionSource = interactionSource,
                indication = LocalIndication.current,
                onClick = onClick
            ),
        shape = CircleShape,
        color = bg,
        shadowElevation = if (selected) 1.dp else 0.dp,
        border = if (selected) {
            BorderStroke(0.5.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.20f))
        } else {
            null
        }
    ) {
        Text(
            text = label,
            fontSize = 12.sp,
            fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Medium,
            color = fg,
            maxLines = 1,
            modifier = Modifier.padding(horizontal = 11.dp, vertical = 6.dp)
        )
    }
}

@Composable
internal fun TonalOptionTogglePill(
    label: String,
    checked: Boolean,
    onToggle: () -> Unit
) {
    val interactionSource = remember { MutableInteractionSource() }
    val bg by animateColorAsState(
        targetValue = if (checked) {
            MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.85f)
        } else {
            MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f)
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "optPillBg"
    )
    val fg by animateColorAsState(
        targetValue = if (checked) MaterialTheme.colorScheme.onPrimaryContainer else MaterialTheme.colorScheme.onSurfaceVariant,
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "optPillFg"
    )
    val borderColor by animateColorAsState(
        targetValue = if (checked) {
            MaterialTheme.colorScheme.primary.copy(alpha = 0.35f)
        } else {
            MaterialTheme.colorScheme.outline.copy(alpha = 0.18f)
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "optPillBorder"
    )
    Surface(
        modifier = Modifier
            .height(30.dp)
            .clip(CircleShape)
            .pressScale(interactionSource, pressedScale = 0.95f)
            .clickable(
                interactionSource = interactionSource,
                indication = LocalIndication.current,
                onClick = onToggle
            )
            .animateContentSize(animationSpec = tween(150)),
        shape = CircleShape,
        color = bg,
        border = BorderStroke(1.dp, borderColor)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(3.dp)
        ) {
            if (checked) {
                Icon(
                    imageVector = Icons.Default.Check,
                    contentDescription = null,
                    tint = fg,
                    modifier = Modifier.size(12.dp)
                )
            }
            Text(
                text = label,
                fontSize = 11.5.sp,
                fontWeight = if (checked) FontWeight.SemiBold else FontWeight.Normal,
                color = fg,
                maxLines = 1
            )
        }
    }
}

@Composable
internal fun TonalActionEditKey(
    label: String,
    modifier: Modifier = Modifier,
    horizontalPadding: androidx.compose.ui.unit.Dp = 0.dp,
    height: androidx.compose.ui.unit.Dp = 38.dp,
    cornerRadius: androidx.compose.ui.unit.Dp = 10.dp,
    containerColor: Color,
    contentColor: Color,
    border: BorderStroke? = null,
    onClick: () -> Unit
) {
    val shape = RoundedCornerShape(cornerRadius)
    val interactionSource = remember { MutableInteractionSource() }
    Surface(
        modifier = modifier
            .height(height)
            .pressScale(interactionSource, pressedScale = 0.94f)
            .clip(shape)
            .clickable(
                interactionSource = interactionSource,
                indication = LocalIndication.current,
                onClick = onClick
            ),
        shape = shape,
        color = containerColor,
        border = border
    ) {
        Box(
            modifier = Modifier
                .height(height)
                .padding(horizontal = horizontalPadding),
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = label,
                fontSize = 12.sp,
                fontWeight = FontWeight.Medium,
                color = contentColor,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@Composable
internal fun RepeatableEditKey(
    label: String,
    modifier: Modifier = Modifier,
    horizontalPadding: androidx.compose.ui.unit.Dp = 0.dp,
    height: androidx.compose.ui.unit.Dp = 38.dp,
    cornerRadius: androidx.compose.ui.unit.Dp = 10.dp,
    fontSize: androidx.compose.ui.unit.TextUnit = 12.sp,
    fontWeight: FontWeight = FontWeight.SemiBold,
    containerColor: Color,
    contentColor: Color,
    border: BorderStroke? = null,
    onRepeat: () -> Unit
) {
    val shape = RoundedCornerShape(cornerRadius)
    val interactionSource = remember { MutableInteractionSource() }
    Surface(
        modifier = modifier
            .height(height)
            .pressScale(interactionSource, pressedScale = 0.94f)
            .clip(shape)
            .semantics(mergeDescendants = true) {
                role = Role.Button
                onClick { onRepeat(); true }
            }
            .indication(interactionSource, LocalIndication.current)
            .repeatOnPress(
                interactionSource = interactionSource,
                cancelOnDrag = true,
                onRepeat = onRepeat
            ),
        shape = shape,
        color = containerColor,
        border = border
    ) {
        Box(
            modifier = Modifier
                .height(height)
                .padding(horizontal = horizontalPadding),
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = label,
                fontSize = fontSize,
                fontWeight = fontWeight,
                color = contentColor,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
        }
    }
}

@OptIn(ExperimentalFoundationApi::class)
@Composable
internal fun ImeSwitchMenuButton(
    label: String,
    activeImeShortcut: String,
    modifier: Modifier = Modifier,
    containerColor: Color,
    contentColor: Color,
    border: BorderStroke? = null,
    horizontalPadding: androidx.compose.ui.unit.Dp,
    verticalPadding: androidx.compose.ui.unit.Dp = 0.dp,
    height: androidx.compose.ui.unit.Dp? = null,
    cornerRadius: androidx.compose.ui.unit.Dp,
    fontSize: androidx.compose.ui.unit.TextUnit,
    fontWeight: FontWeight,
    settingsLabel: String,
    isHapticEnabled: Boolean,
    onSendKey: (String) -> Unit,
    onImeSwitchKeyChange: (String) -> Unit,
    onOpenSettings: () -> Unit
) {
    val view = LocalView.current
    var showImeMenu by remember { mutableStateOf(false) }
    val interactionSource = remember { MutableInteractionSource() }
    val shape = RoundedCornerShape(cornerRadius)
    val surfaceModifier = Modifier
        .then(if (height != null) Modifier.height(height) else Modifier)
        .clip(shape)
        .pressScale(interactionSource, pressedScale = 0.95f)
        .combinedClickable(
            interactionSource = interactionSource,
            indication = LocalIndication.current,
            onClick = { onSendKey(activeImeShortcut) },
            onLongClick = {
                if (isHapticEnabled) {
                    view.performHapticFeedback(HapticFeedbackConstants.LONG_PRESS)
                }
                showImeMenu = true
            }
        )

    Box(modifier = modifier, propagateMinConstraints = true) {
        Surface(
            modifier = surfaceModifier,
            shape = shape,
            color = containerColor,
            border = border
        ) {
            Box(
                modifier = Modifier.padding(horizontal = horizontalPadding, vertical = verticalPadding),
                contentAlignment = Alignment.Center
            ) {
                Text(
                    text = label,
                    fontSize = fontSize,
                    fontWeight = fontWeight,
                    color = contentColor,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
        }
        DropdownMenu(
            expanded = showImeMenu,
            onDismissRequest = { showImeMenu = false }
        ) {
            ImeSwitchShortcut.PRESETS.forEach { preset ->
                val isSelected = ImeSwitchShortcut.normalize(activeImeShortcut) == preset
                DropdownMenuItem(
                    text = {
                        Text(
                            text = ImeSwitchShortcut.formatLabel(preset),
                            fontWeight = if (isSelected) FontWeight.Bold else FontWeight.Normal
                        )
                    },
                    onClick = {
                        onImeSwitchKeyChange(preset)
                        showImeMenu = false
                    }
                )
            }
            DropdownMenuItem(
                text = { Text(settingsLabel) },
                onClick = {
                    showImeMenu = false
                    onOpenSettings()
                }
            )
        }
    }
}
