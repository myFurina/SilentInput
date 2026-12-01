package com.silentinput.app.viewmodel

import android.app.Application
import android.bluetooth.BluetoothDevice
import android.content.Context
import androidx.lifecycle.AndroidViewModel
import androidx.lifecycle.viewModelScope
import com.silentinput.app.bluetooth.BluetoothCompanionClient
import com.silentinput.app.model.AppLanguage
import com.silentinput.app.model.AppStrings
import com.silentinput.app.model.ClipboardPullResult
import com.silentinput.app.model.ConnectionMode
import com.silentinput.app.model.ConnectionStatusFormatter
import com.silentinput.app.model.DarkThemePreset
import com.silentinput.app.model.ImeSwitchShortcut
import com.silentinput.app.model.InputTransport
import com.silentinput.app.model.LightThemePreset
import com.silentinput.app.model.MouseAction
import com.silentinput.app.model.MouseButton
import com.silentinput.app.model.NativeTouchpadMapper
import com.silentinput.app.model.PairingQrPayload
import com.silentinput.app.model.PairingQrParser
import com.silentinput.app.model.PairingTokenValidator
import com.silentinput.app.model.QuickEditKeys
import com.silentinput.app.model.SavedLanHost
import com.silentinput.app.model.SavedLanHostsStore
import com.silentinput.app.model.AndroidKeystoreCipher
import com.silentinput.app.model.PreferencesRepository
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_APP_LANGUAGE
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_AUTH_TOKEN
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_BT_MANUAL_DISCONNECTED
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_CLEAR_ON_SEND
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_CONNECTION_MODE
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_DARK_MODE
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_DARK_THEME_PRESET
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_ENTER_ON_SEND
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_FAVORITE_BT_ADDRESSES
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_HAPTIC_ENABLED
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_IME_SWITCH_SHORTCUT
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_LAN_IP
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_LAST_BT_ADDRESS
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_LIGHT_THEME_PRESET
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_LONG_TEXT_DRAFT
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_NATURAL_SCROLLING
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_NET_MANUAL_DISCONNECTED
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_SEND_TARGET_MODE
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_SERVER_IP
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_TEXT_INLINE_TRACKPAD
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_TEXT_SHOW_SNIPPETS
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_TLS_ENCRYPTION
import com.silentinput.app.model.PreferencesRepository.Companion.KEY_USE_NATIVE_TOUCHPAD
import com.silentinput.app.model.SecureCredentialStore
import com.silentinput.app.model.SendTargetMode
import com.silentinput.app.model.TextDraftCoordinator
import com.silentinput.app.model.TouchpadContact
import com.silentinput.app.model.TrackpadTuningConfig
import com.silentinput.app.network.NetworkClient
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.Job
import kotlinx.coroutines.async
import kotlinx.coroutines.awaitAll
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.coroutineScope
import kotlinx.coroutines.delay
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.SharingStarted
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow
import kotlinx.coroutines.flow.collectLatest
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.stateIn
import kotlinx.coroutines.launch
import kotlinx.coroutines.withContext
import kotlinx.coroutines.withTimeoutOrNull
import java.net.InetSocketAddress
import java.net.Socket

data class PcClipboardDialogState(
    val isLoading: Boolean = false,
    val content: String = "",
    val truncated: Boolean = false
)

class MainViewModel(application: Application) : AndroidViewModel(application) {

    companion object {
        const val MAX_SAFE_PASTE_CHARS = 300_000
        private const val BACKGROUND_DISCONNECT_DELAY_MS = 30_000L
    }

    private val repo = PreferencesRepository(
        prefs = application.getSharedPreferences(PreferencesRepository.PREFS_NAME, Context.MODE_PRIVATE),
        credentialStore = SecureCredentialStore(AndroidKeystoreCipher())
    )

    private val _appLanguage = MutableStateFlow(
        AppLanguage.fromPref(repo.getString(KEY_APP_LANGUAGE, AppLanguage.SYSTEM.prefValue))
    )
    val appLanguage: StateFlow<AppLanguage> = _appLanguage.asStateFlow()

    private val networkClient = NetworkClient(application, initialLanguage = _appLanguage.value)
    private val btClient = BluetoothCompanionClient(application, initialLanguage = _appLanguage.value)
    private var backgroundGraceJob: Job? = null

    private val _connectionMode = MutableStateFlow(repo.getString(KEY_CONNECTION_MODE, "usb"))
    val connectionMode: StateFlow<String> = _connectionMode.asStateFlow()

    private val _activeServerIp = MutableStateFlow(repo.getString(KEY_SERVER_IP, "127.0.0.1"))
    val activeServerIp: StateFlow<String> = _activeServerIp.asStateFlow()

    private val _lanIp = MutableStateFlow(
        repo.getString(KEY_LAN_IP, _activeServerIp.value.takeIf { it != "127.0.0.1" } ?: "")
    )
    val lanIp: StateFlow<String> = _lanIp.asStateFlow()

    private val initialRawAuthToken: String = repo.readEncryptedString(KEY_AUTH_TOKEN, "")
    private val _savedAuthToken = MutableStateFlow(
        PairingTokenValidator.sanitizeMigratedToken(initialRawAuthToken)
    )
    val savedAuthToken: StateFlow<String> = _savedAuthToken.asStateFlow()

