package com.silentinput.app.ui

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
import androidx.compose.foundation.layout.*
import androidx.compose.foundation.shape.CircleShape
import androidx.compose.foundation.shape.RoundedCornerShape
import androidx.compose.material.icons.Icons
import androidx.compose.material.icons.filled.ArrowDropDown
import androidx.compose.material.icons.filled.Check
import androidx.compose.material.icons.filled.Close
import androidx.compose.material3.*
import androidx.compose.runtime.*
import androidx.compose.runtime.saveable.rememberSaveable
import androidx.compose.ui.Alignment
import androidx.compose.ui.Modifier
import androidx.compose.ui.draw.clip
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.text.font.FontWeight
import androidx.compose.ui.text.style.TextOverflow
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.sp
import com.silentinput.app.model.AppLanguage
import com.silentinput.app.model.DarkThemePreset
import com.silentinput.app.model.ImeSwitchShortcut
import com.silentinput.app.model.LightThemePreset
import com.silentinput.app.model.QuickEditKeys
import com.silentinput.app.ui.theme.SilentMotion
import com.silentinput.app.ui.theme.darkPaletteFor
import com.silentinput.app.ui.theme.lightPaletteFor
import com.silentinput.app.ui.theme.pressScale
import com.silentinput.app.viewmodel.MainViewModel

