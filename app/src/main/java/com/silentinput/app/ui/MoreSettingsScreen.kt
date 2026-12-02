package com.silentinput.app.ui

import androidx.activity.compose.BackHandler
import androidx.compose.animation.AnimatedVisibility
import androidx.compose.animation.animateColorAsState
import androidx.compose.animation.animateContentSize
import androidx.compose.animation.core.FastOutSlowInEasing
import androidx.compose.animation.core.tween
import androidx.compose.foundation.BorderStroke
import androidx.compose.foundation.LocalIndication
import androidx.compose.foundation.background
import androidx.compose.foundation.border
import androidx.compose.foundation.clickable
import androidx.compose.foundation.interaction.MutableInteractionSource
import androidx.compose.foundation.isSystemInDarkTheme
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.rememberScrollState
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.foundation.verticalScroll
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.automirrored.filled.ArrowBack
import androidx.compose.material.icons.automirrored.filled.KeyboardArrowRight
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.BrightnessAuto
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material.icons.filled.DarkMode
import androidx.compose.material.icons.filled.Language
import androidx.compose.material.icons.filled.LightMode
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.silentinput.app.model.AppLanguage
import com.silentinput.app.model.AppThemeMode
import com.silentinput.app.model.DarkThemePreset
import com.silentinput.app.model.ImeSwitchShortcut
import com.silentinput.app.model.LightThemePreset
import com.silentinput.app.model.QuickEditKeys
import com.silentinput.app.ui.theme.SilentMotion
import com.silentinput.app.ui.theme.darkPaletteFor
import com.silentinput.app.ui.theme.lightPaletteFor
import com.silentinput.app.ui.theme.pressScale
import com.silentinput.app.viewmodel.MainViewModel
import kotlinx.coroutines.delay
import kotlinx.coroutines.launch

@Composable
internal fun SettingsSectionHeader(
    title: String,
    modifier: Modifier = Modifier
) {
    Text(
        text = title,
        fontSize = 13.sp,
        fontWeight = FontWeight.Medium,
        color = MaterialTheme.colorScheme.onSurfaceVariant,
        modifier = modifier.padding(start = 4.dp, bottom = 6.dp)
    )
}

@Composable
internal fun SettingsCardShell(
    modifier: Modifier = Modifier,
    content: @Composable ColumnScope.() -> Unit
) {
    Surface(
        modifier = modifier.fillMaxWidth(),
        shape = RoundedCornerShape(12.dp),
        color = MaterialTheme.colorScheme.surface,
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.14f)),
        content = { Column(modifier = Modifier.fillMaxWidth(), content = content) }
    )
}

@Composable
internal fun AppearanceLanguageSection(viewModel: MainViewModel) {
    val themeMode by viewModel.themeMode.collectAsState()
    val isEffectiveDark = themeMode.resolveDark(isSystemInDarkTheme())
    val lightThemePreset by viewModel.lightThemePreset.collectAsState()
    val darkThemePreset by viewModel.darkThemePreset.collectAsState()
    val appLanguage by viewModel.appLanguage.collectAsState()
    val strings = LocalAppStrings.current

    Column(modifier = Modifier.fillMaxWidth()) {
        SettingsSectionHeader(title = strings.settingsSectionAppearance)
        SettingsCardShell {
            LanguageSettingRow(
                selectedLanguage = appLanguage,
                onSelectLanguage = { viewModel.setAppLanguage(it) }
            )

            SectionDivider()

            ThemeModeSettingRow(
                selectedMode = themeMode,
                onSelectMode = { viewModel.setThemeMode(it) }
            )

            SectionDivider()

            ThemePalettePickerRow(
                isDarkMode = isEffectiveDark,
                lightPreset = lightThemePreset,
                darkPreset = darkThemePreset,
                onSelectLightPreset = { viewModel.setLightThemePreset(it) },
                onSelectDarkPreset = { viewModel.setDarkThemePreset(it) }
            )
        }
    }
}