    private val _isTlsEnabled = MutableStateFlow(repo.getBoolean(KEY_TLS_ENCRYPTION, true))
    val isTlsEnabled: StateFlow<Boolean> = _isTlsEnabled.asStateFlow()

    private val _savedLanHosts = MutableStateFlow(repo.loadAndMigrateSavedLanHosts())
    val savedLanHosts: StateFlow<List<SavedLanHost>> = _savedLanHosts.asStateFlow()

    private val _hasBtPermission = MutableStateFlow(false)
    val hasBtPermission: StateFlow<Boolean> = _hasBtPermission.asStateFlow()

    private val _bondedBtDevices = MutableStateFlow<List<BluetoothDevice>>(emptyList())
    val bondedBtDevices: StateFlow<List<BluetoothDevice>> = _bondedBtDevices.asStateFlow()

    private val _lastBtDeviceAddress = MutableStateFlow(repo.prefs.getString(KEY_LAST_BT_ADDRESS, null))
    val lastBtDeviceAddress: StateFlow<String?> = _lastBtDeviceAddress.asStateFlow()

    private val _isBtManualDisconnected = MutableStateFlow(repo.getBoolean(KEY_BT_MANUAL_DISCONNECTED, false))

    private val _isNetManualDisconnected = MutableStateFlow(repo.getBoolean(KEY_NET_MANUAL_DISCONNECTED, false))
    val isNetManualDisconnected: StateFlow<Boolean> = _isNetManualDisconnected.asStateFlow()

    private val _userToastEvent = MutableSharedFlow<((AppStrings) -> String)>(
        extraBufferCapacity = 1,
        onBufferOverflow = BufferOverflow.DROP_OLDEST
    )
    val userToastEvent: SharedFlow<((AppStrings) -> String)> = _userToastEvent.asSharedFlow()

    private val _favoriteBtAddresses = MutableStateFlow(repo.getStringSet(KEY_FAVORITE_BT_ADDRESSES))
    val favoriteBtAddresses: StateFlow<Set<String>> = _favoriteBtAddresses.asStateFlow()

    private val _isHapticEnabled = MutableStateFlow(repo.getBoolean(KEY_HAPTIC_ENABLED, false))
    val isHapticEnabled: StateFlow<Boolean> = _isHapticEnabled.asStateFlow()

    private val _isDarkMode = MutableStateFlow(repo.getBoolean(KEY_DARK_MODE, true))
    val isDarkMode: StateFlow<Boolean> = _isDarkMode.asStateFlow()

    private val _lightThemePreset = MutableStateFlow(
        LightThemePreset.fromPref(repo.prefs.getString(KEY_LIGHT_THEME_PRESET, null))
    )
    val lightThemePreset: StateFlow<LightThemePreset> = _lightThemePreset.asStateFlow()

    private val _darkThemePreset = MutableStateFlow(
        DarkThemePreset.fromPref(repo.prefs.getString(KEY_DARK_THEME_PRESET, null))
    )
    val darkThemePreset: StateFlow<DarkThemePreset> = _darkThemePreset.asStateFlow()

    private val _showInlineTrackpadInText = MutableStateFlow(repo.getBoolean(KEY_TEXT_INLINE_TRACKPAD, true))
    val showInlineTrackpadInText: StateFlow<Boolean> = _showInlineTrackpadInText.asStateFlow()

    private val _showSnippetsInText = MutableStateFlow(repo.getBoolean(KEY_TEXT_SHOW_SNIPPETS, true))
    val showSnippetsInText: StateFlow<Boolean> = _showSnippetsInText.asStateFlow()

    private val _isNaturalScrolling = MutableStateFlow(repo.getBoolean(KEY_NATURAL_SCROLLING, true))
    val isNaturalScrolling: StateFlow<Boolean> = _isNaturalScrolling.asStateFlow()

    private val _useNativeTouchpad = MutableStateFlow(repo.getBoolean(KEY_USE_NATIVE_TOUCHPAD, true))
    val useNativeTouchpad: StateFlow<Boolean> = _useNativeTouchpad.asStateFlow()

    private val _imeSwitchKey = MutableStateFlow(
        ImeSwitchShortcut.normalize(repo.getString(KEY_IME_SWITCH_SHORTCUT, ImeSwitchShortcut.DEFAULT))
    )
    val imeSwitchKey: StateFlow<String> = _imeSwitchKey.asStateFlow()

    private val _trackpadTuning = MutableStateFlow(repo.loadTrackpadTuning())
    val trackpadTuning: StateFlow<TrackpadTuningConfig> = _trackpadTuning.asStateFlow()

    private val _trackpadSensitivity = MutableStateFlow(
        _trackpadTuning.value.toLegacySensitivity()
    )
    val trackpadSensitivity: StateFlow<Float> = _trackpadSensitivity.asStateFlow()

    private val _sendTargetMode = MutableStateFlow(
        SendTargetMode.fromWire(repo.getString(KEY_SEND_TARGET_MODE, SendTargetMode.TERMINAL.wireValue)).wireValue
    )
    val sendTargetMode: StateFlow<String> = _sendTargetMode.asStateFlow()