@Composable
internal fun MoreSettingsSectionContent(
    viewModel: MainViewModel,
    onOpenHelp: () -> Unit,
    onRequestScrollToBottom: () -> Unit = {}
) {
    val isHapticEnabled by viewModel.isHapticEnabled.collectAsState()
    val isDarkMode by viewModel.isDarkMode.collectAsState()
    val lightThemePreset by viewModel.lightThemePreset.collectAsState()
    val darkThemePreset by viewModel.darkThemePreset.collectAsState()
    val appLanguage by viewModel.appLanguage.collectAsState()
    val showInlineTrackpadInText by viewModel.showInlineTrackpadInText.collectAsState()
    val showSnippetsInText by viewModel.showSnippetsInText.collectAsState()
    val useNativeTouchpad by viewModel.useNativeTouchpad.collectAsState()
    val isNaturalScrolling by viewModel.isNaturalScrolling.collectAsState()
    val imeSwitchKey by viewModel.imeSwitchKey.collectAsState()
    val snippets by viewModel.snippets.collectAsState()
    val quickEditKeys by viewModel.quickEditKeys.collectAsState()
    val strings = LocalAppStrings.current

    Column(
        verticalArrangement = Arrangement.spacedBy(12.dp)
    ) {
        LanguageSettingRow(
            selectedLanguage = appLanguage,
            onSelectLanguage = { viewModel.setAppLanguage(it) }
        )

        SectionDivider()

        ToggleSettingRow(
            title = strings.silentModeTitle,
            subtitle = strings.silentModeSubtitle,
            checked = !isHapticEnabled,
            onCheckedChange = { viewModel.setHapticEnabled(!it) }
        )

        SectionDivider()

        ToggleSettingRow(
            title = strings.darkModeTitle,
            subtitle = strings.darkModeSubtitle,
            checked = isDarkMode,
            onCheckedChange = { viewModel.toggleDarkMode() }
        )

        ThemePalettePickerRow(
            isDarkMode = isDarkMode,
            lightPreset = lightThemePreset,
            darkPreset = darkThemePreset,
            onSelectLightPreset = { viewModel.setLightThemePreset(it) },
            onSelectDarkPreset = { viewModel.setDarkThemePreset(it) }
        )

        SectionDivider()

        ToggleSettingRow(
            title = strings.inlineTrackpadTitle,
            subtitle = strings.inlineTrackpadSubtitle,
            checked = showInlineTrackpadInText,
            onCheckedChange = { viewModel.setShowInlineTrackpadInText(it) }
        )

        SectionDivider()

        ToggleSettingRow(
            title = strings.nativeTouchpadTitle,
            subtitle = strings.nativeTouchpadSubtitle,
            checked = useNativeTouchpad,
            onCheckedChange = { viewModel.setUseNativeTouchpad(it) }
        )

        SectionDivider()

        ToggleSettingRow(
            title = strings.naturalScrollingTitle,
            subtitle = strings.naturalScrollingSubtitle,
            checked = isNaturalScrolling,
            onCheckedChange = { viewModel.setNaturalScrolling(it) }
        )

        SectionDivider()

        ImeSwitchSettingRow(
            selectedShortcut = imeSwitchKey,
            onSelectShortcut = { viewModel.setImeSwitchKey(it) }
        )

        SectionDivider()

        ToggleSettingRow(
            title = strings.showSnippetsTitle,
            subtitle = strings.showSnippetsSubtitle,
            checked = showSnippetsInText,
            onCheckedChange = { viewModel.setShowSnippetsInText(it) }
        )

        SectionDivider()

        CustomSnippetsSection(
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

        SectionDivider()

        MoreSettingsEntryRow(
            title = strings.helpEntryTitle,
            summary = strings.helpEntrySubtitle,
            onClick = onOpenHelp
        )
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
            .padding(vertical = 2.dp),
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
            Surface(
                modifier = Modifier
                    .clip(RoundedCornerShape(10.dp))
                    .clickable { expanded = true },
                shape = RoundedCornerShape(10.dp),
                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.72f),
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.35f))
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    ThemeSwatchDots(swatches = activeSwatches)
                    Text(
                        text = activeName,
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
                    .border(0.75.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.45f), CircleShape)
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
            .padding(vertical = 2.dp),
        verticalAlignment = Alignment.CenterVertically,
        horizontalArrangement = Arrangement.SpaceBetween
    ) {
        Text(
            text = strings.languageSettingTitle,
            fontSize = 14.sp,
            fontWeight = FontWeight.Medium,
            modifier = Modifier.padding(end = 8.dp)
        )

        Box {
            Surface(
                modifier = Modifier
                    .clip(RoundedCornerShape(10.dp))
                    .clickable { expanded = true },
                shape = RoundedCornerShape(10.dp),
                color = MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.72f),
                border = BorderStroke(1.dp, MaterialTheme.colorScheme.outline.copy(alpha = 0.35f))
            ) {
                Row(
                    modifier = Modifier.padding(horizontal = 10.dp, vertical = 7.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.spacedBy(6.dp)
                ) {
                    Text(
                        text = activeLabel,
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

            DropdownMenu(
                expanded = expanded,
                onDismissRequest = { expanded = false },
                modifier = Modifier.widthIn(min = 190.dp)
            ) {
                options.forEach { (lang, label) ->
                    val isSelected = lang == selectedLanguage
                    DropdownMenuItem(
                        text = {
                            Row(
                                modifier = Modifier
                                    .fillMaxWidth()
                                    .clip(RoundedCornerShape(8.dp))
                                    .background(
                                        if (isSelected) {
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
                                    fontWeight = if (isSelected) FontWeight.SemiBold else FontWeight.Normal,
                                    color = MaterialTheme.colorScheme.onSurface
                                )
                                if (isSelected) {
                                    Icon(
                                        imageVector = Icons.Default.Check,
                                        contentDescription = null,
                                        modifier = Modifier.size(15.dp),
                                        tint = MaterialTheme.colorScheme.primary
                                    )
                                }
                            }
                        },
                        onClick = {
                            onSelectLanguage(lang)
                            expanded = false
                        },
                        contentPadding = PaddingValues(horizontal = 6.dp, vertical = 1.dp)
                    )
                }
            }
        }
    }
}

@Composable
private fun LanguageOptionChip(
    label: String,
    selected: Boolean,
    modifier: Modifier = Modifier,
    onClick: () -> Unit
) {
    val interactionSource = remember { MutableInteractionSource() }
    val containerColor by animateColorAsState(
        targetValue = if (selected) {
            MaterialTheme.colorScheme.primary
        } else {
            MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.65f)
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "langChipBg"
    )
    val contentColor by animateColorAsState(
        targetValue = if (selected) {
            MaterialTheme.colorScheme.onPrimary
        } else {
            MaterialTheme.colorScheme.onSurfaceVariant
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "langChipFg"
    )
    Surface(
        modifier = modifier
            .height(34.dp)
            .pressScale(interactionSource, pressedScale = 0.96f)
            .clip(RoundedCornerShape(8.dp))
            .clickable(
                interactionSource = interactionSource,
                indication = LocalIndication.current,
                onClick = onClick
            ),
        shape = RoundedCornerShape(8.dp),
        color = containerColor
    ) {
        Box(
            modifier = Modifier
                .fillMaxSize()
                .padding(horizontal = 6.dp),
            contentAlignment = Alignment.Center
        ) {
            Text(
                text = label,
                fontSize = 11.sp,
                fontWeight = if (selected) FontWeight.Bold else FontWeight.Medium,
                color = contentColor,
                maxLines = 1,
                softWrap = false
            )
        }
    }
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

    LaunchedEffect(normalized) {
        if (normalized.isNotBlank() && !ImeSwitchShortcut.isPreset(normalized)) {
            showCustomInput = true
            customDraft = normalized
        }
    }

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Column {
            Text(strings.imeSwitchTitle, fontSize = 14.sp, fontWeight = FontWeight.Medium)
            if (strings.imeSwitchSubtitle.isNotBlank()) {
                Text(
                    strings.imeSwitchSubtitle,
                    fontSize = 12.sp,
                    color = MaterialTheme.colorScheme.onSurfaceVariant
                )
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            ImeSwitchShortcut.PRESETS.take(3).forEach { preset ->
                LanguageOptionChip(
                    label = ImeSwitchShortcut.formatLabel(preset),
                    selected = !showCustomInput && normalized == preset,
                    modifier = Modifier.weight(1f),
                    onClick = {
                        showCustomInput = false
                        onSelectShortcut(preset)
                    }
                )
            }
        }
        Row(
            modifier = Modifier.fillMaxWidth(),
            horizontalArrangement = Arrangement.spacedBy(8.dp)
        ) {
            ImeSwitchShortcut.PRESETS.drop(3).forEach { preset ->
                LanguageOptionChip(
                    label = ImeSwitchShortcut.formatLabel(preset),
                    selected = !showCustomInput && normalized == preset,
                    modifier = Modifier.weight(1f),
                    onClick = {
                        showCustomInput = false
                        onSelectShortcut(preset)
                    }
                )
            }
            LanguageOptionChip(
                label = strings.imeSwitchPresetCustom,
                selected = showCustomInput || isCustomSaved,
                modifier = Modifier.weight(1f),
                onClick = {
                    showCustomInput = true
                    if (customDraft.isBlank() && normalized.isNotBlank()) {
                        customDraft = normalized
                    }
                }
            )
            LanguageOptionChip(
                label = strings.imeSwitchPresetOff,
                selected = !showCustomInput && normalized.isBlank(),
                modifier = Modifier.weight(1f),
                onClick = {
                    showCustomInput = false
                    onSelectShortcut("")
                }
            )
        }
        AnimatedVisibility(visible = showCustomInput) {
            Row(
                modifier = Modifier.fillMaxWidth(),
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
            .clip(RoundedCornerShape(8.dp))
            .clickable { onCheckedChange(!checked) }
            .padding(vertical = 2.dp),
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

@Composable
private fun CustomSnippetsSection(
    snippets: List<String>,
    onAddSnippet: (String) -> Unit,
    onDeleteSnippet: (Int) -> Unit
) {
    val strings = LocalAppStrings.current
    var newSnippetText by rememberSaveable { mutableStateOf("") }

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
        Text(strings.snippetsTitle, fontSize = 14.sp, fontWeight = FontWeight.Medium)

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

        Column(
            modifier = Modifier.animateContentSize(animationSpec = tween(200, easing = FastOutSlowInEasing)),
            verticalArrangement = Arrangement.spacedBy(6.dp)
        ) {
            snippets.forEachIndexed { index, item ->
                Row(
                    modifier = Modifier
                        .fillMaxWidth()
                        .background(MaterialTheme.colorScheme.surfaceVariant, RoundedCornerShape(8.dp))
                        .padding(horizontal = 10.dp, vertical = 6.dp),
                    verticalAlignment = Alignment.CenterVertically,
                    horizontalArrangement = Arrangement.SpaceBetween
                ) {
                    Text(item, fontSize = 13.sp, modifier = Modifier.weight(1f))
                    IconButton(
                        onClick = { onDeleteSnippet(index) },
                        modifier = Modifier.size(28.dp)
                    ) {
                        Icon(
                            Icons.Default.Close,
                            contentDescription = strings.snippetsDeleteDesc,
                            modifier = Modifier.size(16.dp),
                            tint = MaterialTheme.colorScheme.onSurfaceVariant
                        )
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

    Column(verticalArrangement = Arrangement.spacedBy(8.dp)) {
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
            MaterialTheme.colorScheme.primary
        } else {
            MaterialTheme.colorScheme.surfaceVariant.copy(alpha = 0.72f)
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "qeChipBg"
    )
    val fg by animateColorAsState(
        targetValue = if (selected) {
            MaterialTheme.colorScheme.onPrimary
        } else {
            MaterialTheme.colorScheme.onSurfaceVariant
        },
        animationSpec = tween(SilentMotion.DURATION_STATE_MS),
        label = "qeChipFg"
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
        color = bg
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
