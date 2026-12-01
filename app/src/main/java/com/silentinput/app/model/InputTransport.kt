package com.silentinput.app.model

import android.content.Context
import kotlinx.coroutines.channels.BufferOverflow
import kotlinx.coroutines.flow.MutableSharedFlow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.SharedFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.asSharedFlow
import kotlinx.coroutines.flow.asStateFlow

data class ClipboardPullResult(
    val status: String,
    val content: String = "",
    val truncated: Boolean = false,
    val message: String = ""
)

/**
 * Common transport abstraction implemented by WebSocket ([com.silentinput.app.network.NetworkClient])
 * and Bluetooth SPP ([com.silentinput.app.bluetooth.BluetoothCompanionClient]).
 */
interface InputTransport {
    val isTransportReady: StateFlow<Boolean>
    val supportsUnicodeDirectTyping: StateFlow<Boolean>
    val supportsHiResWheel: StateFlow<Boolean>
    val supportsNativeTouchpad: StateFlow<Boolean>
    val nativeTouchpadMaxCoord: StateFlow<Int>
    val daemonVersion: StateFlow<String?>
    val pasteQueueBusyEvent: SharedFlow<String>
    val clipboardPullEvent: SharedFlow<ClipboardPullResult>

    fun sendKey(key: String, action: String = "tap"): Boolean
    fun sendMouse(
        dx: Float,
        dy: Float,
        action: String = "move",
        wheel: Float = 0f,
        hwheel: Float = 0f
    ): Boolean
    fun sendTouchpadFrame(
        contacts: List<TouchpadContact>,
        isTransition: Boolean = false,
        timestampUs: Long = System.nanoTime() / 1_000L
    ): Boolean = false
    fun sendPaste(text: String, enter: Boolean = false, mode: String = SendTargetMode.TERMINAL.wireValue): Boolean
    fun requestPcClipboard(): Boolean = false

    fun updateLanguage(language: AppLanguage)
    fun refreshLanguageIfSystem()
    fun enterBackground()
    fun suspendForBackground()
    fun exitBackground()
    fun destroy()
}

/**
 * Common base class providing shared StateFlows, event channels, and language state
 * for both WebSocket and Bluetooth SPP transports.
 */
abstract class BaseInputTransport(
    initialLanguage: AppLanguage,
    context: Context? = null
) : InputTransport {

    private val appContext: Context? = context?.applicationContext

    protected val _supportsUnicodeDirectTyping = MutableStateFlow(true)
    override val supportsUnicodeDirectTyping: StateFlow<Boolean> = _supportsUnicodeDirectTyping.asStateFlow()

    protected val _supportsHiResWheel = MutableStateFlow(false)
    override val supportsHiResWheel: StateFlow<Boolean> = _supportsHiResWheel.asStateFlow()

    protected val _supportsNativeTouchpad = MutableStateFlow(false)
    override val supportsNativeTouchpad: StateFlow<Boolean> = _supportsNativeTouchpad.asStateFlow()

    protected val _nativeTouchpadMaxCoord = MutableStateFlow(NativeTouchpadMapper.LEGACY_MAX_COORD)
    override val nativeTouchpadMaxCoord: StateFlow<Int> = _nativeTouchpadMaxCoord.asStateFlow()

    protected val _daemonVersion = MutableStateFlow<String?>(null)
    override val daemonVersion: StateFlow<String?> = _daemonVersion.asStateFlow()

    protected val _pasteQueueBusyEvent = MutableSharedFlow<String>(
        extraBufferCapacity = 1,
        onBufferOverflow = BufferOverflow.DROP_OLDEST
    )
    override val pasteQueueBusyEvent: SharedFlow<String> = _pasteQueueBusyEvent.asSharedFlow()

    protected val _clipboardPullEvent = MutableSharedFlow<ClipboardPullResult>(
        extraBufferCapacity = 1,
        onBufferOverflow = BufferOverflow.DROP_OLDEST
    )
    override val clipboardPullEvent: SharedFlow<ClipboardPullResult> = _clipboardPullEvent.asSharedFlow()

    @Volatile
    var appLanguage: AppLanguage = initialLanguage

    protected fun currentStrings(): AppStrings =
        AppStrings.forLanguage(appLanguage, context = appContext)

    protected fun applyServerCapabilities(
        unicodeDirectTyping: Boolean?,
        hiResWheel: Boolean?,
        nativeTouchpad: Boolean?,
        touchpadMax: Int?,
        daemonVersion: String? = null,
        resetMissingBooleans: Boolean = false
    ) {
        if (resetMissingBooleans) {
            unicodeDirectTyping?.let { _supportsUnicodeDirectTyping.value = it }
            _supportsHiResWheel.value = hiResWheel == true
            _supportsNativeTouchpad.value = nativeTouchpad == true
        } else {
            unicodeDirectTyping?.let { _supportsUnicodeDirectTyping.value = it }
            hiResWheel?.let { _supportsHiResWheel.value = it }
            nativeTouchpad?.let { _supportsNativeTouchpad.value = it }
        }
        touchpadMax?.takeIf { it in 4000..65535 }?.let {
            _nativeTouchpadMaxCoord.value = it
        }
        daemonVersion?.let { _daemonVersion.value = it }
    }

    protected fun emitPasteResult(status: String, message: String) {
        if (status == "busy") {
            _pasteQueueBusyEvent.tryEmit(message)
        }
    }

    protected fun emitClipboardContent(
        status: String,
        content: String,
        truncated: Boolean,
        message: String
    ) {
        _clipboardPullEvent.tryEmit(
            ClipboardPullResult(
                status = status,
                content = content,
                truncated = truncated,
                message = message
            )
        )
    }

    override fun refreshLanguageIfSystem() {
        if (appLanguage == AppLanguage.SYSTEM) {
            updateLanguage(AppLanguage.SYSTEM)
        }
    }
}