@Composable
internal fun InputTouchpadSection(
    viewModel: MainViewModel,
    modifier: Modifier = Modifier
) {
    val strings = LocalAppStrings.current
    Column(modifier = modifier.fillMaxWidth()) {
        SettingsSectionHeader(title = strings.settingsSectionInput)
        SettingsCardShell {
            InputTouchpadSectionContent(viewModel = viewModel)
        }
    }
}

@Composable
internal fun InputTouchpadSectionContent(viewModel: MainViewModel) {
    val isHapticEnabled by viewModel.isHapticEnabled.collectAsState()
    val showInlineTrackpadInText by viewModel.showInlineTrackpadInText.collectAsState()
    val imeSwitchKey by viewModel.imeSwitchKey.collectAsState()
    val strings = LocalAppStrings.current

    ToggleSettingRow(
        title = strings.hapticFeedbackTitle,
        subtitle = "",
        checked = isHapticEnabled,
        onCheckedChange = { viewModel.setHapticEnabled(it) }
    )

    SectionDivider()

    ToggleSettingRow(
        title = strings.inlineTrackpadTitle,
        subtitle = strings.inlineTrackpadSubtitle,
        checked = showInlineTrackpadInText,
        onCheckedChange = { viewModel.setShowInlineTrackpadInText(it) }
    )

    SectionDivider()

    ImeSwitchSettingRow(
        selectedShortcut = imeSwitchKey,
        onSelectShortcut = { viewModel.setImeSwitchKey(it) }
    )
}

@Composable
internal fun TextToolsSectionContent(
    viewModel: MainViewModel,
    onRequestScrollToBottom: () -> Unit = {}
) {
    val showSnippetsInText by viewModel.showSnippetsInText.collectAsState()
    val snippets by viewModel.snippets.collectAsState()
    val quickEditKeys by viewModel.quickEditKeys.collectAsState()

    CustomSnippetsSection(
        showSnippets = showSnippetsInText,
        onToggleShowSnippets = { viewModel.setShowSnippetsInText(it) },
        snippets = snippets,
        onAddSnippet = {
            viewModel.addSnippet(it)
            onRequestScrollToBottom()
        },
        onDeleteSnippet = { viewModel.deleteSnippet(it) }
    )

    SectionDivider()

    QuickEditKeysSection(
        selectedKeys = quickEditKeys,
        onToggleKey = { viewModel.toggleQuickEditKey(it) },
        onResetDefaults = { viewModel.resetQuickEditKeysToDefault() }
    )
}

@OptIn(ExperimentalMaterial3Api::class)
@Composable
internal fun TextToolsScreen(
    viewModel: MainViewModel,
    onBack: () -> Unit
) {
    BackHandler(onBack = onBack)
    val strings = LocalAppStrings.current
    val scrollState = rememberScrollState()
    val coroutineScope = rememberCoroutineScope()

    Scaffold(
        containerColor = MaterialTheme.colorScheme.background,
        topBar = {
            TopAppBar(
                title = {
                    Text(
                        text = strings.settingsSectionTextTools,
                        fontSize = 18.sp,
                        fontWeight = FontWeight.Bold,
                        maxLines = 1,
                        overflow = TextOverflow.Ellipsis
                    )
                },
                navigationIcon = {
                    IconButton(onClick = onBack) {
                        Icon(
                            imageVector = Icons.AutoMirrored.Filled.ArrowBack,
                            contentDescription = strings.collapseDesc
                        )
                    }
                },
                colors = TopAppBarDefaults.topAppBarColors(
                    containerColor = MaterialTheme.colorScheme.surface
                )
            )
        }
    ) { innerPadding ->
        Column(
            modifier = Modifier
                .fillMaxSize()
                .padding(innerPadding)
                .verticalScroll(scrollState)
                .navigationBarsPadding()
                .padding(horizontal = 16.dp, vertical = 12.dp)
        ) {
            SettingsCardShell {
                TextToolsSectionContent(
                    viewModel = viewModel,
                    onRequestScrollToBottom = {
                        coroutineScope.launch {
                            delay(80)
                            scrollState.animateScrollTo(
                                value = scrollState.maxValue,
                                animationSpec = tween(240, easing = FastOutSlowInEasing)
                            )
                        }
                    }
                )
            }
        }
    }
}

