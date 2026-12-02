package com.silentinput.app.model

import com.silentinput.app.network.NetworkClient

enum class StatusTone {
    NORMAL,
    PENDING,
    HIGH_LATENCY,
    ERROR
}

data class StatusDisplay(
    val text: String,
    val tone: StatusTone
)

data class CompactStatusPill(
    val text: String,
    val tone: StatusTone,
    val showTlsLock: Boolean = false
)

/**
 * Pure formatting helpers for top-bar and settings-dialog connection status indicators.
 */
object ConnectionStatusFormatter {

    private const val HIGH_LATENCY_THRESHOLD_MS = 800L

    fun shouldAutoReconnectBluetooth(
        mode: String,
        isBtConnected: Boolean,
        isBtConnecting: Boolean,
        manualDisconnected: Boolean,
        isBluetoothEnabled: Boolean,
        lastBtDeviceAddress: String?
    ): Boolean {
        return mode == "bluetooth" &&
            !isBtConnected &&
            !isBtConnecting &&
            !manualDisconnected &&
            isBluetoothEnabled &&
            !lastBtDeviceAddress.isNullOrBlank()
    }

    fun shouldAutoReconnectNetwork(
        mode: String,
        targetMode: String,
        isNetConnected: Boolean,
        isNetConnecting: Boolean,
        manualDisconnected: Boolean,
        serverIp: String,
        suppressAutoReconnect: Boolean = false
    ): Boolean {
        return mode == targetMode &&
            !isNetConnected &&
            !isNetConnecting &&
            !manualDisconnected &&
            !suppressAutoReconnect &&
            serverIp.isNotBlank()
    }

    fun formatTopBarStatus(
        mode: String,
        isBtConnected: Boolean,
        isBtConnecting: Boolean,
        btDeviceName: String?,
        btLatencyMs: Long?,
        isNetConnected: Boolean,
        isNetAuthenticated: Boolean,
        isNetReconnecting: Boolean,
        isNetEncrypted: Boolean,
        netConnectionError: String?,
        netLatencyMs: Long?,
        activeServerIp: String,
        isNetConnecting: Boolean = false,
        isUdpMouseActive: Boolean = false,
        language: ResolvedLanguage = ResolvedLanguage.ZH,
        strings: AppStrings = AppStrings.forResolved(language)
    ): StatusDisplay {
        val s = strings
        val isNetReady = isNetConnected && isNetAuthenticated
        return when (mode) {
            "bluetooth" -> {
                val devName = btDeviceName ?: s.statusFallbackPcName
                val latText = if (btLatencyMs != null) " (${btLatencyMs}ms)" else ""
                when {
                    isBtConnected -> StatusDisplay(s.statusBtConnectedTo(devName, latText), StatusTone.NORMAL)
                    isBtConnecting -> StatusDisplay(s.statusBtConnecting, StatusTone.PENDING)
                    else -> StatusDisplay(s.statusBtDisconnected, StatusTone.ERROR)
                }
            }
            "lan" -> {
                val prefix = s.statusLanPrefix
                val text = when {
                    isNetReady -> {
                        val encTag = if (isNetEncrypted) " 🔒" else s.statusPlaintextShortTag
                        val mouseTag = if (isUdpMouseActive) " · UDP" else " · TCP"
                        val latText = formatLatencySuffix(netLatencyMs, markHighLatency = true, strings = s)
                        s.statusNetConnected(prefix, latText, "$encTag$mouseTag")
                    }
                    isNetConnected && !isNetAuthenticated -> s.statusVerifyingKey(prefix)
                    isNetConnecting -> s.statusConnecting(prefix)
                    isNetReconnecting -> if (netConnectionError != null) "$prefix: $netConnectionError" else s.statusReconnecting(prefix)
                    netConnectionError != null -> "$prefix: $netConnectionError"
                    else -> s.statusDisconnected(prefix)
                }
                val tone = when {
                    isNetReady && (netLatencyMs ?: 0L) >= HIGH_LATENCY_THRESHOLD_MS -> StatusTone.HIGH_LATENCY
                    isNetReady -> StatusTone.NORMAL
                    isNetConnected || isNetConnecting -> StatusTone.PENDING
                    isNetReconnecting && netConnectionError == null -> StatusTone.PENDING
                    else -> StatusTone.ERROR
                }
                StatusDisplay(text, tone)
            }
            else -> {
                val prefix = s.statusUsbPrefix
                val isLoopback = NetworkClient.parseServerEndpoint(activeServerIp)
                    ?.let { NetworkClient.isLoopbackHost(it.host) } == true
                val text = when {
                    isNetReady && isLoopback -> {
                        val latText = formatLatencySuffix(netLatencyMs, markHighLatency = false, strings = s)
                        s.statusNetConnected(prefix, latText, "")
                    }
                    isNetConnected && !isNetAuthenticated && isLoopback -> s.statusVerifyingKey(prefix)
                    isNetConnecting && isLoopback -> s.statusConnecting(prefix)
                    isNetReconnecting -> if (netConnectionError != null) "$prefix: $netConnectionError" else s.statusReconnecting(prefix)
                    netConnectionError != null -> "$prefix: $netConnectionError"
                    else -> s.statusDisconnected(prefix)
                }
                val tone = when {
                    isNetReady && isLoopback && (netLatencyMs ?: 0L) >= HIGH_LATENCY_THRESHOLD_MS -> StatusTone.HIGH_LATENCY
                    isNetReady && isLoopback -> StatusTone.NORMAL
                    (isNetConnected && isLoopback) || (isNetConnecting && isLoopback) -> StatusTone.PENDING
                    isNetReconnecting && netConnectionError == null -> StatusTone.PENDING
                    else -> StatusTone.ERROR
                }
                StatusDisplay(text, tone)
            }
        }
    }