    private val _clearOnSend = MutableStateFlow(repo.getBoolean(KEY_CLEAR_ON_SEND, true))
    val clearOnSend: StateFlow<Boolean> = _clearOnSend.asStateFlow()

    private val _enterOnSend = MutableStateFlow(repo.getBoolean(KEY_ENTER_ON_SEND, false))
    val enterOnSend: StateFlow<Boolean> = _enterOnSend.asStateFlow()

    private val _snippets = MutableStateFlow(repo.loadSnippets())
    val snippets: StateFlow<List<String>> = _snippets.asStateFlow()

    private val _quickEditKeys = MutableStateFlow(repo.loadQuickEditKeys())
    val quickEditKeys: StateFlow<List<String>> = _quickEditKeys.asStateFlow()

    private val textDrafts = TextDraftCoordinator(repo.prefs, KEY_LONG_TEXT_DRAFT)

    private val _longTextInput = MutableStateFlow(textDrafts.longText)
    val longTextInput: StateFlow<String> = _longTextInput.asStateFlow()

    private val _passwordInput = MutableStateFlow(textDrafts.passwordText)
    val passwordInput: StateFlow<String> = _passwordInput.asStateFlow()

    private val _isLeftMouseHeld = MutableStateFlow(false)
    val isLeftMouseHeld: StateFlow<Boolean> = _isLeftMouseHeld.asStateFlow()

    private val _pcClipboardDialog = MutableStateFlow<PcClipboardDialogState?>(null)
    val pcClipboardDialog: StateFlow<PcClipboardDialogState?> = _pcClipboardDialog.asStateFlow()
    private var clipboardPullTimeoutJob: Job? = null

    private var lanErrorFormatter: ((AppStrings) -> String)? = null
    private val _lanInputError = MutableStateFlow<String?>(null)
    val lanInputError: StateFlow<String?> = _lanInputError.asStateFlow()

    // Delegated network state
    val isNetConnected: StateFlow<Boolean> = networkClient.isConnected
    val isNetAuthenticated: StateFlow<Boolean> = networkClient.isAuthenticated
    val isNetConnecting: StateFlow<Boolean> = networkClient.isConnecting
    val isNetReconnecting: StateFlow<Boolean> = networkClient.isReconnecting
    val isNetEncrypted: StateFlow<Boolean> = networkClient.isEncrypted
    val isUdpMouseActive: StateFlow<Boolean> = networkClient.isUdpMouseActive
    val netConnectionError: StateFlow<String?> = networkClient.connectionError
    val netLatencyMs: StateFlow<Long?> = networkClient.latencyMs
    val certMismatchHost: StateFlow<String?> = networkClient.certMismatchHost
    val savedCertFingerprint: StateFlow<String?> = networkClient.savedCertFingerprint
    val pendingCertFingerprint: StateFlow<String?> = networkClient.pendingCertFingerprint

    // Delegated Bluetooth SPP companion state
    val isBtConnected: StateFlow<Boolean> = btClient.isConnected
    val isBtConnecting: StateFlow<Boolean> = btClient.isConnecting
    val isBtAdapterEnabled: StateFlow<Boolean> = btClient.isBluetoothEnabledFlow
    val btConnectedDeviceName: StateFlow<String?> = btClient.connectedDeviceName
    val btLatencyMs: StateFlow<Long?> = btClient.latencyMs
    val btStatusMessage: StateFlow<String?> = btClient.statusMessage

    val isNetReady: StateFlow<Boolean> = combine(isNetConnected, isNetAuthenticated) { conn, auth ->
        conn && auth
    }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    val isAnyConnected: StateFlow<Boolean> = combine(isNetReady, isBtConnected) { netReady, btConn ->
        netReady || btConn
    }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    val isCurrentModeConnected: StateFlow<Boolean> = combine(
        connectionMode,
        isBtConnected,
        isNetReady
    ) { mode, btConn, netReady ->
        if (mode == "bluetooth") btConn else netReady
    }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    val supportsUnicodeDirectTyping: StateFlow<Boolean> = combine(
        connectionMode,
        isBtConnected,
        btClient.supportsUnicodeDirectTyping,
        isNetReady,
        networkClient.supportsUnicodeDirectTyping
    ) { mode, btConn, btSupports, netReady, netSupports ->
        when {
            mode == "bluetooth" && btConn -> btSupports
            mode != "bluetooth" && netReady -> netSupports
            else -> true
        }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, true)

