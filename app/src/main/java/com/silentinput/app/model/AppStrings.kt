package com.silentinput.app.model

import android.content.Context
import android.content.res.Configuration
import java.util.Locale
import java.util.concurrent.ConcurrentHashMap

enum class AppLanguage(val prefValue: String, val nativeName: String) {
    SYSTEM("system", "Follow System"),
    ZH("zh", "简体中文"),
    ZH_HANT("zh-hant", "繁體中文"),
    EN("en", "English"),
    PL("pl", "Polski");

    companion object {
        fun fromPref(value: String?): AppLanguage {
            val normalized = value?.trim()?.lowercase(Locale.ROOT)?.replace('_', '-') ?: ""
            if (normalized == "zh-hans" || normalized == "zh-cn" || normalized == "zh-sg") {
                return ZH
            }
            if (normalized == "zh-tw" || normalized == "zh-hk" || normalized == "zh-mo") {
                return ZH_HANT
            }
            return entries.firstOrNull { it.prefValue == normalized } ?: SYSTEM
        }
    }
}

enum class ResolvedLanguage(val bcp47Tag: String, val javaLocale: Locale) {
    ZH("zh-Hans", Locale.SIMPLIFIED_CHINESE),
    ZH_HANT("zh-Hant", Locale.TRADITIONAL_CHINESE),
    EN("en", Locale.ENGLISH),
    PL("pl", Locale.forLanguageTag("pl"))
}

data class TuningParamCopy(
    val short: String,
    val title: String,
    val hint: String
)

data class TrackpadTuningStrings(
    val proTuneBtn: String,
    val presetPrecise: String,
    val presetBalanced: String,
    val presetFast: String,
    val presetRaw: String,
    val antiLiftWhip: String,
    val scrollAxisLock: String,
    val autoGravityRotation: String,
    val catBasic: String,
    val catCurve: String,
    val catCorrection: String,
    val resetDesc: String,
    val closeDesc: String,
    val params: Map<TuningParam, TuningParamCopy>
) {
    fun paramCopy(param: TuningParam): TuningParamCopy = params.getValue(param)

    companion object {
        val ZH: TrackpadTuningStrings get() = AppStrings.ZH.tpTuning
        val ZH_HANT: TrackpadTuningStrings get() = AppStrings.ZH_HANT.tpTuning
        val EN: TrackpadTuningStrings get() = AppStrings.EN.tpTuning
        val PL: TrackpadTuningStrings get() = AppStrings.PL.tpTuning
    }
}

data class QuickEditStrings(
    val title: String,
    val subtitle: String,
    val reset: String,
    val addEditKeyChip: String,
    val newlineBtn: String,
    val enterBtn: String,
    val selectAll: String,
    val copy: String,
    val paste: String,
    val home: String,
    val end: String,
    val optLeft: String,
    val optRight: String,
    val optUp: String,
    val optDown: String,
    val optBackspace: String,
    val optDelete: String,
    val optUndo: String,
    val optImeSwitch: String,
    val optSelectAll: String,
    val optCopy: String,
    val optPaste: String,
    val optHome: String,
    val optEnd: String
) {
    companion object {
        val ZH: QuickEditStrings get() = AppStrings.ZH.quickEdit
        val ZH_HANT: QuickEditStrings get() = AppStrings.ZH_HANT.quickEdit
        val EN: QuickEditStrings get() = AppStrings.EN.quickEdit
        val PL: QuickEditStrings get() = AppStrings.PL.quickEdit
    }
}

data class ClipboardPullStrings(
    val pullBtn: String,
    val dialogTitle: String,
    val refreshDesc: String,
    val closeDesc: String,
    val loading: String,
    val statusComplete: (chars: Int, lines: Int) -> String,
    val statusTruncated: (chars: Int) -> String,
    val previewFoldHint: (totalChars: Int) -> String,
    val expandPreviewBtn: String,
    val insertBtn: String,
    val copyBtn: String,
    val copyTruncatedBtn: String,
    val copiedToast: (chars: Int) -> String,
    val copyFailedToast: String,
    val insertedToast: String,
    val emptyToast: String,
    val disabledToast: String,
    val unavailableToast: String,
    val timeoutToast: String,
    val notConnectedToast: String
) {
    companion object {
        val ZH: ClipboardPullStrings get() = AppStrings.ZH.clipboardPull
        val ZH_HANT: ClipboardPullStrings get() = AppStrings.ZH_HANT.clipboardPull
        val EN: ClipboardPullStrings get() = AppStrings.EN.clipboardPull
        val PL: ClipboardPullStrings get() = AppStrings.PL.clipboardPull
    }
}