    fun formatCompactPillStatus(
        mode: String,
        isBtConnected: Boolean,
        isBtConnecting: Boolean,
        btLatencyMs: Long?,
        isNetConnected: Boolean,
        isNetAuthenticated: Boolean,
        isNetReconnecting: Boolean,
        isNetEncrypted: Boolean,
        netConnectionError: String?,
        netLatencyMs: Long?,
        activeServerIp: String,
        isNetConnecting: Boolean = false,
        language: ResolvedLanguage = ResolvedLanguage.ZH,
        strings: AppStrings = AppStrings.forResolved(language)
    ): CompactStatusPill {
        fun latencyLabel(latencyMs: Long?): String? = latencyMs?.let {
            if (it <= 1L) "<1ms" else "${it}ms"
        }

        if (mode == "bluetooth") {
            val prefix = strings.statusBtPrefix
            return when {
                isBtConnected -> {
                    val lat = latencyLabel(btLatencyMs)
                    val tone = if ((btLatencyMs ?: 0L) >= HIGH_LATENCY_THRESHOLD_MS) {
                        StatusTone.HIGH_LATENCY
                    } else {
                        StatusTone.NORMAL
                    }
                    CompactStatusPill(
                        text = if (lat != null) "$prefix · $lat" else prefix,
                        tone = tone
                    )
                }
                isBtConnecting -> CompactStatusPill("$prefix · ${strings.btRowConnecting}", StatusTone.PENDING)
                else -> CompactStatusPill("$prefix · ${strings.btStatusDisconnected}", StatusTone.ERROR)
            }
        }

        val isLan = mode == "lan"
        val prefix = if (isLan) strings.statusLanPrefix else strings.statusUsbPrefix
        val isNetReady = isNetConnected && isNetAuthenticated
        val endpointOk = isLan || (
            NetworkClient.parseServerEndpoint(activeServerIp)
                ?.let { NetworkClient.isLoopbackHost(it.host) } == true
            )

        return when {
            isNetReady && endpointOk -> {
                val lat = latencyLabel(netLatencyMs)
                val tone = if ((netLatencyMs ?: 0L) >= HIGH_LATENCY_THRESHOLD_MS) {
                    StatusTone.HIGH_LATENCY
                } else {
                    StatusTone.NORMAL
                }
                CompactStatusPill(
                    text = if (lat != null) "$prefix · $lat" else prefix,
                    tone = tone,
                    showTlsLock = isNetEncrypted
                )
            }
            ((isNetConnected && endpointOk) || (isNetConnecting && endpointOk)) ||
                (isNetReconnecting && netConnectionError == null) -> {
                CompactStatusPill("$prefix · ${strings.btRowConnecting}", StatusTone.PENDING)
            }
            else -> {
                CompactStatusPill("$prefix · ${strings.btStatusDisconnected}", StatusTone.ERROR)
            }
        }
    }

