package com.silentinput.app.model

import android.content.Context
import java.io.File
import java.util.concurrent.ConcurrentHashMap
import javax.xml.parsers.DocumentBuilderFactory

internal fun interface StringResolver {
    fun get(key: String, vararg args: Any): String
}

internal class ResourceStringResolver(
    private val localizedContext: Context
) : StringResolver {
    override fun get(key: String, vararg args: Any): String {
        val resId = AndroidStringIds.KEY_TO_RES_ID[key]
            ?: error("Missing Android string resource mapping for key: $key")
        return if (args.isEmpty()) {
            localizedContext.getString(resId)
        } else {
            localizedContext.getString(resId, *args)
        }
    }
}

/**
 * Pure-JVM fallback resolver that reads `res/values-{locale}/strings.xml` directly so unit tests
 * verify the actual XML translations without Robolectric or duplicated Kotlin string tables.
 */
internal class XmlStringResolver(
    private val language: ResolvedLanguage
) : StringResolver {
    private val strings: Map<String, String> = loadXmlMap(language)

    override fun get(key: String, vararg args: Any): String {
        val pattern = strings[key]
            ?: error("Missing XML string key '$key' for ${language.bcp47Tag}")
        return if (args.isEmpty()) {
            pattern
        } else {
            String.format(language.javaLocale, pattern, *args)
        }
    }

    companion object {
        private val parsedCache = ConcurrentHashMap<ResolvedLanguage, Map<String, String>>()

        internal fun findResDir(): File {
            val candidates = listOf(
                File("app/src/main/res"),
                File("src/main/res"),
                File("../app/src/main/res")
            )
            return candidates.firstOrNull { it.isDirectory && File(it, "values/strings.xml").isFile }
                ?: error("Cannot locate app/src/main/res from working dir: ${File(".").absolutePath}")
        }

        internal fun xmlFolderFor(language: ResolvedLanguage): String {
            return when (language) {
                ResolvedLanguage.EN -> "values"
                ResolvedLanguage.ZH -> "values-zh-rCN"
                ResolvedLanguage.ZH_HANT -> "values-zh-rTW"
                ResolvedLanguage.PL -> "values-pl"
            }
        }

        internal fun parseStringsXml(xmlFile: File): Map<String, String> {
            val factory = DocumentBuilderFactory.newInstance()
            val builder = factory.newDocumentBuilder()
            val doc = builder.parse(xmlFile)
            val nodes = doc.getElementsByTagName("string")
            val result = LinkedHashMap<String, String>(nodes.length)
            for (i in 0 until nodes.length) {
                val node = nodes.item(i)
                val name = node.attributes?.getNamedItem("name")?.nodeValue ?: continue
                result[name] = unescapeAndroidXmlString(node.textContent ?: "")
            }
            return result
        }

        private fun loadXmlMap(language: ResolvedLanguage): Map<String, String> {
            return parsedCache.getOrPut(language) {
                val resDir = findResDir()
                val file = File(resDir, "${xmlFolderFor(language)}/strings.xml")
                parseStringsXml(file)
            }
        }

        internal fun unescapeAndroidXmlString(raw: String): String {
            val sb = StringBuilder(raw.length)
            var i = 0
            while (i < raw.length) {
                val ch = raw[i]
                if (ch == '\\' && i + 1 < raw.length) {
                    when (val next = raw[i + 1]) {
                        'n' -> sb.append('\n')
                        't' -> sb.append('\t')
                        '\'' -> sb.append('\'')
                        '"' -> sb.append('"')
                        '\\' -> sb.append('\\')
                        else -> {
                            sb.append('\\')
                            sb.append(next)
                        }
                    }
                    i += 2
                } else {
                    sb.append(ch)
                    i += 1
                }
            }
            return sb.toString()
        }
    }
}