object AppLocaleResolver {
    fun resolve(
        language: AppLanguage,
        systemLocale: Locale = Locale.getDefault()
    ): ResolvedLanguage {
        return when (language) {
            AppLanguage.ZH -> ResolvedLanguage.ZH
            AppLanguage.ZH_HANT -> ResolvedLanguage.ZH_HANT
            AppLanguage.EN -> ResolvedLanguage.EN
            AppLanguage.PL -> ResolvedLanguage.PL
            AppLanguage.SYSTEM -> {
                val lang = systemLocale.language.lowercase(Locale.ROOT)
                val script = systemLocale.script.lowercase(Locale.ROOT)
                val country = systemLocale.country.uppercase(Locale.ROOT)
                when {
                    lang == "zh" && (script == "hant" || country in setOf("TW", "HK", "MO")) -> ResolvedLanguage.ZH_HANT
                    lang == "zh" -> ResolvedLanguage.ZH
                    lang == "pl" -> ResolvedLanguage.PL
                    else -> ResolvedLanguage.EN
                }
            }
        }
    }
}

interface AppStrings {
    // Common / Navigation
    val settings: String
    val tabKeyboard: String
    val tabTrackpad: String
    val tabText: String
    val bannerBtDisconnected: String
    val bannerLanDisconnected: String
    val bannerUsbDisconnected: String
    val bannerSettingsAction: String
    val done: String

    // Connection Status Formatter
    val statusFallbackPcName: String
    val statusBtPrefix: String
    val statusBtConnectedTo: (deviceName: String, latText: String) -> String
    val statusBtConnecting: String
    val statusBtDisconnected: String
    val statusLanPrefix: String
    val statusUsbPrefix: String
    val statusPlaintextShortTag: String
    val statusNetConnected: (prefix: String, latText: String, encTag: String) -> String
    val statusVerifyingKey: (prefix: String) -> String
    val statusConnecting: (prefix: String) -> String
    val statusReconnecting: (prefix: String) -> String
    val statusDisconnected: (prefix: String) -> String
    val statusDialogTlsTag: String
    val statusDialogPlaintextTag: String
    val statusDialogConnected: (latStr: String, encStr: String) -> String
    val statusDialogVerifyingKey: String
    val statusDialogVerifyingPairingKey: String
    val statusDialogConnecting: String
    val statusDialogError: (err: String) -> String
    val statusDialogReconnecting: String
    val statusDialogDisconnected: String
    val statusHighLatencyTag: (latencyMs: Long) -> String

    // NetworkClient Errors
    val netErrEmptyIp: String
    val netErrInvalidIp: String
    val lanErrLoopbackNotAllowed: String
    val netErrEmptyToken: String
    val netErrInvalidTokenFormat: String
    val netErrTlsInitFailed: (detail: String?) -> String
    val netErrTooManyAttempts: String
    val netErrWrongToken: String
    val netErrInvalidOrUnauth: String
    val netErrKickedByPc: String
    val netErrTofuMismatch: String
    val netErrTlsHandshakeFailed: String
    val netErrCleartextBlocked: String
    val netErrConnectFailedHost: String
    val netErrTimeout: String
    val netErrGenericFailed: String
    val netErrReconnectExhausted: String
    val netErrOpenFailed: (detail: String?) -> String

    // BluetoothCompanionClient Status
    val btStatusDisconnected: String
    val btStatusConnecting: (deviceName: String) -> String
    val btStatusConnected: (deviceName: String) -> String
    val btStatusConnectFailed: String
    val btStatusAuthFailed: (msg: String?) -> String
    val btStatusConnectionLost: String

