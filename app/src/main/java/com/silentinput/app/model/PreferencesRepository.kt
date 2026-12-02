package com.silentinput.app.model

import android.content.SharedPreferences
import org.json.JSONArray

/**
 * Centralizes SharedPreferences keys, defaults, and serialization for user settings,
 * saved LAN hosts, snippets, and quick-edit key customizations.
 */
internal class PreferencesRepository(
    val prefs: SharedPreferences,
    private val credentialStore: SecureCredentialStore
) {
    companion object {
        const val PREFS_NAME = "silentinput_prefs"
        const val KEY_CONNECTION_MODE = "connection_mode"
        const val KEY_SERVER_IP = "server_ip"
        const val KEY_LAN_IP = "lan_ip"
        const val KEY_AUTH_TOKEN = "auth_token"
        const val KEY_SAVED_LAN_HOSTS = "saved_lan_hosts_json"
        const val KEY_TLS_ENCRYPTION = "tls_encryption"
        const val KEY_LAST_BT_ADDRESS = "last_bt_device_address"
        const val KEY_BT_MANUAL_DISCONNECTED = "bt_manual_disconnected"
        const val KEY_NET_MANUAL_DISCONNECTED = "net_manual_disconnected"
        const val KEY_FAVORITE_BT_ADDRESSES = "favorite_bt_addresses"
        const val KEY_HAPTIC_ENABLED = "haptic_enabled"
        const val KEY_DARK_MODE = "dark_mode"
        const val KEY_THEME_MODE = "theme_mode"
        const val KEY_LIGHT_THEME_PRESET = "light_theme_preset"
        const val KEY_DARK_THEME_PRESET = "dark_theme_preset"
        const val KEY_APP_LANGUAGE = "app_language"
        const val KEY_TEXT_INLINE_TRACKPAD = "text_inline_trackpad"
        const val KEY_TEXT_SHOW_SNIPPETS = "text_show_snippets"
        const val KEY_NATURAL_SCROLLING = "natural_scrolling"
        const val KEY_USE_NATIVE_TOUCHPAD = "use_native_touchpad"
        const val KEY_IME_SWITCH_SHORTCUT = "ime_switch_shortcut"
        const val KEY_TRACKPAD_SENSITIVITY = "trackpad_sensitivity"
        const val KEY_TRACKPAD_TUNING_JSON = "trackpad_tuning_json"
        const val KEY_SEND_TARGET_MODE = "send_target_mode"
        const val KEY_CLEAR_ON_SEND = "clear_on_send"
        const val KEY_ENTER_ON_SEND = "enter_on_send"
        const val KEY_CUSTOM_SNIPPETS_JSON = "custom_snippets_json"
        const val KEY_TEXT_QUICK_EDIT_KEYS_JSON = "text_quick_edit_keys_json"
        const val KEY_LONG_TEXT_DRAFT = "long_text_draft"

        val DEFAULT_SNIPPETS = listOf("ls -la", "git status", "ujust update", "clear", "python3 ")
    }

    fun getString(key: String, default: String): String = prefs.getString(key, default) ?: default

    fun getBoolean(key: String, default: Boolean): Boolean = prefs.getBoolean(key, default)

    fun getStringSet(key: String): Set<String> = prefs.getStringSet(key, emptySet())?.toSet() ?: emptySet()

    fun putString(key: String, value: String) {
        prefs.edit().putString(key, value).apply()
    }

    fun putBoolean(key: String, value: Boolean) {
        prefs.edit().putBoolean(key, value).apply()
    }

    fun putStringSet(key: String, value: Set<String>) {
        prefs.edit().putStringSet(key, value).apply()
    }

    fun readEncryptedString(key: String, default: String = ""): String =
        credentialStore.readString(prefs, key, default)

    fun saveEncryptedString(key: String, value: String) {
        prefs.edit().apply {
            credentialStore.putString(this, key, value)
        }.apply()
    }

    fun loadThemeMode(): AppThemeMode {
        val legacyDarkMode = if (prefs.contains(KEY_DARK_MODE)) {
            prefs.getBoolean(KEY_DARK_MODE, true)
        } else {
            null
        }
        return AppThemeMode.fromLegacyDarkMode(
            storedThemeMode = prefs.getString(KEY_THEME_MODE, null),
            legacyDarkMode = legacyDarkMode
        )
    }

    fun saveThemeMode(mode: AppThemeMode) {
        putString(KEY_THEME_MODE, mode.prefValue)
    }

    fun loadTrackpadTuning(): TrackpadTuningConfig =
        TrackpadTuningConfig.fromJson(
            raw = prefs.getString(KEY_TRACKPAD_TUNING_JSON, null),
            legacySensitivity = if (prefs.contains(KEY_TRACKPAD_SENSITIVITY)) {
                prefs.getFloat(KEY_TRACKPAD_SENSITIVITY, 0.6f)
            } else {
                null
            }
        )

    fun saveTrackpadTuning(config: TrackpadTuningConfig) {
        val clamped = config.clamped()
        prefs.edit()
            .putString(KEY_TRACKPAD_TUNING_JSON, clamped.toJson())
            .putFloat(KEY_TRACKPAD_SENSITIVITY, clamped.toLegacySensitivity())
            .apply()
    }

    fun loadAndMigrateSavedLanHosts(): List<SavedLanHost> {
        val storedHostsJson = credentialStore.readString(prefs, KEY_SAVED_LAN_HOSTS, "")
        val existing = SavedLanHostsStore.fromJson(storedHostsJson.ifBlank { null })
        if (existing.isNotEmpty()) {
            return existing
        }
        val legacyIp = prefs.getString(
            KEY_LAN_IP,
            prefs.getString(KEY_SERVER_IP, "")?.takeIf { it != "127.0.0.1" } ?: ""
        )
        val legacyToken = credentialStore.readString(prefs, KEY_AUTH_TOKEN, "")
        val legacyTls = prefs.getBoolean(KEY_TLS_ENCRYPTION, true)
        val migrated = SavedLanHostsStore.migrateLegacyHost(existing, legacyIp, legacyToken, legacyTls)
        if (migrated.isNotEmpty()) {
            saveSavedLanHosts(migrated)
        }
        return migrated
    }

    fun saveSavedLanHosts(hosts: List<SavedLanHost>) {
        saveEncryptedString(KEY_SAVED_LAN_HOSTS, SavedLanHostsStore.toJson(hosts))
    }

    fun clearAuthToken() {
        putString(KEY_AUTH_TOKEN, "")
    }

    fun saveNetworkConnection(
        mode: ConnectionMode,
        serverIp: String,
        authToken: String,
        tlsEnabled: Boolean
    ) {
        val editor = prefs.edit()
            .putBoolean(KEY_NET_MANUAL_DISCONNECTED, false)
            .putString(KEY_CONNECTION_MODE, mode.wireValue)
            .putString(KEY_SERVER_IP, serverIp)
        if (mode == ConnectionMode.LAN) {
            editor.putString(KEY_LAN_IP, serverIp)
                .putBoolean(KEY_TLS_ENCRYPTION, tlsEnabled)
            credentialStore.putString(editor, KEY_AUTH_TOKEN, authToken)
        }
        editor.apply()
    }

    fun saveBluetoothConnection(address: String) {
        prefs.edit()
            .putString(KEY_CONNECTION_MODE, ConnectionMode.BLUETOOTH.wireValue)
            .putString(KEY_LAST_BT_ADDRESS, address)
            .putBoolean(KEY_BT_MANUAL_DISCONNECTED, false)
            .apply()
    }

    fun loadSnippets(): List<String> {
        val jsonStr = prefs.getString(KEY_CUSTOM_SNIPPETS_JSON, null) ?: return DEFAULT_SNIPPETS
        return try {
            val arr = JSONArray(jsonStr)
            val list = mutableListOf<String>()
            for (i in 0 until arr.length()) {
                list.add(arr.getString(i))
            }
            if (list.isEmpty()) DEFAULT_SNIPPETS else list
        } catch (_: Exception) {
            DEFAULT_SNIPPETS
        }
    }

    fun saveSnippets(list: List<String>) {
        val arr = JSONArray()
        list.forEach { arr.put(it) }
        putString(KEY_CUSTOM_SNIPPETS_JSON, arr.toString())
    }

    fun loadQuickEditKeys(): List<String> {
        val jsonStr = prefs.getString(KEY_TEXT_QUICK_EDIT_KEYS_JSON, null)
            ?: return QuickEditKeys.DEFAULT_IDS
        return try {
            val arr = JSONArray(jsonStr)
            val list = mutableListOf<String>()
            for (i in 0 until arr.length()) {
                list.add(arr.getString(i))
            }
            QuickEditKeys.normalizeSelection(list)
        } catch (_: Exception) {
            QuickEditKeys.DEFAULT_IDS
        }
    }

    fun saveQuickEditKeys(list: List<String>) {
        val arr = JSONArray()
        list.forEach { arr.put(it) }
        putString(KEY_TEXT_QUICK_EDIT_KEYS_JSON, arr.toString())
    }
}