@Composable
internal fun SettingsFooterNavigationCard(
    daemonVersion: String?,
    onOpenTextTools: () -> Unit,
    onOpenHelp: () -> Unit
) {
    val strings = LocalAppStrings.current
    val context = LocalContext.current
    val versionName = remember(context) {
        runCatching {
            @Suppress("DEPRECATION")
            context.packageManager.getPackageInfo(context.packageName, 0).versionName
        }.getOrNull()?.takeIf { it.isNotBlank() } ?: "1.0"
    }
    val versionSummary = remember(versionName, daemonVersion) {
        buildString {
            append("v")
            append(versionName)
            if (!daemonVersion.isNullOrBlank()) {
                append(" · PC v")
                append(daemonVersion)
            }
        }
    }
    SettingsCardShell {
        SettingsNavigationRow(
            title = strings.settingsSectionTextTools,
            trailingText = null,
            onClick = onOpenTextTools
        )
        SectionDivider()
        SettingsNavigationRow(
            title = strings.helpEntryTitle,
            trailingText = versionSummary,
            onClick = onOpenHelp
        )
    }
}

@Composable
private fun SettingsNavigationRow(
    title: String,
    trailingText: String?,
    onClick: () -> Unit
) {
    val strings = LocalAppStrings.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable(onClick = onClick)
            .heightIn(min = 48.dp)
            .padding(horizontal = 14.dp, vertical = 10.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(
            text = title,
            fontSize = 14.sp,
            fontWeight = FontWeight.Medium,
            modifier = Modifier.weight(1f).padding(end = 8.dp),
            maxLines = 1,
            overflow = TextOverflow.Ellipsis
        )
        Row(
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            if (!trailingText.isNullOrBlank()) {
                Text(
                    text = trailingText,
                    fontSize = 12.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant,
                    maxLines = 1,
                    overflow = TextOverflow.Ellipsis
                )
            }
            Icon(
                imageVector = Icons.AutoMirrored.Filled.KeyboardArrowRight,
                contentDescription = strings.expandDesc,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(18.dp)
            )
        }
    }
}

@Composable
private fun ThemeModeSettingRow(
    selectedMode: AppThemeMode,
    onSelectMode: (AppThemeMode) -> Unit
) {
    val strings = LocalAppStrings.current
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(
            text = strings.darkModeTitle,
            fontSize = 14.sp,
            fontWeight = FontWeight.Medium,
            modifier = Modifier.padding(end = 8.dp)
        )
        Surface(
            shape = CircleShape,
            color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f),
            border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.20f))
        ) {
            Row(
                modifier = Modifier.padding(2.dp),
                horizontalArrangement = Arrangement.spacedBy(2.dp)
            ) {
                val modes = listOf(
                    Triple(AppThemeMode.SYSTEM, Icons.Default.BrightnessAuto, strings.languageOptionSystem),
                    Triple(AppThemeMode.LIGHT, Icons.Default.LightMode, strings.lightThemeTitle),
                    Triple(AppThemeMode.DARK, Icons.Default.DarkMode, strings.darkThemeTitle)
                )
                modes.forEach { (mode, icon, contentDesc) ->
                    val selected = selectedMode == mode
                    val segmentBg by animateColorAsState(
                        targetValue = if (selected) {
                            MaterialTheme.colorScheme.surface
                        } else {
                            Color.Transparent
                        },
                        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
                        label = "themeModeSegBg"
                    )
                    val segmentTint by animateColorAsState(
                        targetValue = if (selected) {
                            MaterialTheme.colorScheme.primary
                        } else {
                            MaterialTheme.colorScheme.onSurfaceVariant
                        },
                        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
                        label = "themeModeSegTint"
                    )
                    Surface(
                        modifier = Modifier
                            .size(width = 34.dp, height = 28.dp)
                            .clip(CircleShape)
                            .clickable { onSelectMode(mode) },
                        shape = CircleShape,
                        color = segmentBg,
                        shadowElevation = if (selected) 1.dp else 0.dp,
                        border = if (selected) {
                            BorderStroke(0.5.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.22f))
                        } else {
                            null
                        }
                    ) {
                        Box(contentAlignment = Alignment.Center) {
                            Icon(
                                imageVector = icon,
                                contentDescription = contentDesc,
                                tint = segmentTint,
                                modifier = Modifier.size(16.dp)
                            )
                        }
                    }
                }
            }
        }
    }
}

