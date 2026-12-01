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
fun TextSenderScreen(
    isConnected: Boolean,
    isHapticEnabled: Boolean = false,
    supportsUnicodeDirectTyping: Boolean = true,
    supportsHiResWheel: Boolean = false,
    nativeTouchpadActive: Boolean = false,
    inputText: String,
    onInputTextChange: (String) -> Unit,
    passwordText: String = "",
    onPasswordTextChange: (String) -> Unit = {},
    targetMode: String,
    onTargetModeChange: (String) -> Unit,
    clearOnSend: Boolean,
    onClearOnSendChange: (Boolean) -> Unit,
    enterOnSend: Boolean,
    onEnterOnSendChange: (Boolean) -> Unit,
    snippets: List<String>,
    quickEditKeys: List<String> = QuickEditKeys.DEFAULT_IDS,
    showSnippets: Boolean = true,
    showInlineTrackpad: Boolean = true,
    trackpadSensitivity: Float = 0.6f,
    trackpadTuning: TrackpadTuningConfig = TrackpadTuningConfig.fromLegacySensitivity(trackpadSensitivity),
    touchpadMaxCoord: Int = NativeTouchpadMapper.LEGACY_MAX_COORD,
    naturalScrolling: Boolean = true,
    imeSwitchKey: String = ImeSwitchShortcut.DEFAULT,
    onImeSwitchKeyChange: (String) -> Unit = {},
    onSendText: (String) -> Unit,
    onSendKey: (String) -> Unit,
    onMouseMove: (dx: Float, dy: Float) -> Unit,
    onMouseClick: (button: String) -> Unit,
    onMouseScroll: (wheel: Float, hwheel: Float) -> Unit,
    onTouchpadFrame: (List<TouchpadContact>, Boolean, Long) -> Unit = { _, _, _ -> },
    onLeftMouseHoldChange: (Boolean) -> Unit = {},
    onPullPcClipboard: () -> Unit = {},
    onOpenSettings: () -> Unit = {}
) {
    val view = LocalView.current
    val strings = LocalAppStrings.current
    val isImeVisible = rememberIsImeVisible()

    DisposableEffect(view) {
        view.isSoundEffectsEnabled = false
        onDispose {}
    }

    fun sendKey(keyName: String) {
        if (isHapticEnabled) {
            view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
        }
        onSendKey(keyName)
    }

    var lastSendTimestamp by remember { mutableLongStateOf(0L) }
    fun sendText(text: String) {
        val now = SystemClock.elapsedRealtime()
        if (now - lastSendTimestamp < 200L) return
        lastSendTimestamp = now
        if (text.isBlank() || text.length > 300_000) return
        if (isHapticEnabled) {
            view.performHapticFeedback(HapticFeedbackConstants.CONFIRM)
        }
        onSendText(text)
    }

    BoxWithConstraints(modifier = Modifier.fillMaxSize()) {
        val containerHeight = maxHeight
        val showTrackpadArea = showInlineTrackpad && !isImeVisible && containerHeight >= 520.dp
        val targetMaxHeight = if (showTrackpadArea) {
            (containerHeight - 150.dp).coerceAtLeast(180.dp)
        } else {
            containerHeight
        }
        val animatedMaxHeight by animateDpAsState(
            targetValue = targetMaxHeight,
            animationSpec = tween(220, easing = FastOutSlowInEasing),
            label = "textEditorAreaMaxHeight"
        )

        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 14.dp, vertical = 10.dp),
            verticalArrangement = Arrangement.spacedBy(10.dp)
        ) {
            Column(
                modifier = Modifier
                    .fillMaxWidth()
                    .heightIn(max = animatedMaxHeight)
                    .verticalScroll(rememberScrollState()),
                verticalArrangement = Arrangement.spacedBy(10.dp)
            ) {
                val isPasswordMode = targetMode == "keys"
                val activeText = if (isPasswordMode) passwordText else inputText
                val onActiveTextChange = if (isPasswordMode) onPasswordTextChange else onInputTextChange
                var passwordVisible by remember(targetMode) { mutableStateOf(false) }
                var allowUnicodeKeyboard by remember(targetMode) { mutableStateOf(false) }
                var keyboardRestartTick by remember { mutableIntStateOf(0) }
                val editorFocusRequester = remember { FocusRequester() }
                val softwareKeyboardController = LocalSoftwareKeyboardController.current
                LaunchedEffect(keyboardRestartTick) {
                    if (keyboardRestartTick > 0) {
                        editorFocusRequester.requestFocus()
                        softwareKeyboardController?.show()
                    }
                }
                var pendingSwitchMode by remember { mutableStateOf<String?>(null) }

                fun requestModeSwitch(nextMode: String) {
                    if (nextMode == targetMode) return
                    if (isPasswordMode && passwordText.isNotEmpty()) {
                        pendingSwitchMode = nextMode
                    } else {
                        onTargetModeChange(nextMode)
                    }
                }

                pendingSwitchMode?.let { pendingNext ->
                    AlertDialog(
                        onDismissRequest = { pendingSwitchMode = null },
                        title = { Text(strings.txtPasswordLeaveTitle) },
                        text = { Text(strings.txtPasswordLeaveMessage) },
                        confirmButton = {
                            TextButton(
                                onClick = {
                                    pendingSwitchMode = null
                                    onPasswordTextChange("")
                                    onTargetModeChange(pendingNext)
                                }
                            ) {
                                Text(strings.txtPasswordLeaveConfirm)
                            }
                        },
                        dismissButton = {
                            TextButton(onClick = { pendingSwitchMode = null }) {
                                Text(strings.txtPasswordLeaveCancel)
                            }
                        }
                    )
                }

                val nonAsciiCount = remember(activeText, isPasswordMode) {
                    if (!isPasswordMode) {
                        0
                    } else {
                        activeText.count { ch ->
                            ch != '\n' && ch != '\r' && ch != '\t' && ch.code !in 0x20..0x7E
                        }
                    }
                }
                val hasDirectHeadlessError =
                    isPasswordMode && !supportsUnicodeDirectTyping && nonAsciiCount > 0
                val hasDirectLargeUnicodeWarning =
                    isPasswordMode && supportsUnicodeDirectTyping && nonAsciiCount > 60
                val isTextTooLong = activeText.length > 300_000
                val sendEnabled = activeText.isNotBlank() && isConnected && !hasDirectHeadlessError && !isTextTooLong

                // Card 1: Unified M3 Expressive Composer Surface (Input + 1-Tap Mode + Options + Primary CTA)
                Surface(
                    modifier = Modifier.fillMaxWidth(),
                    shape = RoundedCornerShape(20.dp),
                    color = MaterialTheme.colorScheme.surface
                ) {
                    Column(
                        modifier = Modifier.padding(horizontal = 12.dp, vertical = 10.dp),
                        verticalArrangement = Arrangement.spacedBy(10.dp)
                    ) {
                        key(isPasswordMode, allowUnicodeKeyboard) {
                            TextField(
                                value = activeText,
                                onValueChange = onActiveTextChange,
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .heightIn(min = 84.dp, max = 148.dp)
                                    .focusRequester(editorFocusRequester),
                                placeholder = {
                                    Text(
                                        text = if (isPasswordMode) strings.txtPasswordPlaceholder else strings.txtPlaceholder,
                                        color = MaterialTheme.colorScheme.onSurfaceVariant.copy(alpha = 0.7f)
                                    )
                                },
                                isError = hasDirectHeadlessError || isTextTooLong,
                                supportingText = if (isTextTooLong || hasDirectHeadlessError || hasDirectLargeUnicodeWarning) {
                                    {
                                        val msg = when {
                                            isTextTooLong -> strings.txtTextTooLongError(300_000)
                                            hasDirectHeadlessError -> strings.txtDirectHeadlessUnsupportedError
                                            else -> strings.txtDirectLargeUnicodeWarning(nonAsciiCount)
                                        }
                                        Text(
                                            text = msg,
                                            style = MaterialTheme.typography.bodySmall,
                                            color = if (hasDirectHeadlessError || isTextTooLong) {
                                                MaterialTheme.colorScheme.error
                                            } else {
                                                MaterialTheme.colorScheme.onSurfaceVariant
                                            }
                                        )
                                    }
                                } else {
                                    null
                                },
                                visualTransformation = if (isPasswordMode && !passwordVisible) {
                                    PasswordVisualTransformation()
                                } else {
                                    VisualTransformation.None
                                },
                                keyboardOptions = KeyboardOptions(
                                    keyboardType = if (isPasswordMode && !allowUnicodeKeyboard) {
                                        KeyboardType.Password
                                    } else {
                                        KeyboardType.Text
                                    }
                                ),
                                trailingIcon = {
                                    Row(
                                        horizontalArrangement = Arrangement.spacedBy(2.dp),
                                        verticalAlignment = Alignment.CenterVertically
                                    ) {
                                        if (isPasswordMode) {
                                            IconButton(
                                                onClick = {
                                                    if (isHapticEnabled) {
                                                        view.performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                                                    }
                                                    allowUnicodeKeyboard = !allowUnicodeKeyboard
                                                    keyboardRestartTick++
                                                }
                                            ) {
                                                Icon(
                                                    imageVector = Icons.Default.Keyboard,
                                                    contentDescription = if (allowUnicodeKeyboard) {
                                                        strings.txtPasswordKeyboardSafeDesc
                                                    } else {
                                                        strings.txtPasswordKeyboardAllowUnicodeDesc
                                                    },
                                                    tint = if (allowUnicodeKeyboard) {
                                                        MaterialTheme.colorScheme.primary
                                                    } else {
                                                        MaterialTheme.colorScheme.onSurfaceVariant
                                                    },
                                                    modifier = Modifier.size(18.dp)
                                                )
                                            }
                                            IconButton(onClick = { passwordVisible = !passwordVisible }) {
                                                Icon(
                                                    imageVector = if (passwordVisible) Icons.Default.VisibilityOff else Icons.Default.Visibility,
                                                    contentDescription = if (passwordVisible) strings.txtPasswordHideDesc else strings.txtPasswordShowDesc,
                                                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                                    modifier = Modifier.size(18.dp)
                                                )
                                            }
                                        }
                                        AnimatedVisibility(
                                            visible = activeText.isNotEmpty(),
                                            enter = fadeIn(tween(150)) + scaleIn(initialScale = 0.7f, animationSpec = tween(150)),
                                            exit = fadeOut(tween(110)) + scaleOut(targetScale = 0.7f, animationSpec = tween(110))
                                        ) {
                                            IconButton(onClick = { onActiveTextChange("") }) {
                                                Icon(
                                                    Icons.Default.Close,
                                                    contentDescription = strings.txtClearInputDesc,
                                                    tint = MaterialTheme.colorScheme.onSurfaceVariant,
                                                    modifier = Modifier.size(18.dp)
                                                )
                                            }
                                        }
                                    }
                                },
                                colors = TextFieldDefaults.colors(
                                    focusedContainerColor = Color.Transparent,
                                    unfocusedContainerColor = Color.Transparent,
                                    disabledContainerColor = Color.Transparent,
                                    errorContainerColor = Color.Transparent,
                                    focusedIndicatorColor = Color.Transparent,
                                    unfocusedIndicatorColor = Color.Transparent,
                                    disabledIndicatorColor = Color.Transparent,
                                    errorIndicatorColor = Color.Transparent
                                )
                            )
                        }

                        // Inline Control Row: 1-Tap Connected Pill Group + Soft Tonal Toggle Pills
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.SpaceBetween,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Surface(
                                shape = RoundedCornerShape(14.dp),
                                color = MaterialTheme.colorScheme.surfaceVariant,
                                modifier = Modifier.horizontalScroll(rememberScrollState())
                            ) {
                                Row(
                                    modifier = Modifier.padding(3.dp),
                                    horizontalArrangement = Arrangement.spacedBy(2.dp),
                                    verticalAlignment = Alignment.CenterVertically
                                ) {
                                    ConnectedModeSegment(
                                        label = strings.txtTargetTerminal,
                                        selected = targetMode == "terminal",
                                        onClick = { requestModeSwitch("terminal") }
                                    )
                                    ConnectedModeSegment(
                                        label = strings.txtTargetApp,
                                        selected = targetMode == "gui",
                                        onClick = { requestModeSwitch("gui") }
                                    )
                                    ConnectedModeSegment(
                                        label = strings.txtTargetDirect,
                                        selected = targetMode == "keys",
                                        onClick = { requestModeSwitch("keys") }
                                    )
                                }
                            }

                            Spacer(modifier = Modifier.width(6.dp))

                            Row(
                                horizontalArrangement = Arrangement.spacedBy(6.dp),
                                verticalAlignment = Alignment.CenterVertically
                            ) {
                                TonalOptionTogglePill(
                                    label = strings.txtOptionEnter,
                                    checked = enterOnSend,
                                    onToggle = { onEnterOnSendChange(!enterOnSend) }
                                )
                                if (isPasswordMode) {
                                    ImeSwitchMenuButton(
                                        label = strings.txtPasswordImeBtn,
                                        activeImeShortcut = imeSwitchKey.ifBlank { ImeSwitchShortcut.DEFAULT },
                                        containerColor = MaterialTheme.colorScheme.surfaceVariant,
                                        contentColor = MaterialTheme.colorScheme.onSurfaceVariant,
                                        horizontalPadding = 9.dp,
                                        verticalPadding = 6.dp,
                                        cornerRadius = 11.dp,
                                        fontSize = 11.sp,
                                        fontWeight = FontWeight.Normal,
                                        settingsLabel = strings.imeSwitchQuickMenuSettings,
                                        isHapticEnabled = isHapticEnabled,
                                        onSendKey = { sendKey(it) },
                                        onImeSwitchKeyChange = onImeSwitchKeyChange,
                                        onOpenSettings = onOpenSettings
                                    )
                                } else {
                                    TonalOptionTogglePill(
                                        label = strings.txtOptionClear,
                                        checked = clearOnSend,
                                        onToggle = { onClearOnSendChange(!clearOnSend) }
                                    )
                                }
                            }
                        }

                        // Action Row: Primary Send CTA + Secondary Pull PC Clipboard
                        val sendInteraction = remember { MutableInteractionSource() }
                        Row(
                            modifier = Modifier.fillMaxWidth(),
                            horizontalArrangement = Arrangement.spacedBy(8.dp),
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            FilledTonalButton(
                                onClick = onPullPcClipboard,
                                enabled = isConnected,
                                modifier = Modifier.height(46.dp),
                                shape = RoundedCornerShape(14.dp),
                                contentPadding = PaddingValues(horizontal = 12.dp)
                            ) {
                                Icon(
                                    Icons.Default.ContentPaste,
                                    contentDescription = null,
                                    modifier = Modifier.size(16.dp)
                                )
                                Spacer(modifier = Modifier.width(6.dp))
                                Text(
                                    text = strings.clipboardPull.pullBtn,
                                    fontSize = 13.sp,
                                    fontWeight = FontWeight.Medium,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis
                                )
                            }

                            Button(
                                onClick = { sendText(activeText) },
                                enabled = sendEnabled,
                                interactionSource = sendInteraction,
                                modifier = Modifier
                                    .weight(1f)
                                    .height(46.dp)
                                    .pressScale(sendInteraction, pressedScale = 0.97f, enabled = sendEnabled),
                                shape = RoundedCornerShape(14.dp)
                            ) {
                                Icon(
                                    Icons.AutoMirrored.Filled.Send,
                                    contentDescription = null,
                                    modifier = Modifier.size(17.dp)
                                )
                                Spacer(modifier = Modifier.width(8.dp))
                                Text(strings.txtSendToPc, fontSize = 15.sp, fontWeight = FontWeight.SemiBold)
                            }
                        }
                    }
                }

                // Quick Snippets Strip (hidden in Password mode to avoid accidental append)
                AnimatedVisibility(
                    visible = showSnippets && !isPasswordMode,
                    enter = fadeIn(tween(180)) + expandVertically(),
                    exit = fadeOut(tween(140)) + shrinkVertically()
                ) {
                    val snippetsListState = rememberLazyListState()
                    val snippetsFling = rememberSnapFlingBehavior(lazyListState = snippetsListState)
                    LazyRow(
                        state = snippetsListState,
                        flingBehavior = snippetsFling,
                        modifier = Modifier
                            .fillMaxWidth()
                            .clipToBounds(),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalAlignment = Alignment.CenterVertically
                    ) {
                        itemsIndexed(
                            items = snippets,
                            key = { index, snippet -> "${index}_$snippet" }
                        ) { _, snippet ->
                            Surface(
                                modifier = Modifier
                                    .clip(RoundedCornerShape(12.dp))
                                    .clickable { onInputTextChange(inputText + snippet) },
                                shape = RoundedCornerShape(12.dp),
                                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.72f)
                            ) {
                                Text(
                                    text = snippet,
                                    fontSize = 12.sp,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1,
                                    overflow = TextOverflow.Ellipsis,
                                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp)
                                )
                            }
                        }
                        item(key = "add_snippet_chip") {
                            Surface(
                                modifier = Modifier
                                    .clip(RoundedCornerShape(12.dp))
                                    .clickable(onClick = onOpenSettings),
                                shape = RoundedCornerShape(12.dp),
                                color = MaterialTheme.colorScheme.surface
                            ) {
                                Text(
                                    text = strings.txtAddSnippetChip,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    modifier = Modifier.padding(horizontal = 12.dp, vertical = 7.dp)
                                )
                            }
                        }
                    }
                }

                // Snap-Scrollable Quick Edit Keys Bar (No Card/Title Clutter + Trailing "+" Jump to Settings)
                val resolvedEditSpecs = remember(quickEditKeys) {
                    quickEditKeys.mapNotNull { QuickEditKeys.findSpec(it) }
                }
                val editListState = rememberLazyListState()
                val editFling = rememberSnapFlingBehavior(lazyListState = editListState)
                LazyRow(
                    state = editListState,
                    flingBehavior = editFling,
                    modifier = Modifier
                        .fillMaxWidth()
                        .clipToBounds(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    items(
                        items = resolvedEditSpecs,
                        key = { it.id }
                    ) { spec ->
                        val label = QuickEditKeys.chipLabel(spec.id, strings, imeSwitchKey)
                        val isBackspace = spec.id == "backspace"
                        val chipBg = if (isBackspace) {
                            MaterialTheme.colorScheme.primaryContainer
                        } else {
                            MaterialTheme.colorScheme.surface
                        }
                        val chipFg = if (isBackspace) {
                            MaterialTheme.colorScheme.onPrimaryContainer
                        } else {
                            MaterialTheme.colorScheme.onSurface
                        }

                        when {
                            spec.id == QuickEditKeys.IME_SWITCH_ID -> {
                                ImeSwitchMenuButton(
                                    label = label,
                                    activeImeShortcut = imeSwitchKey.ifBlank { ImeSwitchShortcut.DEFAULT },
                                    containerColor = MaterialTheme.colorScheme.surface,
                                    contentColor = MaterialTheme.colorScheme.onSurface,
                                    horizontalPadding = 14.dp,
                                    height = 40.dp,
                                    cornerRadius = 13.dp,
                                    fontSize = 12.sp,
                                    fontWeight = FontWeight.Medium,
                                    settingsLabel = strings.imeSwitchQuickMenuSettings,
                                    isHapticEnabled = isHapticEnabled,
                                    onSendKey = { sendKey(it) },
                                    onImeSwitchKeyChange = onImeSwitchKeyChange,
                                    onOpenSettings = onOpenSettings
                                )
                            }
                            spec.repeatable -> {
                                RepeatableEditKey(
                                    label = label,
                                    modifier = Modifier.widthIn(min = 68.dp),
                                    horizontalPadding = 14.dp,
                                    height = 40.dp,
                                    cornerRadius = 13.dp,
                                    fontSize = if (spec.id in listOf("left", "right", "up", "down")) 15.sp else 12.sp,
                                    containerColor = chipBg,
                                    contentColor = chipFg,
                                    onRepeat = { sendKey(spec.id) }
                                )
                            }
                            else -> {
                                TonalActionEditKey(
                                    label = label,
                                    modifier = Modifier.widthIn(min = 68.dp),
                                    horizontalPadding = 14.dp,
                                    height = 40.dp,
                                    cornerRadius = 13.dp,
                                    containerColor = chipBg,
                                    contentColor = chipFg,
                                    onClick = { sendKey(spec.id) }
                                )
                            }
                        }
                    }

                    item(key = "add_edit_key_chip") {
                        val plusInteraction = remember { MutableInteractionSource() }
                        Surface(
                            modifier = Modifier
                                .height(40.dp)
                                .widthIn(min = 44.dp)
                                .pressScale(plusInteraction, pressedScale = 0.94f)
                                .clip(RoundedCornerShape(13.dp))
                                .clickable(
                                    interactionSource = plusInteraction,
                                    indication = LocalIndication.current,
                                    onClick = onOpenSettings
                                ),
                            shape = RoundedCornerShape(13.dp),
                            color = MaterialTheme.colorScheme.surface
                        ) {
                            Box(
                                modifier = Modifier.padding(horizontal = 14.dp),
                                contentAlignment = Alignment.Center
                            ) {
                                Text(
                                    text = strings.quickEdit.addEditKeyChip,
                                    fontSize = 16.sp,
                                    fontWeight = FontWeight.Medium,
                                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                                    maxLines = 1
                                )
                            }
                        }
                    }
                }

                // Dedicated Split Row: Left = Newline (Shift+Enter) | Right = Enter
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    val newlineInteraction = remember { MutableInteractionSource() }
                    Surface(
                        modifier = Modifier
                            .weight(1f)
                            .height(46.dp)
                            .pressScale(newlineInteraction, pressedScale = 0.96f)
                            .clip(RoundedCornerShape(14.dp))
                            .clickable(
                                interactionSource = newlineInteraction,
                                indication = LocalIndication.current,
                                onClick = { sendKey("shift+enter") }
                            ),
                        shape = RoundedCornerShape(14.dp),
                        color = MaterialTheme.colorScheme.surface
                    ) {
                        Row(
                            modifier = Modifier.fillMaxSize().padding(horizontal = 10.dp),
                            horizontalArrangement = Arrangement.Center,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Text(
                                text = strings.quickEdit.newlineBtn,
                                fontSize = 14.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = MaterialTheme.colorScheme.onSurface,
                                maxLines = 1
                            )
                            Spacer(modifier = Modifier.width(6.dp))
                            Text(
                                text = "Shift+Enter",
                                fontSize = 10.sp,
                                color = MaterialTheme.colorScheme.onSurfaceVariant,
                                maxLines = 1
                            )
                        }
                    }

                    val enterInteraction = remember { MutableInteractionSource() }
                    Surface(
                        modifier = Modifier
                            .weight(1.22f)
                            .height(46.dp)
                            .pressScale(enterInteraction, pressedScale = 0.96f)
                            .clip(RoundedCornerShape(14.dp))
                            .clickable(
                                interactionSource = enterInteraction,
                                indication = LocalIndication.current,
                                onClick = { sendKey("enter") }
                            ),
                        shape = RoundedCornerShape(14.dp),
                        color = MaterialTheme.colorScheme.primaryContainer
                    ) {
                        Row(
                            modifier = Modifier.fillMaxSize().padding(horizontal = 12.dp),
                            horizontalArrangement = Arrangement.Center,
                            verticalAlignment = Alignment.CenterVertically
                        ) {
                            Icon(
                                imageVector = Icons.AutoMirrored.Filled.KeyboardReturn,
                                contentDescription = null,
                                tint = MaterialTheme.colorScheme.onPrimaryContainer,
                                modifier = Modifier.size(18.dp)
                            )
                            Spacer(modifier = Modifier.width(6.dp))
                            Text(
                                text = strings.quickEdit.enterBtn,
                                fontSize = 15.sp,
                                fontWeight = FontWeight.SemiBold,
                                color = MaterialTheme.colorScheme.onPrimaryContainer,
                                maxLines = 1
                            )
                        }
                    }
                }
            }

            // Card 3: Dot-Matrix Minimal Inline Trackpad (No collapse button)
            AnimatedVisibility(
                visible = showTrackpadArea,
                modifier = Modifier
                    .fillMaxWidth()
                    .weight(1f),
                enter = fadeIn(tween(200, delayMillis = 30)) + expandVertically(
                    expandFrom = Alignment.Bottom,
                    animationSpec = tween(220, easing = SilentMotion.EmphasizedDecelerateEasing)
                ),
                exit = fadeOut(tween(110)) + shrinkVertically(
                    shrinkTowards = Alignment.Bottom,
                    animationSpec = tween(150, easing = SilentMotion.EmphasizedAccelerateEasing)
                )
            ) {
                TrackpadSurface(
                    sensitivity = trackpadSensitivity,
                    tuning = trackpadTuning,
                    naturalScrolling = naturalScrolling,
                    hiResScroll = supportsHiResWheel,
                    isHapticEnabled = isHapticEnabled,
                    nativeTouchpadActive = nativeTouchpadActive,
                    touchpadMaxCoord = touchpadMaxCoord,
                    onMouseMove = onMouseMove,
                    onMouseClick = onMouseClick,
                    onMouseScroll = onMouseScroll,
                    onTouchpadFrame = onTouchpadFrame,
                    onLeftMouseHoldChange = onLeftMouseHoldChange,
                    onSendKey = onSendKey,
                    modifier = Modifier.fillMaxSize(),
                    minimalStyle = true,
                    hintText = if (nativeTouchpadActive) {
                        strings.txtInlineNativeTrackpadHint
                    } else {
                        strings.txtInlineTrackpadHint
                    }
                )
            }
        }
    }
}