internal class KeyBackedAppStrings(
    private val resolver: StringResolver
) : AppStrings {
    private fun s(key: String, vararg args: Any): String = resolver.get(key, *args)

    // Common / Navigation
    override val settings: String get() = s("settings")
    override val tabKeyboard: String get() = s("tab_keyboard")
    override val tabTrackpad: String get() = s("tab_trackpad")
    override val tabText: String get() = s("tab_text")
    override val bannerBtDisconnected: String get() = s("banner_bt_disconnected")
    override val bannerLanDisconnected: String get() = s("banner_lan_disconnected")
    override val bannerUsbDisconnected: String get() = s("banner_usb_disconnected")
    override val bannerSettingsAction: String get() = s("banner_settings_action")
    override val done: String get() = s("done")

    // Connection Status Formatter
    override val statusFallbackPcName: String get() = s("status_fallback_pc_name")
    override val statusBtPrefix: String get() = s("status_bt_prefix")
    override val statusBtConnectedTo: (deviceName: String, latText: String) -> String =
        { deviceName, latText -> s("status_bt_connected_to", deviceName, latText) }
    override val statusBtConnecting: String get() = s("status_bt_connecting")
    override val statusBtDisconnected: String get() = s("status_bt_disconnected")
    override val statusLanPrefix: String get() = s("status_lan_prefix")
    override val statusUsbPrefix: String get() = s("status_usb_prefix")
    override val statusPlaintextShortTag: String get() = s("status_plaintext_short_tag")
    override val statusNetConnected: (prefix: String, latText: String, encTag: String) -> String =
        { prefix, latText, encTag -> s("status_net_connected", prefix, latText, encTag) }
    override val statusVerifyingKey: (prefix: String) -> String =
        { prefix -> s("status_verifying_key", prefix) }
    override val statusConnecting: (prefix: String) -> String =
        { prefix -> s("status_connecting", prefix) }
    override val statusReconnecting: (prefix: String) -> String =
        { prefix -> s("status_reconnecting", prefix) }
    override val statusDisconnected: (prefix: String) -> String =
        { prefix -> s("status_disconnected", prefix) }
    override val statusDialogTlsTag: String get() = s("status_dialog_tls_tag")
    override val statusDialogPlaintextTag: String get() = s("status_dialog_plaintext_tag")
    override val statusDialogConnected: (latStr: String, encStr: String) -> String =
        { latStr, encStr -> s("status_dialog_connected", latStr, encStr) }
    override val statusDialogVerifyingKey: String get() = s("status_dialog_verifying_key")
    override val statusDialogVerifyingPairingKey: String get() = s("status_dialog_verifying_pairing_key")
    override val statusDialogConnecting: String get() = s("status_dialog_connecting")
    override val statusDialogError: (err: String) -> String =
        { err -> s("status_dialog_error", err) }
    override val statusDialogReconnecting: String get() = s("status_dialog_reconnecting")
    override val statusDialogDisconnected: String get() = s("status_dialog_disconnected")
    override val statusHighLatencyTag: (latencyMs: Long) -> String =
        { latencyMs -> s("status_high_latency_tag", latencyMs) }

    // NetworkClient Errors
    override val netErrEmptyIp: String get() = s("net_err_empty_ip")
    override val netErrInvalidIp: String get() = s("net_err_invalid_ip")
    override val lanErrLoopbackNotAllowed: String get() = s("lan_err_loopback_not_allowed")
    override val netErrEmptyToken: String get() = s("net_err_empty_token")
    override val netErrInvalidTokenFormat: String get() = s("net_err_invalid_token_format")
    override val netErrTlsInitFailed: (detail: String?) -> String =
        { detail -> s("net_err_tls_init_failed", detail ?: s("common_unknown_error")) }
    override val netErrTooManyAttempts: String get() = s("net_err_too_many_attempts")
    override val netErrWrongToken: String get() = s("net_err_wrong_token")
    override val netErrInvalidOrUnauth: String get() = s("net_err_invalid_or_unauth")
    override val netErrKickedByPc: String get() = s("net_err_kicked_by_pc")
    override val netErrTofuMismatch: String get() = s("net_err_tofu_mismatch")
    override val netErrTlsHandshakeFailed: String get() = s("net_err_tls_handshake_failed")
    override val netErrCleartextBlocked: String get() = s("net_err_cleartext_blocked")
    override val netErrConnectFailedHost: String get() = s("net_err_connect_failed_host")
    override val netErrTimeout: String get() = s("net_err_timeout")
    override val netErrGenericFailed: String get() = s("net_err_generic_failed")
    override val netErrReconnectExhausted: String get() = s("net_err_reconnect_exhausted")
    override val netErrOpenFailed: (detail: String?) -> String =
        { detail -> s("net_err_open_failed", detail ?: s("common_unknown_error")) }

    // BluetoothCompanionClient Status
    override val btStatusDisconnected: String get() = s("bt_status_disconnected")
    override val btStatusConnecting: (deviceName: String) -> String =
        { deviceName -> s("bt_status_connecting", deviceName) }
    override val btStatusConnected: (deviceName: String) -> String =
        { deviceName -> s("bt_status_connected", deviceName) }
    override val btStatusConnectFailed: String get() = s("bt_status_connect_failed")
    override val btStatusAuthFailed: (msg: String?) -> String =
        { msg -> s("bt_status_auth_failed", msg?.takeIf { it.isNotBlank() } ?: s("bt_auth_wrong_key_short")) }
    override val btStatusConnectionLost: String get() = s("bt_status_connection_lost")

    // Settings Dialog
    override val settingsTabUsb: String get() = s("settings_tab_usb")
    override val settingsTabLan: String get() = s("settings_tab_lan")
    override val settingsTabBluetooth: String get() = s("settings_tab_bluetooth")
    override val usbProtocolTls: String get() = s("usb_protocol_tls")
    override val usbProtocolPlaintext: String get() = s("usb_protocol_plaintext")
    override val lanIpLabel: String get() = s("lan_ip_label")
    override val lanIpPlaceholder: String get() = s("lan_ip_placeholder")
    override val lanTokenLabel: String get() = s("lan_token_label")
    override val lanTokenPlaceholder: String get() = s("lan_token_placeholder")
    override val lanTokenShowDesc: String get() = s("lan_token_show_desc")
    override val lanTokenHideDesc: String get() = s("lan_token_hide_desc")
    override val lanTlsTitle: String get() = s("lan_tls_title")
    override val lanTlsSubtitleOn: String get() = s("lan_tls_subtitle_on")
    override val lanTlsSubtitleOff: String get() = s("lan_tls_subtitle_off")
    override val certMismatchTitle: (host: String) -> String =
        { host -> s("cert_mismatch_title", host) }
    override val certMismatchDetails: (savedFp: String, newFp: String) -> String =
        { savedFp, newFp -> s("cert_mismatch_details", savedFp, newFp) }
    override val certTrustAndReconnect: String get() = s("cert_trust_and_reconnect")
    override val certPinnedFingerprintLabel: (fp: String) -> String =
        { fp -> s("cert_pinned_fingerprint_label", fp) }
    override val certResetPinnedBtn: String get() = s("cert_reset_pinned_btn")
    override val btnConnecting: String get() = s("btn_connecting")
    override val btnVerifyingKey: String get() = s("btn_verifying_key")
    override val btnDisconnect: String get() = s("btn_disconnect")
    override val btnStopReconnect: String get() = s("btn_stop_reconnect")
    override val btnConnect: String get() = s("btn_connect")
    override val btnCancel: String get() = s("btn_cancel")
    override val btnSave: String get() = s("btn_save")
    override val lanQrScanBtn: String get() = s("lan_qr_scan_btn")
    override val lanQrScanTitle: String get() = s("lan_qr_scan_title")
    override val lanQrScanHint: String get() = s("lan_qr_scan_hint")
    override val lanQrInvalidErr: String get() = s("lan_qr_invalid_err")
    override val lanQrNoIpErr: String get() = s("lan_qr_no_ip_err")
    override val lanQrCameraDenied: String get() = s("lan_qr_camera_denied")
    override val lanQrCameraError: String get() = s("lan_qr_camera_error")
    override val lanQrProbingIp: String get() = s("lan_qr_probing_ip")
    override val lanQrPickIpTitle: (hostName: String) -> String =
        { hostName -> s("lan_qr_pick_ip_title", hostName) }
    override val lanQrPickIpHint: String get() = s("lan_qr_pick_ip_hint")
    override val lanQrReachableTag: String get() = s("lan_qr_reachable_tag")
    override val lanQrPairedToast: (name: String, endpoint: String) -> String =
        { name, endpoint -> s("lan_qr_paired_toast", name, endpoint) }
    override val lanSavedHostsTitle: String get() = s("lan_saved_hosts_title")
    override val lanSavedHostActiveTag: String get() = s("lan_saved_host_active_tag")
    override val lanSavedHostNeedsKeyTag: String get() = s("lan_saved_host_needs_key_tag")
    override val lanSavedHostRenameTitle: String get() = s("lan_saved_host_rename_title")
    override val lanSavedHostNameLabel: String get() = s("lan_saved_host_name_label")
    override val lanSavedHostRenameDesc: String get() = s("lan_saved_host_rename_desc")
    override val lanSavedHostDeleteDesc: String get() = s("lan_saved_host_delete_desc")
    override val lanSavedHostStarAddDesc: String get() = s("lan_saved_host_star_add_desc")
    override val lanSavedHostStarRemoveDesc: String get() = s("lan_saved_host_star_remove_desc")
    override val lanSavedHostNeedsKeyToast: String get() = s("lan_saved_host_needs_key_toast")
    override val btSystemTitle: String get() = s("bt_system_title")
    override val btSystemNoPermission: String get() = s("bt_system_no_permission")
    override val btSystemOnCount: (count: Int) -> String =
        { count -> s("bt_system_on_count", count) }
    override val btSystemOff: String get() = s("bt_system_off")
    override val btRefreshContentDesc: String get() = s("bt_refresh_content_desc")
    override val btPermissionCardBody: String get() = s("bt_permission_card_body")
    override val btGrantPermissionBtn: String get() = s("bt_grant_permission_btn")
    override val btDisabledHint: String get() = s("bt_disabled_hint")
    override val btConnectedToLabel: (name: String, latStr: String) -> String =
        { name, latStr -> s("bt_connected_to_label", name, latStr) }
    override val btDisconnectBtn: String get() = s("bt_disconnect_btn")
    override val btConnectingFallback: String get() = s("bt_connecting_fallback")
    override val btFavoriteDevicesTitle: String get() = s("bt_favorite_devices_title")
    override val btFavoriteTip: String get() = s("bt_favorite_tip")
    override val btPairedDevicesTitle: (count: Int) -> String =
        { count -> s("bt_paired_devices_title", count) }
    override val btPairedEmptySummary: String get() = s("bt_paired_empty_summary")
    override val btPairedNonEmptySummary: String get() = s("bt_paired_non_empty_summary")
    override val btPairedEmptyBody: String get() = s("bt_paired_empty_body")
    override val btStarRemoveDesc: String get() = s("bt_star_remove_desc")
    override val btStarAddDesc: String get() = s("bt_star_add_desc")
    override val btLastUsedBadge: String get() = s("bt_last_used_badge")
    override val btComputerDevice: (address: String) -> String =
        { address -> s("bt_computer_device", address) }
    override val btRowConnecting: String get() = s("bt_row_connecting")
    override val btRowConnect: String get() = s("bt_row_connect")
    override val btShowMoreDevices: (count: Int) -> String =
        { count -> s("bt_show_more_devices", count) }
    override val btHideMoreDevices: String get() = s("bt_hide_more_devices")
    override val collapseDesc: String get() = s("collapse_desc")
    override val expandDesc: String get() = s("expand_desc")

    // More Settings & Language
    override val settingsSectionAppearance: String get() = s("settings_section_appearance")
    override val settingsSectionInput: String get() = s("settings_section_input")
    override val settingsSectionTextTools: String get() = s("settings_section_text_tools")
    override val lanManualConfigTitle: String get() = s("lan_manual_config_title")
    override val moreSettingsTitle: String get() = s("more_settings_title")
    override val moreSettingsSummary: (silentOn: Boolean, darkOn: Boolean, langLabel: String, snippetCount: Int) -> String =
        { silentOn, darkOn, langLabel, snippetCount ->
            s(
                "more_settings_summary",
                if (silentOn) s("state_on_short") else s("state_off_short"),
                if (darkOn) s("theme_dark_short") else s("theme_light_short"),
                langLabel,
                snippetCount
            )
        }
    override val languageSettingTitle: String get() = s("language_setting_title")
    override val languageOptionSystem: String get() = s("language_option_system")
    override val languageOptionZh: String get() = s("language_option_zh")
    override val languageOptionZhHant: String get() = s("language_option_zh_hant")
    override val languageOptionEn: String get() = s("language_option_en")
    override val languageOptionPl: String get() = s("language_option_pl")
    override val languageShortSystem: String get() = s("language_short_system")
    override val languageShortZh: String get() = s("language_short_zh")
    override val languageShortZhHant: String get() = s("language_short_zh_hant")
    override val languageShortEn: String get() = s("language_short_en")
    override val languageShortPl: String get() = s("language_short_pl")
    override val hapticFeedbackTitle: String get() = s("haptic_feedback_title")
    override val darkModeTitle: String get() = s("dark_mode_title")
    override val darkModeSubtitle: String get() = s("dark_mode_subtitle")
    override val lightThemeTitle: String get() = s("light_theme_title")
    override val darkThemeTitle: String get() = s("dark_theme_title")
    override val inlineTrackpadTitle: String get() = s("inline_trackpad_title")
    override val inlineTrackpadSubtitle: String get() = s("inline_trackpad_subtitle")
    override val imeSwitchTitle: String get() = s("ime_switch_title")
    override val imeSwitchSubtitle: String get() = s("ime_switch_subtitle")
    override val imeSwitchPresetCustom: String get() = s("ime_switch_preset_custom")
    override val imeSwitchPresetOff: String get() = s("ime_switch_preset_off")
    override val imeSwitchCustomPlaceholder: String get() = s("ime_switch_custom_placeholder")
    override val imeSwitchSaveBtn: String get() = s("ime_switch_save_btn")
    override val imeSwitchQuickChip: (label: String) -> String =
        { label -> s("ime_switch_quick_chip", label) }
    override val imeSwitchQuickMenuSettings: String get() = s("ime_switch_quick_menu_settings")
    override val snippetsTitle: String get() = s("snippets_title")
    override val snippetsPlaceholder: String get() = s("snippets_placeholder")
    override val snippetsAddBtn: String get() = s("snippets_add_btn")
    override val snippetsDeleteDesc: String get() = s("snippets_delete_desc")
    override val showSnippetsTitle: String get() = s("show_snippets_title")
    override val showSnippetsSubtitle: String get() = s("show_snippets_subtitle")

    // Help & About
    override val helpEntryTitle: String get() = s("help_entry_title")
    override val helpEntrySubtitle: String get() = s("help_entry_subtitle")
    override val helpDialogTitle: String get() = s("help_dialog_title")
    override val helpVersionLicense: (versionName: String) -> String =
        { versionName -> s("help_version_license", versionName) }
    override val helpDaemonVersion: (version: String) -> String =
        { version -> s("help_daemon_version", version) }
    override val helpProjectSummary: String get() = s("help_project_summary")
    override val helpLinksTitle: String get() = s("help_links_title")
    override val helpRepoLabel: String get() = s("help_repo_label")
    override val helpReleasesLabel: String get() = s("help_releases_label")
    override val helpIssuesLabel: String get() = s("help_issues_label")
    override val helpCopyAction: String get() = s("help_copy_action")
    override val helpCopiedFeedback: String get() = s("help_copied_feedback")
    override val helpOpenAction: String get() = s("help_open_action")
    override val helpTipsTitle: String get() = s("help_tips_title")
    override val helpTipsBody: String get() = s("help_tips_body")

    // Keyboard Screen
    override val kbShortcutsTitle: String get() = s("kb_shortcuts_title")
    override val kbImeSwitch: String get() = s("kb_ime_switch")
    override val kbImeSwitchCustom: (label: String) -> String =
        { label -> s("kb_ime_switch_custom", label) }
    override val kbSpace: String get() = s("kb_space")
    override val kbEnter: String get() = s("kb_enter")
    override val kbBackspace: String get() = s("kb_backspace")
    override val kbCopy: String get() = s("kb_copy")
    override val kbPaste: String get() = s("kb_paste")
    override val kbUndo: String get() = s("kb_undo")
    override val kbSelectAll: String get() = s("kb_select_all")
    override val kbScreenshot: String get() = s("kb_screenshot")
    override val kbModifiersPending: (prefix: String) -> String =
        { prefix -> s("kb_modifiers_pending", prefix) }
    override val kbModifiersTitle: String get() = s("kb_modifiers_title")
    override val kbModifiersTapHint: String get() = s("kb_modifiers_tap_hint")
    override val kbCollapseMiniFull: String get() = s("kb_collapse_mini_full")
    override val kbExpandMiniFull: String get() = s("kb_expand_mini_full")
    override val kbMiniTabAlphaNum: String get() = s("kb_mini_tab_alpha_num")
    override val kbMiniTabFNav: String get() = s("kb_mini_tab_f_nav")
    override val kbLandscapeBtn: String get() = s("kb_landscape_btn")
    override val kbLandscapeExitBtn: String get() = s("kb_landscape_exit_btn")
    override val kbLandscapeFnToggle: String get() = s("kb_landscape_fn_toggle")
    override val kbLandscapeDisconnectedChip: String get() = s("kb_landscape_disconnected_chip")
    override val kbLandscapeModHint: String get() = s("kb_landscape_mod_hint")
    override val kbNavigationTitle: String get() = s("kb_navigation_title")

    // Trackpad Screen
    override val tpHoldingLeftBtn: String get() = s("tp_holding_left_btn")
    override val tpDragSelectBtn: String get() = s("tp_drag_select_btn")
    override val tpScreenshotBtn: String get() = s("tp_screenshot_btn")
    override val tpHoldingHint: String get() = s("tp_holding_hint")
    override val tpDefaultHint: String get() = s("tp_default_hint")
    override val tpNativeHint: String get() = s("tp_native_hint")
    override val tpSurfaceStandaloneDefaultHint: String get() = s("tp_surface_standalone_default_hint")
    override val tpReleaseLeftBtn: String get() = s("tp_release_left_btn")
    override val tpLeftBtn: String get() = s("tp_left_btn")
    override val tpRightBtn: String get() = s("tp_right_btn")
    override val tpSensitivityLabel: (formatted: String) -> String =
        { formatted -> s("tp_sensitivity_label", formatted) }

    override val tpTuning: TrackpadTuningStrings by lazy {
        val paramKeys = mapOf(
            TuningParam.POINTER_SPEED to "pointer_speed",
            TuningParam.SCROLL_SPEED to "scroll_speed",
            TuningParam.POINTER_ACCEL to "pointer_accel",
            TuningParam.SMOOTHING to "smoothing",
            TuningParam.DEADZONE to "deadzone",
            TuningParam.MULTI_TOUCH_COALESCE to "multi_touch_coalesce",
            TuningParam.Y_AXIS_RATIO to "y_axis_ratio",
            TuningParam.LOW_SPEED_PRECISION to "low_speed_precision",
            TuningParam.ACCEL_THRESHOLD to "accel_threshold",
            TuningParam.ACCEL_CURVE to "accel_curve",
            TuningParam.SPEED_CAP to "speed_cap",
            TuningParam.POINTER_INERTIA to "pointer_inertia",
            TuningParam.ROTATION_DEG to "rotation_deg",
            TuningParam.ANGLE_SNAPPING to "angle_snapping",
            TuningParam.EDGE_PALM_MM to "edge_palm_mm",
            TuningParam.PREDICTION_MS to "prediction_ms",
            TuningParam.SCROLL_FLING_FRICTION to "scroll_fling_friction",
            TuningParam.TAP_TOLERANCE_MM to "tap_tolerance_mm"
        )
        TrackpadTuningStrings(
            proTuneBtn = s("tp_tune_pro_btn"),
            presetPrecise = s("tp_tune_preset_precise"),
            presetBalanced = s("tp_tune_preset_balanced"),
            presetFast = s("tp_tune_preset_fast"),
            presetRaw = s("tp_tune_preset_raw"),
            antiLiftWhip = s("tp_tune_anti_lift_whip"),
            scrollAxisLock = s("tp_tune_scroll_axis_lock"),
            autoGravityRotation = s("tp_tune_auto_gravity_rotation"),
            catBasic = s("tp_tune_cat_basic"),
            catCurve = s("tp_tune_cat_curve"),
            catCorrection = s("tp_tune_cat_correction"),
            resetDesc = s("tp_tune_reset_desc"),
            closeDesc = s("tp_tune_close_desc"),
            params = paramKeys.mapValues { (_, slug) ->
                TuningParamCopy(
                    short = s("tp_param_${slug}_short"),
                    title = s("tp_param_${slug}_title"),
                    hint = s("tp_param_${slug}_hint")
                )
            }
        )
    }

    // Text Sender Screen
    override val txtTitle: String get() = s("txt_title")
    override val txtPlaceholder: String get() = s("txt_placeholder")
    override val txtPasswordPlaceholder: String get() = s("txt_password_placeholder")
    override val txtPasswordShowDesc: String get() = s("txt_password_show_desc")
    override val txtPasswordHideDesc: String get() = s("txt_password_hide_desc")
    override val txtPasswordKeyboardAllowUnicodeDesc: String get() = s("txt_password_keyboard_allow_unicode_desc")
    override val txtPasswordKeyboardSafeDesc: String get() = s("txt_password_keyboard_safe_desc")
    override val txtPasswordImeBtn: String get() = s("txt_password_ime_btn")
    override val txtPasswordLeaveTitle: String get() = s("txt_password_leave_title")
    override val txtPasswordLeaveMessage: String get() = s("txt_password_leave_message")
    override val txtPasswordLeaveConfirm: String get() = s("txt_password_leave_confirm")
    override val txtPasswordLeaveCancel: String get() = s("txt_password_leave_cancel")
    override val txtClearInputDesc: String get() = s("txt_clear_input_desc")
    override val txtTargetTerminal: String get() = s("txt_target_terminal")
    override val txtTargetApp: String get() = s("txt_target_app")
    override val txtTargetDirect: String get() = s("txt_target_direct")
    override val txtDirectHeadlessUnsupportedError: String get() = s("txt_direct_headless_unsupported_error")
    override val txtDirectLargeUnicodeWarning: (count: Int) -> String =
        { count -> s("txt_direct_large_unicode_warning", count) }
    override val txtOptionEnter: String get() = s("txt_option_enter")
    override val txtOptionClear: String get() = s("txt_option_clear")
    override val txtSendToPc: String get() = s("txt_send_to_pc")
    override val txtUndoBtn: String get() = s("txt_undo_btn")
    override val txtAddSnippetChip: String get() = s("txt_add_snippet_chip")
    override val txtCursorEditTitle: String get() = s("txt_cursor_edit_title")
    override val txtCursorBackspace: String get() = s("txt_cursor_backspace")
    override val txtCursorEnter: String get() = s("txt_cursor_enter")
    override val txtInlineTrackpadHint: String get() = s("txt_inline_trackpad_hint")
    override val txtInlineNativeTrackpadHint: String get() = s("txt_inline_native_trackpad_hint")
    override val txtTextTooLongError: (limit: Int) -> String =
        { limit -> s("txt_text_too_long_error", limit) }
    override val txtQueueBusyToast: String get() = s("txt_queue_busy_toast")

    override val quickEdit: QuickEditStrings by lazy {
        QuickEditStrings(
            title = s("quick_edit_title"),
            subtitle = s("quick_edit_subtitle"),
            reset = s("quick_edit_reset"),
            addEditKeyChip = s("quick_edit_add_chip"),
            newlineBtn = s("quick_edit_newline_btn"),
            enterBtn = s("quick_edit_enter_btn"),
            selectAll = s("quick_edit_select_all"),
            copy = s("quick_edit_copy"),
            paste = s("quick_edit_paste"),
            home = s("quick_edit_home"),
            end = s("quick_edit_end"),
            optLeft = s("quick_edit_opt_left"),
            optRight = s("quick_edit_opt_right"),
            optUp = s("quick_edit_opt_up"),
            optDown = s("quick_edit_opt_down"),
            optBackspace = s("quick_edit_opt_backspace"),
            optDelete = s("quick_edit_opt_delete"),
            optUndo = s("quick_edit_opt_undo"),
            optImeSwitch = s("quick_edit_opt_ime_switch"),
            optSelectAll = s("quick_edit_opt_select_all"),
            optCopy = s("quick_edit_opt_copy"),
            optPaste = s("quick_edit_opt_paste"),
            optHome = s("quick_edit_opt_home"),
            optEnd = s("quick_edit_opt_end")
        )
    }

    override val clipboardPull: ClipboardPullStrings by lazy {
        ClipboardPullStrings(
            pullBtn = s("clip_pull_btn"),
            dialogTitle = s("clip_dialog_title"),
            refreshDesc = s("clip_refresh_desc"),
            closeDesc = s("clip_close_desc"),
            loading = s("clip_loading"),
            statusComplete = { chars, lines -> s("clip_status_complete", chars, lines) },
            statusTruncated = { chars -> s("clip_status_truncated", chars) },
            previewFoldHint = { totalChars -> s("clip_preview_fold_hint", totalChars) },
            expandPreviewBtn = s("clip_expand_preview_btn"),
            insertBtn = s("clip_insert_btn"),
            copyBtn = s("clip_copy_btn"),
            copyTruncatedBtn = s("clip_copy_truncated_btn"),
            copiedToast = { chars -> s("clip_copied_toast", chars) },
            copyFailedToast = s("clip_copy_failed_toast"),
            insertedToast = s("clip_inserted_toast"),
            emptyToast = s("clip_empty_toast"),
            disabledToast = s("clip_disabled_toast"),
            unavailableToast = s("clip_unavailable_toast"),
            timeoutToast = s("clip_timeout_toast"),
            notConnectedToast = s("clip_not_connected_toast")
        )
    }
}