@Composable
private fun SettingsDropdownPill(
    label: String,
    onClick: () -> Unit,
    leadingContent: @Composable (() -> Unit)? = null
) {
    Surface(
        modifier = Modifier
            .height(32.dp)
            .clip(CircleShape)
            .clickable(onClick = onClick),
        shape = CircleShape,
        color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f),
        border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.22f))
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 12.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            leadingContent?.invoke()
            Text(
                text = label,
                fontSize = 12.sp,
                fontWeight = FontWeight.Medium,
                color = MaterialTheme.colorScheme.onSurface,
                maxLines = 1,
                overflow = TextOverflow.Ellipsis
            )
            Icon(
                imageVector = Icons.Default.ArrowDropDown,
                contentDescription = null,
                modifier = Modifier.size(16.dp),
                tint = MaterialTheme.colorScheme.onSurfaceVariant
            )
        }
    }
}

@Composable
private fun ThemePalettePickerRow(
    isDarkMode: Boolean,
    lightPreset: LightThemePreset,
    darkPreset: DarkThemePreset,
    onSelectLightPreset: (LightThemePreset) -> Unit,
    onSelectDarkPreset: (DarkThemePreset) -> Unit
) {
    val strings = LocalAppStrings.current
    var expanded by remember { mutableStateOf(false) }

    val labelTitle = if (isDarkMode) strings.darkThemeTitle else strings.lightThemeTitle
    val activeName = if (isDarkMode) darkPreset.displayName else lightPreset.displayName
    val activeSwatches = if (isDarkMode) {
        darkPaletteFor(darkPreset).previewSwatches
    } else {
        lightPaletteFor(lightPreset).previewSwatches
    }

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(
            text = labelTitle,
            fontSize = 14.sp,
            fontWeight = FontWeight.Medium,
            modifier = Modifier.padding(end = 8.dp)
        )

        Box {
            SettingsDropdownPill(
                label = activeName,
                onClick = { expanded = true },
                leadingContent = { ThemeSwatchDots(swatches = activeSwatches) }
            )

            DropdownMenu(
                expanded = expanded,
                onDismissRequest = { expanded = false },
                modifier = Modifier.widthIn(min = 210.dp)
            ) {
                if (isDarkMode) {
                    DarkThemePreset.values().forEach { preset ->
                        ThemePaletteMenuItem(
                            name = preset.displayName,
                            swatches = darkPaletteFor(preset).previewSwatches,
                            selected = preset == darkPreset,
                            onClick = {
                                onSelectDarkPreset(preset)
                                expanded = false
                            }
                        )
                    }
                } else {
                    LightThemePreset.values().forEach { preset ->
                        ThemePaletteMenuItem(
                            name = preset.displayName,
                            swatches = lightPaletteFor(preset).previewSwatches,
                            selected = preset == lightPreset,
                            onClick = {
                                onSelectLightPreset(preset)
                                expanded = false
                            }
                        )
                    }
                }
            }
        }
    }
}