    val supportsHiResWheel: StateFlow<Boolean> = combine(
        connectionMode,
        isBtConnected,
        btClient.supportsHiResWheel,
        isNetReady,
        networkClient.supportsHiResWheel
    ) { mode, btConn, btSupports, netReady, netSupports ->
        when {
            mode == "bluetooth" && btConn -> btSupports
            mode != "bluetooth" && netReady -> netSupports
            else -> false
        }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    val supportsNativeTouchpad: StateFlow<Boolean> = combine(
        connectionMode,
        isBtConnected,
        btClient.supportsNativeTouchpad,
        isNetReady,
        networkClient.supportsNativeTouchpad
    ) { mode, btConn, btSupports, netReady, netSupports ->
        when {
            mode == "bluetooth" && btConn -> btSupports
            mode != "bluetooth" && netReady -> netSupports
            else -> false
        }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    val isNativeTouchpadActive: StateFlow<Boolean> = combine(
        useNativeTouchpad,
        supportsNativeTouchpad
    ) { useNative, supported ->
        useNative && supported
    }.stateIn(viewModelScope, SharingStarted.Eagerly, false)

    val nativeTouchpadMaxCoord: StateFlow<Int> = combine(
        connectionMode,
        isBtConnected,
        btClient.nativeTouchpadMaxCoord,
        isNetReady,
        networkClient.nativeTouchpadMaxCoord
    ) { mode, btConn, btMax, netReady, netMax ->
        when {
            mode == "bluetooth" && btConn -> btMax
            mode != "bluetooth" && netReady -> netMax
            else -> NativeTouchpadMapper.LEGACY_MAX_COORD
        }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, NativeTouchpadMapper.LEGACY_MAX_COORD)

    val daemonVersion: StateFlow<String?> = combine(
        connectionMode,
        isBtConnected,
        btClient.daemonVersion,
        isNetReady,
        networkClient.daemonVersion
    ) { mode, btConn, btVer, netReady, netVer ->
        when {
            mode == ConnectionMode.BLUETOOTH.wireValue && btConn -> btVer
            mode != ConnectionMode.BLUETOOTH.wireValue && netReady -> netVer
            else -> null
        }
    }.stateIn(viewModelScope, SharingStarted.Eagerly, null)

    init {
        if (initialRawAuthToken.isNotBlank() && _savedAuthToken.value.isEmpty()) {
            repo.clearAuthToken()
        }
        networkClient.serverIp = _activeServerIp.value
        networkClient.serverPort = NetworkClient.DEFAULT_PORT
        networkClient.authToken = if (_connectionMode.value == ConnectionMode.USB.wireValue) "" else _savedAuthToken.value
        networkClient.isTlsEnabled = _isTlsEnabled.value
        btClient.onAdapterStateChanged = {
            refreshBondedDevices()
        }
        viewModelScope.launch {
            networkClient.pasteQueueBusyEvent.collect {
                _userToastEvent.tryEmit { strings -> strings.txtQueueBusyToast }
            }
        }
        viewModelScope.launch {
            btClient.pasteQueueBusyEvent.collect {
                _userToastEvent.tryEmit { strings -> strings.txtQueueBusyToast }
            }
        }
        viewModelScope.launch {
            networkClient.clipboardPullEvent.collect { result ->
                handleClipboardPullResult(result)
            }
        }
        viewModelScope.launch {
            btClient.clipboardPullEvent.collect { result ->
                handleClipboardPullResult(result)
            }
        }
        viewModelScope.launch {
            isNetReady.collectLatest { ready ->
                if (ready && _connectionMode.value == ConnectionMode.LAN.wireValue) {
                    val endpoint = _activeServerIp.value.trim()
                    if (endpoint.isNotEmpty() && !NetworkClient.isLoopbackHost(endpoint)) {
                        updateSavedLanHosts(
                            SavedLanHostsStore.upsert(
                                hosts = _savedLanHosts.value,
                                name = null,
                                endpoint = endpoint,
                                token = _savedAuthToken.value,
                                tlsEnabled = _isTlsEnabled.value,
                                nowMs = System.currentTimeMillis(),
                                markConnected = true
                            )
                        )
                    }
                }
            }
        }
        viewModelScope.launch {
            isAnyConnected.collectLatest { connected ->
                if (!connected && _isLeftMouseHeld.value) {
                    _isLeftMouseHeld.value = false
                }
                if (!connected && _pcClipboardDialog.value?.isLoading == true) {
                    clipboardPullTimeoutJob?.cancel()
                    clipboardPullTimeoutJob = null
                    _pcClipboardDialog.value = null
                }
            }
        }
    }

    fun updateBluetoothPermission(granted: Boolean) {
        refreshBluetoothState(granted)
    }

    fun refreshBluetoothState(btPermissionGranted: Boolean? = null) {
        if (btPermissionGranted != null) {
            _hasBtPermission.value = btPermissionGranted
        }
        btClient.refreshBluetoothEnabled()
        refreshBondedDevices()
    }

    fun refreshBondedDevices() {
        _bondedBtDevices.value = if (_hasBtPermission.value && btClient.refreshBluetoothEnabled()) {
            btClient.getBondedDevices()
        } else {
            emptyList()
        }
    }

    fun tryLegacySetBluetoothEnabled(enable: Boolean): Boolean {
        val handled = btClient.setBluetoothEnabled(enable)
        if (handled) {
            _bondedBtDevices.value = if (enable && _hasBtPermission.value) {
                btClient.getBondedDevices()
            } else {
                emptyList()
            }
        }
        return handled
    }

    fun toggleFavoriteBtDevice(address: String) {
        val updated = _favoriteBtAddresses.value.toMutableSet().apply {
            if (contains(address)) remove(address) else add(address)
        }.toSet()
        _favoriteBtAddresses.value = updated
        repo.putStringSet(KEY_FAVORITE_BT_ADDRESSES, updated)
    }

    fun isBluetoothEnabled(): Boolean = btClient.refreshBluetoothEnabled()

    fun onResume(btPermissionGranted: Boolean) {
        backgroundGraceJob?.cancel()
        backgroundGraceJob = null
        networkClient.refreshLanguageIfSystem()
        btClient.refreshLanguageIfSystem()
        refreshBluetoothState(btPermissionGranted)
        networkClient.exitBackground()
        btClient.exitBackground()
        when (_connectionMode.value) {
            ConnectionMode.BLUETOOTH.wireValue -> {
                val lastAddress = _lastBtDeviceAddress.value
                if (ConnectionStatusFormatter.shouldAutoReconnectBluetooth(
                        mode = _connectionMode.value,
                        isBtConnected = btClient.isConnected.value,
                        isBtConnecting = btClient.isConnecting.value,
                        manualDisconnected = _isBtManualDisconnected.value,
                        isBluetoothEnabled = btClient.refreshBluetoothEnabled(),
                        lastBtDeviceAddress = lastAddress
                    )
                ) {
                    val dev = _bondedBtDevices.value.firstOrNull { it.address == lastAddress }
                    if (dev != null) {
                        btClient.connect(dev)
                    }
                }
            }
            ConnectionMode.LAN.wireValue -> {
                if (ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                        mode = _connectionMode.value,
                        targetMode = ConnectionMode.LAN.wireValue,
                        isNetConnected = networkClient.isConnected.value,
                        isNetConnecting = networkClient.isConnecting.value,
                        manualDisconnected = _isNetManualDisconnected.value,
                        serverIp = _lanIp.value,
                        suppressAutoReconnect = networkClient.shouldSuppressAutoReconnectOnResume() ||
                            networkClient.isReconnecting.value
                    )
                ) {
                    applyNetworkConnection(
                        mode = ConnectionMode.LAN,
                        serverIp = _lanIp.value,
                        authToken = _savedAuthToken.value,
                        tlsEnabled = _isTlsEnabled.value
                    )
                }
            }
            ConnectionMode.USB.wireValue -> {
                if (ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                        mode = _connectionMode.value,
                        targetMode = ConnectionMode.USB.wireValue,
                        isNetConnected = networkClient.isConnected.value,
                        isNetConnecting = networkClient.isConnecting.value,
                        manualDisconnected = _isNetManualDisconnected.value,
                        serverIp = "127.0.0.1",
                        suppressAutoReconnect = networkClient.shouldSuppressAutoReconnectOnResume() ||
                            networkClient.isReconnecting.value
                    )
                ) {
                    applyNetworkConnection(
                        mode = ConnectionMode.USB,
                        serverIp = "127.0.0.1",
                        authToken = "",
                        tlsEnabled = _isTlsEnabled.value
                    )
                }
            }
        }
    }