    fun formatUsbDialogStatus(
        isUsbConnected: Boolean,
        isUsbAuthenticated: Boolean,
        isNetEncrypted: Boolean,
        isNetReconnecting: Boolean,
        connError: String?,
        latencyMs: Long?,
        isUsbConnecting: Boolean = false,
        language: ResolvedLanguage = ResolvedLanguage.ZH,
        strings: AppStrings = AppStrings.forResolved(language)
    ): StatusDisplay {
        val s = strings
        return when {
            isUsbConnected && isUsbAuthenticated -> {
                val latStr = formatLatencySuffix(latencyMs, markHighLatency = false, strings = s)
                val encStr = if (isNetEncrypted) s.statusDialogTlsTag else s.statusDialogPlaintextTag
                StatusDisplay(s.statusDialogConnected(latStr, encStr), StatusTone.NORMAL)
            }
            isUsbConnected && !isUsbAuthenticated ->
                StatusDisplay(s.statusDialogVerifyingKey, StatusTone.PENDING)
            isUsbConnecting ->
                StatusDisplay(s.statusDialogConnecting, StatusTone.PENDING)
            connError != null ->
                StatusDisplay(s.statusDialogError(connError), StatusTone.ERROR)
            isNetReconnecting ->
                StatusDisplay(s.statusDialogReconnecting, StatusTone.PENDING)
            else ->
                StatusDisplay(s.statusDialogDisconnected, StatusTone.NORMAL)
        }
    }

    fun formatLanDialogStatus(
        isLanConnected: Boolean,
        isLanAuthenticated: Boolean,
        isNetEncrypted: Boolean,
        isNetReconnecting: Boolean,
        connError: String?,
        latencyMs: Long?,
        isLanConnecting: Boolean = false,
        isUdpMouseActive: Boolean = false,
        language: ResolvedLanguage = ResolvedLanguage.ZH,
        strings: AppStrings = AppStrings.forResolved(language)
    ): StatusDisplay {
        val s = strings
        return when {
            isLanConnected && isLanAuthenticated -> {
                val latStr = formatLatencySuffix(latencyMs, markHighLatency = true, strings = s)
                val encStr = if (isNetEncrypted) s.statusDialogTlsTag else s.statusDialogPlaintextTag
                val mouseTag = if (isUdpMouseActive) " [UDP]" else " [TCP]"
                StatusDisplay(s.statusDialogConnected(latStr, "$encStr$mouseTag"), StatusTone.NORMAL)
            }
            isLanConnected && !isLanAuthenticated ->
                StatusDisplay(s.statusDialogVerifyingPairingKey, StatusTone.PENDING)
            isLanConnecting ->
                StatusDisplay(s.statusDialogConnecting, StatusTone.PENDING)
            connError != null ->
                StatusDisplay(s.statusDialogError(connError), StatusTone.ERROR)
            isNetReconnecting ->
                StatusDisplay(s.statusDialogReconnecting, StatusTone.PENDING)
            else ->
                StatusDisplay(s.statusDialogDisconnected, StatusTone.NORMAL)
        }
    }

    private fun formatLatencySuffix(
        latencyMs: Long?,
        markHighLatency: Boolean,
        strings: AppStrings
    ): String {
        return when {
            latencyMs == null -> ""
            latencyMs <= 1L -> " (<1ms)"
            markHighLatency && latencyMs >= HIGH_LATENCY_THRESHOLD_MS -> strings.statusHighLatencyTag(latencyMs)
            else -> " (${latencyMs}ms)"
        }
    }
}