@Composable
private fun ThemePaletteMenuItem(
    name: String,
    swatches: List<Color>,
    selected: Boolean,
    onClick: () -> Unit
) {
    DropdownMenuItem(
        text = {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(8.dp))
                    .background(
                        if (selected) {
                            MaterialTheme.colorScheme.surfaceVariant
                        } else {
                            Color.Transparent
                        }
                    )
                    .padding(horizontal = 8.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Row(
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(8.dp)
                ) {
                    ThemeSwatchDots(swatches = swatches)
                    Text(
                        text = name,
                        fontSize = 13.sp,
                        fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                        color = MaterialTheme.colorScheme.onSurface
                    )
                }
                if (selected) {
                    Icon(
                        imageVector = Icons.Default.Check,
                        contentDescription = null,
                        modifier = Modifier.size(15.dp),
                        tint = MaterialTheme.colorScheme.primary
                    )
                }
            }
        },
        onClick = onClick,
        contentPadding = PaddingValues(horizontal = 6.dp, vertical = 1.dp)
    )
}

@Composable
private fun ThemeSwatchDots(swatches: List<Color>) {
    Row(horizontalArrangement = Arrangement.spacedBy(3.dp)) {
        swatches.forEach { swatch ->
            Box(
                modifier = Modifier
                    .size(10.dp)
                    .clip(CircleShape)
                    .background(swatch)
                    .border(0.85.dp, MaterialTheme.colorScheme.onSurface.copy(alpha = 0.26f), CircleShape)
            )
        }
    }
}