    fun onStop() {
        textDrafts.onBackgrounded()
        _passwordInput.value = textDrafts.passwordText
        backgroundGraceJob?.cancel()
        networkClient.enterBackground()
        btClient.enterBackground()
        backgroundGraceJob = viewModelScope.launch {
            delay(BACKGROUND_DISCONNECT_DELAY_MS)
            networkClient.suspendForBackground()
            btClient.suspendForBackground()
        }
    }

    private fun setLanInputError(formatter: ((AppStrings) -> String)?) {
        lanErrorFormatter = formatter
        _lanInputError.value = formatter?.invoke(
            AppStrings.forLanguage(_appLanguage.value, context = getApplication())
        )
    }

    fun clearLanInputError() {
        setLanInputError(null)
    }

    private fun applyNetworkConnection(
        mode: ConnectionMode,
        serverIp: String,
        authToken: String,
        tlsEnabled: Boolean
    ) {
        setLanInputError(null)
        btClient.disconnect()
        _isNetManualDisconnected.value = false
        networkClient.serverIp = serverIp
        networkClient.serverPort = NetworkClient.DEFAULT_PORT
        networkClient.authToken = authToken
        networkClient.isTlsEnabled = tlsEnabled

        repo.saveNetworkConnection(mode, serverIp, authToken, tlsEnabled)

        _connectionMode.value = mode.wireValue
        _activeServerIp.value = serverIp

        if (mode == ConnectionMode.LAN) {
            _lanIp.value = serverIp
            _savedAuthToken.value = authToken
            _isTlsEnabled.value = tlsEnabled
        }
        networkClient.connect()
    }

    fun connectUsb() {
        applyNetworkConnection(
            mode = ConnectionMode.USB,
            serverIp = "127.0.0.1",
            authToken = "",
            tlsEnabled = _isTlsEnabled.value
        )
    }

    fun connectLan(ip: String, token: String, tlsEnabled: Boolean, hostName: String? = null) {
        val cleanIp = ip.trim()
        val cleanToken = token.trim()
        if (cleanIp.isEmpty()) {
            setLanInputError { it.netErrEmptyIp }
            return
        }
        val endpoint = NetworkClient.parseServerEndpoint(cleanIp, NetworkClient.DEFAULT_PORT)
        if (endpoint == null) {
            setLanInputError { it.netErrInvalidIp }
            return
        }
        if (NetworkClient.isLoopbackHost(endpoint.host)) {
            setLanInputError { it.lanErrLoopbackNotAllowed }
            return
        }
        if (cleanToken.isBlank()) {
            setLanInputError { it.netErrEmptyToken }
            return
        }
        if (!PairingTokenValidator.isStrongToken(cleanToken)) {
            setLanInputError { it.netErrInvalidTokenFormat }
            return
        }

        updateSavedLanHosts(
            SavedLanHostsStore.upsert(
                hosts = _savedLanHosts.value,
                name = hostName,
                endpoint = cleanIp,
                token = cleanToken,
                tlsEnabled = tlsEnabled,
                nowMs = System.currentTimeMillis(),
                markConnected = true
            )
        )
        applyNetworkConnection(
            mode = ConnectionMode.LAN,
            serverIp = cleanIp,
            authToken = cleanToken,
            tlsEnabled = tlsEnabled
        )
    }