    // Settings Dialog
    val settingsTabUsb: String
    val settingsTabLan: String
    val settingsTabBluetooth: String
    val usbProtocolTls: String
    val usbProtocolPlaintext: String
    val lanIpLabel: String
    val lanIpPlaceholder: String
    val lanTokenLabel: String
    val lanTokenPlaceholder: String
    val lanTokenShowDesc: String
    val lanTokenHideDesc: String
    val lanTlsTitle: String
    val lanTlsSubtitleOn: String
    val lanTlsSubtitleOff: String
    val certMismatchTitle: (host: String) -> String
    val certMismatchDetails: (savedFp: String, newFp: String) -> String
    val certTrustAndReconnect: String
    val certPinnedFingerprintLabel: (fp: String) -> String
    val certResetPinnedBtn: String
    val btnConnecting: String
    val btnVerifyingKey: String
    val btnDisconnect: String
    val btnStopReconnect: String
    val btnConnect: String
    val btnCancel: String
    val btnSave: String
    val lanQrScanBtn: String
    val lanQrScanTitle: String
    val lanQrScanHint: String
    val lanQrInvalidErr: String
    val lanQrNoIpErr: String
    val lanQrCameraDenied: String
    val lanQrCameraError: String
    val lanQrProbingIp: String
    val lanQrPickIpTitle: (hostName: String) -> String
    val lanQrPickIpHint: String
    val lanQrReachableTag: String
    val lanQrPairedToast: (name: String, endpoint: String) -> String
    val lanSavedHostsTitle: String
    val lanSavedHostActiveTag: String
    val lanSavedHostNeedsKeyTag: String
    val lanSavedHostRenameTitle: String
    val lanSavedHostNameLabel: String
    val lanSavedHostRenameDesc: String
    val lanSavedHostDeleteDesc: String
    val lanSavedHostStarAddDesc: String
    val lanSavedHostStarRemoveDesc: String
    val lanSavedHostNeedsKeyToast: String
    val btSystemTitle: String
    val btSystemNoPermission: String
    val btSystemOnCount: (count: Int) -> String
    val btSystemOff: String
    val btRefreshContentDesc: String
    val btPermissionCardBody: String
    val btGrantPermissionBtn: String
    val btDisabledHint: String
    val btConnectedToLabel: (name: String, latStr: String) -> String
    val btDisconnectBtn: String
    val btConnectingFallback: String
    val btFavoriteDevicesTitle: String
    val btFavoriteTip: String
    val btPairedDevicesTitle: (count: Int) -> String
    val btPairedEmptySummary: String
    val btPairedNonEmptySummary: String
    val btPairedEmptyBody: String
    val btStarRemoveDesc: String
    val btStarAddDesc: String
    val btLastUsedBadge: String
    val btComputerDevice: (address: String) -> String
    val btRowConnecting: String
    val btRowConnect: String
    val btShowMoreDevices: (count: Int) -> String
    val btHideMoreDevices: String
    val collapseDesc: String
    val expandDesc: String

    // More Settings & Language
    val settingsSectionAppearance: String
    val settingsSectionInput: String
    val settingsSectionTextTools: String
    val lanManualConfigTitle: String
    val moreSettingsTitle: String
    val moreSettingsSummary: (silentOn: Boolean, darkOn: Boolean, langLabel: String, snippetCount: Int) -> String
    val languageSettingTitle: String
    val languageOptionSystem: String
    val languageOptionZh: String
    val languageOptionZhHant: String
    val languageOptionEn: String
    val languageOptionPl: String
    val languageShortSystem: String
    val languageShortZh: String
    val languageShortZhHant: String
    val languageShortEn: String
    val languageShortPl: String
    val hapticFeedbackTitle: String
    val darkModeTitle: String
    val darkModeSubtitle: String
    val lightThemeTitle: String
    val darkThemeTitle: String
    val inlineTrackpadTitle: String
    val inlineTrackpadSubtitle: String
    val imeSwitchTitle: String
    val imeSwitchSubtitle: String
    val imeSwitchPresetCustom: String
    val imeSwitchPresetOff: String
    val imeSwitchCustomPlaceholder: String
    val imeSwitchSaveBtn: String
    val imeSwitchQuickChip: (label: String) -> String
    val imeSwitchQuickMenuSettings: String
    val snippetsTitle: String
    val snippetsPlaceholder: String
    val snippetsAddBtn: String
    val snippetsDeleteDesc: String
    val showSnippetsTitle: String
    val showSnippetsSubtitle: String