@Composable
private fun LanguageSettingRow(
    selectedLanguage: AppLanguage,
    onSelectLanguage: (AppLanguage) -> Unit
) {
    val strings = LocalAppStrings.current
    var expanded by remember { mutableStateOf(false) }

    val options = listOf(
        AppLanguage.SYSTEM to strings.languageOptionSystem,
        AppLanguage.ZH to strings.languageOptionZh,
        AppLanguage.ZH_HANT to strings.languageOptionZhHant,
        AppLanguage.EN to strings.languageOptionEn,
        AppLanguage.PL to strings.languageOptionPl
    )
    val activeLabel = options.firstOrNull { it.first == selectedLanguage }?.second
        ?: strings.languageOptionSystem

    Row(
        modifier = Modifier
            .fillMaxWidth()
            .heightIn(min = 48.dp)
            .padding(horizontal = 14.dp, vertical = 8.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Row(
            modifier = Modifier.padding(end = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            Icon(
                imageVector = Icons.Default.Language,
                contentDescription = null,
                tint = MaterialTheme.colorScheme.onSurfaceVariant,
                modifier = Modifier.size(16.dp)
            )
            Text(
                text = strings.languageSettingTitle,
                fontSize = 14.sp,
                fontWeight = FontWeight.Medium
            )
        }

        Box {
            SettingsDropdownPill(
                label = activeLabel,
                onClick = { expanded = true }
            )

            DropdownMenu(
                expanded = expanded,
                onDismissRequest = { expanded = false },
                modifier = Modifier.widthIn(min = 190.dp)
            ) {
                options.forEach { (lang, label) ->
                    SettingsDropdownOptionItem(
                        label = label,
                        selected = lang == selectedLanguage,
                        onClick = {
                            onSelectLanguage(lang)
                            expanded = false
                        }
                    )
                }
            }
        }
    }
}

@Composable
private fun SettingsDropdownOptionItem(
    label: String,
    selected: Boolean,
    onClick: () -> Unit
) {
    DropdownMenuItem(
        text = {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .clip(RoundedCornerShape(8.dp))
                    .background(
                        if (selected) {
                            MaterialTheme.colorScheme.surfaceVariant
                        } else {
                            Color.Transparent
                        }
                    )
                    .padding(horizontal = 8.dp, vertical = 6.dp),
                verticalAlignment = Alignment.CenterVertically,
                horizontalArrangement = Arrangement.SpaceBetween
            ) {
                Text(
                    text = label,
                    fontSize = 13.sp,
                    fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                    color = MaterialTheme.colorScheme.onSurface
                )
                if (selected) {
                    Icon(
                        imageVector = Icons.Default.Check,
                        contentDescription = null,
                        modifier = Modifier.size(15.dp),
                        tint = MaterialTheme.colorScheme.primary
                    )
                }
            }
        },
        onClick = onClick,
        contentPadding = PaddingValues(horizontal = 6.dp, vertical = 1.dp)
    )
}

@Composable
private fun ImeSwitchSettingRow(
    selectedShortcut: String,
    onSelectShortcut: (String) -> Unit
) {
    val strings = LocalAppStrings.current
    val normalized = ImeSwitchShortcut.normalize(selectedShortcut)
    val isCustomSaved = normalized.isNotBlank() && !ImeSwitchShortcut.isPreset(normalized)
    var showCustomInput by rememberSaveable { mutableStateOf(isCustomSaved) }
    var customDraft by rememberSaveable { mutableStateOf(if (isCustomSaved) normalized else "") }
    var expanded by remember { mutableStateOf(false) }

    LaunchedEffect(normalized) {
        if (normalized.isNotBlank() && !ImeSwitchShortcut.isPreset(normalized)) {
            showCustomInput = true
            customDraft = normalized
        }
    }

    val activeLabel = when {
        showCustomInput || isCustomSaved -> {
            if (normalized.isNotBlank() && !ImeSwitchShortcut.isPreset(normalized)) {
                ImeSwitchShortcut.formatLabel(normalized)
            } else {
                strings.imeSwitchPresetCustom
            }
        }
        normalized.isBlank() -> strings.imeSwitchPresetOff
        else -> ImeSwitchShortcut.formatLabel(normalized)
    }

    Column(modifier = Modifier.fillMaxWidth()) {
        Row(
            modifier = Modifier
                .fillMaxWidth()
                .heightIn(min = 48.dp)
                .padding(horizontal = 14.dp, vertical = 8.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.SpaceBetween
        ) {
            Text(
                text = strings.imeSwitchTitle,
                fontSize = 14.sp,
                fontWeight = FontWeight.Medium,
                modifier = Modifier.padding(end = 8.dp)
            )

            Box {
                SettingsDropdownPill(
                    label = activeLabel,
                    onClick = { expanded = true }
                )

                DropdownMenu(
                    expanded = expanded,
                    onDismissRequest = { expanded = false },
                    modifier = Modifier.widthIn(min = 190.dp)
                ) {
                    ImeSwitchShortcut.PRESETS.forEach { preset ->
                        SettingsDropdownOptionItem(
                            label = ImeSwitchShortcut.formatLabel(preset),
                            selected = !showCustomInput && normalized == preset,
                            onClick = {
                                showCustomInput = false
                                onSelectShortcut(preset)
                                expanded = false
                            }
                        )
                    }
                    SettingsDropdownOptionItem(
                        label = strings.imeSwitchPresetCustom,
                        selected = showCustomInput || isCustomSaved,
                        onClick = {
                            showCustomInput = true
                            if (customDraft.isBlank() && normalized.isNotBlank()) {
                                customDraft = normalized
                            }
                            expanded = false
                        }
                    )
                    SettingsDropdownOptionItem(
                        label = strings.imeSwitchPresetOff,
                        selected = !showCustomInput && normalized.isBlank(),
                        onClick = {
                            showCustomInput = false
                            onSelectShortcut("")
                            expanded = false
                        }
                    )
                }
            }
        }

        AnimatedVisibility(visible = showCustomInput) {
            Row(
                modifier = Modifier
                    .fillMaxWidth()
                    .padding(start = 14.dp, end = 14.dp, bottom = 10.dp),
                horizontalArrangement = Arrangement.spacedBy(8.dp),
                verticalAlignment = Alignment.CenterVertically
            ) {
                OutlinedTextField(
                    value = customDraft,
                    onValueChange = { customDraft = it },
                    placeholder = { Text(strings.imeSwitchCustomPlaceholder) },
                    singleLine = true,
                    modifier = Modifier.weight(1f)
                )
                val saveEnabled = ImeSwitchShortcut.normalize(customDraft).isNotBlank()
                val saveInteraction = remember { MutableInteractionSource() }
                Button(
                    onClick = {
                        val cleaned = ImeSwitchShortcut.normalize(customDraft)
                        if (cleaned.isNotBlank()) {
                            onSelectShortcut(cleaned)
                        }
                    },
                    enabled = saveEnabled,
                    interactionSource = saveInteraction,
                    modifier = Modifier.pressScale(saveInteraction, pressedScale = 0.95f, enabled = saveEnabled)
                ) {
                    Text(strings.imeSwitchSaveBtn)
                }
            }
        }
    }
}

@Composable
private fun ToggleSettingRow(
    title: String,
    subtitle: String,
    checked: Boolean,
    onCheckedChange: (Boolean) -> Unit
) {
    Row(
        modifier = Modifier
            .fillMaxWidth()
            .clickable { onCheckedChange(!checked) }
            .padding(horizontal = 14.dp, vertical = 6.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Column(modifier = Modifier.weight(1f).padding(end = 8.dp)) {
            Text(title, fontSize = 14.sp, fontWeight = FontWeight.Medium)
            if (subtitle.isNotBlank()) {
                Text(subtitle, fontSize = 12.sp, color = MaterialTheme.colorScheme.onSurfaceVariant)
            }
        }
        Switch(
            checked = checked,
            onCheckedChange = onCheckedChange
        )
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun CustomSnippetsSection(
    showSnippets: Boolean,
    onToggleShowSnippets: (Boolean) -> Unit,
    snippets: List<String>,
    onAddSnippet: (String) -> Unit,
    onDeleteSnippet: (Int) -> Unit
) {
    val strings = LocalAppStrings.current
    var newSnippetText by rememberSaveable { mutableStateOf("") }

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Text(strings.snippetsTitle, fontSize = 14.sp, fontWeight = FontWeight.Medium)
            Switch(
                checked = showSnippets,
                onCheckedChange = onToggleShowSnippets
            )
        }

        AnimatedVisibility(
            visible = showSnippets,
            enter = SilentMotion.expandSectionTransition(),
            exit = SilentMotion.collapseSectionTransition()
        ) {
            Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
                Row(
                    modifier = Modifier.fillMaxWidth(),
                    horizontalArrangement = Arrangement.spacedBy(8.dp),
                    verticalAlignment = Alignment.CenterVertically
                ) {
                    OutlinedTextField(
                        value = newSnippetText,
                        onValueChange = { newSnippetText = it },
                        placeholder = { Text(strings.snippetsPlaceholder) },
                        singleLine = true,
                        modifier = Modifier.weight(1f)
                    )
                    val addInteraction = remember { MutableInteractionSource() }
                    val addEnabled = newSnippetText.isNotBlank()
                    Button(
                        onClick = {
                            if (newSnippetText.isNotBlank()) {
                                onAddSnippet(newSnippetText.trim())
                                newSnippetText = ""
                            }
                        },
                        enabled = addEnabled,
                        interactionSource = addInteraction,
                        modifier = Modifier.pressScale(addInteraction, pressedScale = 0.95f, enabled = addEnabled)
                    ) {
                        Text(strings.snippetsAddBtn)
                    }
                }

                if (snippets.isNotEmpty()) {
                    FlowRow(
                        modifier = Modifier
                            .fillMaxWidth()
                            .animateContentSize(animationSpec = tween(200, easing = FastOutSlowInEasing)),
                        horizontalArrangement = Arrangement.spacedBy(8.dp),
                        verticalArrangement = Arrangement.spacedBy(8.dp)
                    ) {
                        snippets.forEachIndexed { index, item ->
                            Surface(
                                shape = CircleShape,
                                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f),
                                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.16f))
                            ) {
                                Row(
                                    modifier = Modifier.padding(start = 12.dp, end = 6.dp, top = 6.dp, bottom = 6.dp),
                                    verticalAlignment = Alignment.CenterVertically,
                                    horizontalArrangement = Arrangement.spacedBy(4.dp)
                                ) {
                                    Text(
                                        text = item,
                                        fontSize = 12.5.sp,
                                        color = MaterialTheme.colorScheme.onSurface,
                                        maxLines = 1,
                                        overflow = TextOverflow.Ellipsis,
                                        modifier = Modifier.widthIn(max = 220.dp)
                                    )
                                    Box(
                                        modifier = Modifier
                                            .size(20.dp)
                                            .clip(CircleShape)
                                            .clickable { onDeleteSnippet(index) },
                                        contentAlignment = Alignment.Center
                                    ) {
                                        Icon(
                                            imageVector = Icons.Default.Close,
                                            contentDescription = strings.snippetsDeleteDesc,
                                            modifier = Modifier.size(14.dp),
                                            tint = MaterialTheme.colorScheme.onSurfaceVariant
                                        )
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

@OptIn(ExperimentalLayoutApi::class)
@Composable
private fun QuickEditKeysSection(
    selectedKeys: List<String>,
    onToggleKey: (String) -> Unit,
    onResetDefaults: () -> Unit
) {
    val strings = LocalAppStrings.current
    val isDefault = selectedKeys == QuickEditKeys.DEFAULT_IDS

    Column(
        modifier = Modifier
            .fillMaxWidth()
            .padding(horizontal = 14.dp, vertical = 10.dp),
        verticalArrangement = Arrangement.spacedBy(8.dp)
    ) {
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.SpaceBetween,
            verticalAlignment = Alignment.CenterVertically
        ) {
            Column(modifier = Modifier.weight(1f)) {
                Text(strings.quickEdit.title, fontSize = 14.sp, fontWeight = FontWeight.Medium)
                Text(
                    text = strings.quickEdit.subtitle,
                    fontSize = 11.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
            if (!isDefault) {
                TextButton(
                    onClick = onResetDefaults,
                    contentPadding = PaddingValues(horizontal = 8.dp, vertical = 2.dp)
                ) {
                    Text(strings.quickEdit.reset, fontSize = 12.sp)
                }
            }
        }

        FlowRow(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp),
            verticalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            QuickEditKeys.ALL.forEach { spec ->
                val checked = spec.id in selectedKeys
                QuickEditSelectableChip(
                    label = QuickEditKeys.settingLabel(spec.id, strings),
                    selected = checked,
                    onClick = { onToggleKey(spec.id) }
                )
            }
        }
    }
}

@Composable
private fun QuickEditSelectableChip(
    label: String,
    selected: Boolean,
    onClick: () -> Unit
) {
    val interactionSource = remember { MutableInteractionSource() }
    val bg by animateColorAsState(
        targetValue = if (selected) {
            MaterialTheme.colorScheme.primaryContainer.copy(alpha = 0.85f)
        } else {
            MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.55f)
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "qeChipBg"
    )
    val fg by animateColorAsState(
        targetValue = if (selected) {
            MaterialTheme.colorScheme.onPrimaryContainer
        } else {
            MaterialTheme.colorScheme.onSurfaceVariant
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "qeChipFg"
    )
    val borderColor by animateColorAsState(
        targetValue = if (selected) {
            MaterialTheme.colorScheme.primary.copy(alpha = 0.45f)
        } else {
            MaterialTheme.colorScheme.outline.copy(alpha = 0.14f)
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "qeChipBorder"
    )
    Surface(
        modifier = Modifier
            .pressScale(interactionSource, pressedScale = 0.95f)
            .clip(RoundedCornerShape(10.dp))
            .clickable(
                interactionSource = interactionSource,
                indication = LocalIndication.current,
                onClick = onClick
            ),
        shape = RoundedCornerShape(10.dp),
        color = bg,
        border = BorderStroke(1.dp, borderColor)
    ) {
        Row(
            modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
            verticalAlignment = Alignment.CenterVertically,
            horizontalArrangement = Arrangement.spacedBy(4.dp)
        ) {
            if (selected) {
                Icon(
                    imageVector = Icons.Default.Check,
                    contentDescription = null,
                    tint = fg,
                    modifier = Modifier.size(13.dp)
                )
            }
            Text(
                text = label,
                fontSize = 12.sp,
                fontWeight = if (selected) FontWeight.SemiBold else FontWeight.Normal,
                color = fg,
                maxLines = 1
            )
        }
    }
}