    fun toggleSavedHostFavorite(id: String) {
        updateSavedLanHosts(SavedLanHostsStore.toggleFavorite(_savedLanHosts.value, id))
    }

    fun renameSavedHost(id: String, newName: String) {
        updateSavedLanHosts(SavedLanHostsStore.rename(_savedLanHosts.value, id, newName))
    }

    fun deleteSavedHost(id: String) {
        updateSavedLanHosts(SavedLanHostsStore.remove(_savedLanHosts.value, id))
    }

    fun notifyUserToast(formatter: (AppStrings) -> String) {
        _userToastEvent.tryEmit(formatter)
    }

    fun probeReachableHostIps(
        ips: List<String>,
        port: Int,
        onResult: (List<String>) -> Unit
    ) {
        viewModelScope.launch {
            val reachable = withContext(Dispatchers.IO) {
                coroutineScope {
                    ips.map { ip ->
                        async {
                            val ok = withTimeoutOrNull(700L) {
                                runCatching {
                                    Socket().use { socket ->
                                        socket.connect(InetSocketAddress(ip, port), 500)
                                        true
                                    }
                                }.getOrDefault(false)
                            } ?: false
                            if (ok) ip else null
                        }
                    }.awaitAll().filterNotNull()
                }
            }
            onResult(reachable)
        }
    }

    fun applyScannedPairing(payload: PairingQrPayload, chosenIp: String): String {
        val endpoint = PairingQrParser.formatEndpoint(chosenIp, payload.port, NetworkClient.DEFAULT_PORT)
        val fp = payload.fingerprint
        if (payload.tls && !fp.isNullOrBlank()) {
            for (candidateIp in (payload.ips + chosenIp).distinct()) {
                networkClient.pinCertificateFingerprint(candidateIp, payload.port, fp)
            }
        }
        updateSavedLanHosts(
            SavedLanHostsStore.upsert(
                hosts = _savedLanHosts.value,
                name = payload.name,
                endpoint = endpoint,
                token = payload.token,
                tlsEnabled = payload.tls,
                nowMs = System.currentTimeMillis(),
                markConnected = true
            )
        )
        applyNetworkConnection(
            mode = ConnectionMode.LAN,
            serverIp = endpoint,
            authToken = payload.token,
            tlsEnabled = payload.tls
        )
        notifyUserToast { strings -> strings.lanQrPairedToast(payload.name, endpoint) }
        return endpoint
    }

    private fun updateSavedLanHosts(hosts: List<SavedLanHost>) {
        val sorted = SavedLanHostsStore.sorted(hosts)
        _savedLanHosts.value = sorted
        repo.saveSavedLanHosts(sorted)
    }

    fun disconnectNetwork() {
        setLanInputError(null)
        _isNetManualDisconnected.value = true
        repo.putBoolean(KEY_NET_MANUAL_DISCONNECTED, true)
        networkClient.disconnect()
    }

    fun toggleTlsEncryption(enabled: Boolean, reconnectIfActive: Boolean = true) {
        _isTlsEnabled.value = enabled
        repo.putBoolean(KEY_TLS_ENCRYPTION, enabled)
        networkClient.isTlsEnabled = enabled
        if (reconnectIfActive &&
            _connectionMode.value == ConnectionMode.LAN.wireValue &&
            (isNetConnected.value || isNetReconnecting.value)
        ) {
            networkClient.connect()
        }
    }

    fun trustNewCertificateAndReconnect() {
        networkClient.trustNewCertificateAndReconnect()
    }

    fun getPinnedCertFingerprint(ip: String): String? {
        return networkClient.getPinnedFingerprint(ip, NetworkClient.DEFAULT_PORT)
    }

    fun clearPinnedCertificate(ip: String): Boolean {
        return networkClient.clearPinnedCertificate(ip, NetworkClient.DEFAULT_PORT)
    }

    fun connectBluetooth(device: BluetoothDevice) {
        networkClient.disconnect()
        _isBtManualDisconnected.value = false
        repo.saveBluetoothConnection(device.address)
        _connectionMode.value = ConnectionMode.BLUETOOTH.wireValue
        _lastBtDeviceAddress.value = device.address
        btClient.connect(device)
    }

    fun disconnectBluetooth() {
        _isBtManualDisconnected.value = true
        repo.putBoolean(KEY_BT_MANUAL_DISCONNECTED, true)
        btClient.disconnect()
    }