    // Help & About
    val helpEntryTitle: String
    val helpEntrySubtitle: String
    val helpDialogTitle: String
    val helpVersionLicense: (versionName: String) -> String
    val helpDaemonVersion: (version: String) -> String
    val helpProjectSummary: String
    val helpLinksTitle: String
    val helpRepoLabel: String
    val helpReleasesLabel: String
    val helpIssuesLabel: String
    val helpCopyAction: String
    val helpCopiedFeedback: String
    val helpOpenAction: String
    val helpTipsTitle: String
    val helpTipsBody: String

    // Keyboard Screen
    val kbShortcutsTitle: String
    val kbImeSwitch: String
    val kbImeSwitchCustom: (label: String) -> String
    val kbSpace: String
    val kbEnter: String
    val kbBackspace: String
    val kbCopy: String
    val kbPaste: String
    val kbUndo: String
    val kbSelectAll: String
    val kbScreenshot: String
    val kbModifiersPending: (prefix: String) -> String
    val kbModifiersTitle: String
    val kbModifiersTapHint: String
    val kbCollapseMiniFull: String
    val kbExpandMiniFull: String
    val kbMiniTabAlphaNum: String
    val kbMiniTabFNav: String
    val kbLandscapeBtn: String
    val kbLandscapeExitBtn: String
    val kbLandscapeFnToggle: String
    val kbLandscapeDisconnectedChip: String
    val kbLandscapeModHint: String
    val kbNavigationTitle: String

    // Trackpad Screen
    val tpHoldingLeftBtn: String
    val tpDragSelectBtn: String
    val tpScreenshotBtn: String
    val tpHoldingHint: String
    val tpDefaultHint: String
    val tpNativeHint: String
    val tpSurfaceStandaloneDefaultHint: String
    val tpReleaseLeftBtn: String
    val tpLeftBtn: String
    val tpRightBtn: String
    val tpSensitivityLabel: (formatted: String) -> String
    val tpTuning: TrackpadTuningStrings

    // Text Sender Screen
    val txtTitle: String
    val txtPlaceholder: String
    val txtPasswordPlaceholder: String
    val txtPasswordShowDesc: String
    val txtPasswordHideDesc: String
    val txtPasswordKeyboardAllowUnicodeDesc: String
    val txtPasswordKeyboardSafeDesc: String
    val txtPasswordImeBtn: String
    val txtPasswordLeaveTitle: String
    val txtPasswordLeaveMessage: String
    val txtPasswordLeaveConfirm: String
    val txtPasswordLeaveCancel: String
    val txtClearInputDesc: String
    val txtTargetTerminal: String
    val txtTargetApp: String
    val txtTargetDirect: String
    val txtDirectHeadlessUnsupportedError: String
    val txtDirectLargeUnicodeWarning: (count: Int) -> String
    val txtOptionEnter: String
    val txtOptionClear: String
    val txtSendToPc: String
    val txtUndoBtn: String
    val txtAddSnippetChip: String
    val txtCursorEditTitle: String
    val txtCursorBackspace: String
    val txtCursorEnter: String
    val txtInlineTrackpadHint: String
    val txtInlineNativeTrackpadHint: String
    val txtTextTooLongError: (limit: Int) -> String
    val txtQueueBusyToast: String
    val quickEdit: QuickEditStrings
    val clipboardPull: ClipboardPullStrings

    companion object {
        private val jvmCache = ConcurrentHashMap<ResolvedLanguage, AppStrings>()

        val ZH: AppStrings get() = forResolved(ResolvedLanguage.ZH)
        val ZH_HANT: AppStrings get() = forResolved(ResolvedLanguage.ZH_HANT)
        val EN: AppStrings get() = forResolved(ResolvedLanguage.EN)
        val PL: AppStrings get() = forResolved(ResolvedLanguage.PL)

        fun forResolved(language: ResolvedLanguage, context: Context? = null): AppStrings {
            if (context != null) {
                val localizedConfig = Configuration(context.resources.configuration).apply {
                    setLocale(language.javaLocale)
                }
                val localizedContext = context.createConfigurationContext(localizedConfig)
                return KeyBackedAppStrings(ResourceStringResolver(localizedContext))
            }
            return jvmCache.getOrPut(language) {
                KeyBackedAppStrings(XmlStringResolver(language))
            }
        }

        fun forLanguage(
            language: AppLanguage,
            systemLocale: Locale = Locale.getDefault(),
            context: Context? = null
        ): AppStrings {
            return forResolved(AppLocaleResolver.resolve(language, systemLocale), context)
        }
    }
}