    private fun activeTransport(): InputTransport? {
        val mode = _connectionMode.value
        return when {
            mode == ConnectionMode.BLUETOOTH.wireValue && btClient.isTransportReady.value -> btClient
            mode != ConnectionMode.BLUETOOTH.wireValue && networkClient.isTransportReady.value -> networkClient
            btClient.isTransportReady.value -> btClient
            networkClient.isTransportReady.value -> networkClient
            else -> null
        }
    }

    // Unified input dispatchers
    fun sendKey(key: String, action: String = "tap") {
        activeTransport()?.sendKey(key, action)
    }

    fun sendMouseMove(dx: Float, dy: Float) {
        activeTransport()?.sendMouse(dx, dy, MouseAction.MOVE.wireValue)
    }

    fun sendMouseClick(button: String) {
        if (button == MouseButton.LEFT.wireValue) {
            _isLeftMouseHeld.value = false
        }
        sendMouseAction("click_$button")
    }

    fun setLeftMouseHold(pressed: Boolean) {
        if (pressed && !isAnyConnected.value) {
            _isLeftMouseHeld.value = false
            return
        }
        if (_isLeftMouseHeld.value == pressed) return
        _isLeftMouseHeld.value = pressed
        if (isAnyConnected.value) {
            val action = if (pressed) MouseAction.DOWN_LEFT else MouseAction.UP_LEFT
            sendMouseAction(action.wireValue)
        }
    }

    fun sendMouseAction(action: String) {
        activeTransport()?.sendMouse(0f, 0f, action)
    }

    fun sendMouseScroll(wheel: Float, hwheel: Float = 0f) {
        activeTransport()?.sendMouse(0f, 0f, MouseAction.SCROLL.wireValue, wheel = wheel, hwheel = hwheel)
    }

    fun sendTouchpadFrame(
        contacts: List<TouchpadContact>,
        isTransition: Boolean = false,
        timestampUs: Long = System.nanoTime() / 1_000L
    ) {
        activeTransport()?.sendTouchpadFrame(contacts, isTransition, timestampUs)
    }

    fun releaseTouchpad() {
        if (isNativeTouchpadActive.value) {
            sendTouchpadFrame(emptyList(), isTransition = true)
        }
    }

    fun sendTextPaste(text: String) {
        if (text.isBlank() || text.length > MAX_SAFE_PASTE_CHARS) return
        val enter = _enterOnSend.value
        val mode = _sendTargetMode.value
        val sent = activeTransport()?.sendPaste(text, enter = enter, mode = mode) == true
        if (sent) {
            textDrafts.onSendSucceeded(mode, _clearOnSend.value)
            _longTextInput.value = textDrafts.longText
            _passwordInput.value = textDrafts.passwordText
        }
    }

    fun requestPcClipboard() {
        val transport = activeTransport()
        if (transport == null) {
            _pcClipboardDialog.value = null
            _userToastEvent.tryEmit { strings -> strings.clipboardPull.notConnectedToast }
            return
        }
        _pcClipboardDialog.value = PcClipboardDialogState(isLoading = true)
        val sent = transport.requestPcClipboard()
        if (!sent) {
            _pcClipboardDialog.value = null
            _userToastEvent.tryEmit { strings -> strings.clipboardPull.notConnectedToast }
            return
        }
        clipboardPullTimeoutJob?.cancel()
        clipboardPullTimeoutJob = viewModelScope.launch {
            delay(5_000L)
            if (_pcClipboardDialog.value?.isLoading == true) {
                _pcClipboardDialog.value = null
                _userToastEvent.tryEmit { strings -> strings.clipboardPull.timeoutToast }
            }
        }
    }

    fun dismissPcClipboardDialog() {
        clipboardPullTimeoutJob?.cancel()
        clipboardPullTimeoutJob = null
        _pcClipboardDialog.value = null
    }

    fun insertPulledClipboardText(text: String) {
        if (text.isEmpty()) return
        textDrafts.insertPulledClipboard(_sendTargetMode.value, text)
        _longTextInput.value = textDrafts.longText
        _passwordInput.value = textDrafts.passwordText
    }

    private fun handleClipboardPullResult(result: ClipboardPullResult) {
        clipboardPullTimeoutJob?.cancel()
        clipboardPullTimeoutJob = null
        when (result.status) {
            "ok" -> {
                _pcClipboardDialog.value = PcClipboardDialogState(
                    isLoading = false,
                    content = result.content,
                    truncated = result.truncated
                )
            }
            "disabled" -> {
                _pcClipboardDialog.value = null
                _userToastEvent.tryEmit { strings -> strings.clipboardPull.disabledToast }
            }
            "unavailable" -> {
                _pcClipboardDialog.value = null
                _userToastEvent.tryEmit { strings -> strings.clipboardPull.unavailableToast }
            }
            else -> {
                _pcClipboardDialog.value = null
                _userToastEvent.tryEmit { strings -> strings.clipboardPull.emptyToast }
            }
        }
    }

    // UI preferences & draft state updates
    fun updateLongTextInput(text: String) {
        textDrafts.updateLongText(text)
        _longTextInput.value = textDrafts.longText
    }

    fun updatePasswordInput(text: String) {
        textDrafts.updatePasswordText(text)
        _passwordInput.value = textDrafts.passwordText
    }

    fun updateTrackpadSensitivity(value: Float, persist: Boolean = true) {
        val clamped = value.coerceIn(0.1f, 2.0f)
        val updated = TrackpadTuningConfig.fromLegacySensitivity(clamped)
            .let { migrated -> _trackpadTuning.value.copy(pointerSpeed = migrated.pointerSpeed).clamped() }
        updateTrackpadTuning(updated, persist = persist)
    }

    fun commitTrackpadSensitivity() {
        commitTrackpadTuning()
    }

    fun updateTrackpadTuning(config: TrackpadTuningConfig, persist: Boolean = true) {
        val clamped = config.clamped()
        _trackpadTuning.value = clamped
        _trackpadSensitivity.value = clamped.toLegacySensitivity()
        if (persist) {
            repo.saveTrackpadTuning(clamped)
        }
    }

    fun commitTrackpadTuning() {
        repo.saveTrackpadTuning(_trackpadTuning.value)
    }

    fun resetTrackpadTuning() {
        updateTrackpadTuning(TrackpadTuningConfig(), persist = true)
    }

    fun setSendTargetMode(mode: String) {
        val prevMode = _sendTargetMode.value
        textDrafts.onTargetModeChanged(prevMode, mode)
        _passwordInput.value = textDrafts.passwordText
        _sendTargetMode.value = mode
        repo.putString(KEY_SEND_TARGET_MODE, mode)
    }

    fun setClearOnSend(enabled: Boolean) {
        _clearOnSend.value = enabled
        repo.putBoolean(KEY_CLEAR_ON_SEND, enabled)
    }

    fun setEnterOnSend(enabled: Boolean) {
        _enterOnSend.value = enabled
        repo.putBoolean(KEY_ENTER_ON_SEND, enabled)
    }

    fun setHapticEnabled(enabled: Boolean) {
        _isHapticEnabled.value = enabled
        repo.putBoolean(KEY_HAPTIC_ENABLED, enabled)
    }

    fun toggleDarkMode() {
        val next = !_isDarkMode.value
        _isDarkMode.value = next
        repo.putBoolean(KEY_DARK_MODE, next)
    }

    fun setLightThemePreset(preset: LightThemePreset) {
        if (_lightThemePreset.value == preset) return
        _lightThemePreset.value = preset
        repo.putString(KEY_LIGHT_THEME_PRESET, preset.prefValue)
    }

    fun setDarkThemePreset(preset: DarkThemePreset) {
        if (_darkThemePreset.value == preset) return
        _darkThemePreset.value = preset
        repo.putString(KEY_DARK_THEME_PRESET, preset.prefValue)
    }

    fun setShowInlineTrackpadInText(enabled: Boolean) {
        _showInlineTrackpadInText.value = enabled
        repo.putBoolean(KEY_TEXT_INLINE_TRACKPAD, enabled)
    }

    fun setShowSnippetsInText(enabled: Boolean) {
        _showSnippetsInText.value = enabled
        repo.putBoolean(KEY_TEXT_SHOW_SNIPPETS, enabled)
    }

    fun setNaturalScrolling(enabled: Boolean) {
        _isNaturalScrolling.value = enabled
        repo.putBoolean(KEY_NATURAL_SCROLLING, enabled)
    }

    fun setUseNativeTouchpad(enabled: Boolean) {
        _useNativeTouchpad.value = enabled
        repo.putBoolean(KEY_USE_NATIVE_TOUCHPAD, enabled)
    }

    fun setImeSwitchKey(rawShortcut: String) {
        val normalized = ImeSwitchShortcut.normalize(rawShortcut)
        _imeSwitchKey.value = normalized
        repo.putString(KEY_IME_SWITCH_SHORTCUT, normalized)
    }

    fun setAppLanguage(language: AppLanguage) {
        if (_appLanguage.value == language) return
        _appLanguage.value = language
        repo.putString(KEY_APP_LANGUAGE, language.prefValue)
        lanErrorFormatter?.let { formatter ->
            _lanInputError.value = formatter(
                AppStrings.forLanguage(language, context = getApplication())
            )
        }
        networkClient.updateLanguage(language)
        btClient.updateLanguage(language)
    }

    fun addSnippet(rawSnippet: String) {
        val trimmed = rawSnippet.trim()
        if (trimmed.isEmpty()) return
        val updated = _snippets.value + trimmed
        _snippets.value = updated
        repo.saveSnippets(updated)
    }

    fun deleteSnippet(index: Int) {
        val current = _snippets.value
        if (index !in current.indices) return
        val updated = current.toMutableList().also { it.removeAt(index) }
        _snippets.value = updated
        repo.saveSnippets(updated)
    }

    fun toggleQuickEditKey(keyId: String) {
        val updated = QuickEditKeys.toggleKey(_quickEditKeys.value, keyId)
        _quickEditKeys.value = updated
        repo.saveQuickEditKeys(updated)
    }

    fun resetQuickEditKeysToDefault() {
        _quickEditKeys.value = QuickEditKeys.DEFAULT_IDS
        repo.saveQuickEditKeys(QuickEditKeys.DEFAULT_IDS)
    }

    override fun onCleared() {
        super.onCleared()
        textDrafts.clearPasswordOnly()
        _passwordInput.value = ""
        backgroundGraceJob?.cancel()
        backgroundGraceJob = null
        btClient.destroy()
        networkClient.destroy()
    }
}
