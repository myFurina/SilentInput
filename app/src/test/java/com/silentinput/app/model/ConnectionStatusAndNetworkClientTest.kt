package com.silentinput.app.model

import com.silentinput.app.network.NetworkClient
import java.util.Locale
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class ConnectionStatusAndNetworkClientTest {

    @Test
    fun `formatShortFingerprint handles null blank and full hex`() {
        assertEquals("", NetworkClient.formatShortFingerprint(null))
        assertEquals("", NetworkClient.formatShortFingerprint("   "))
        assertEquals(
            "A1B2:C3D4:E5F6:0011",
            NetworkClient.formatShortFingerprint("a1b2c3d4e5f600112233445566778899")
        )
    }

    @Test
    fun `lan status requires both connected and authenticated flags`() {
        val verifying = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = false,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = null,
            activeServerIp = "192.168.1.20"
        )
        assertEquals("局域网: 正在验证密钥...", verifying.text)
        assertEquals(StatusTone.PENDING, verifying.tone)

        val dialogVerifying = ConnectionStatusFormatter.formatLanDialogStatus(
            isLanConnected = true,
            isLanAuthenticated = false,
            isNetEncrypted = true,
            isNetReconnecting = false,
            connError = null,
            latencyMs = null
        )
        assertEquals("状态: 正在验证配对密钥...", dialogVerifying.text)
        assertEquals(StatusTone.PENDING, dialogVerifying.tone)

        val ready = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = 15L,
            activeServerIp = "192.168.1.20"
        )
        assertEquals("局域网: 已连接 (15ms) 🔒 · TCP", ready.text)
        assertEquals(StatusTone.NORMAL, ready.tone)

        val readyUdp = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = 15L,
            activeServerIp = "192.168.1.20",
            isUdpMouseActive = true
        )
        assertEquals("局域网: 已连接 (15ms) 🔒 · UDP", readyUdp.text)
        assertEquals(StatusTone.NORMAL, readyUdp.tone)

        val lanDialogUdp = ConnectionStatusFormatter.formatLanDialogStatus(
            isLanConnected = true,
            isLanAuthenticated = true,
            isNetEncrypted = true,
            isNetReconnecting = false,
            connError = null,
            latencyMs = 15L,
            isUdpMouseActive = true
        )
        assertEquals("状态: 已连接 (15ms) [TLS加密] [UDP]", lanDialogUdp.text)

        val highLatency = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = false,
            netConnectionError = null,
            netLatencyMs = 1200L,
            activeServerIp = "192.168.1.20"
        )
        assertEquals("局域网: 已连接 (1200ms 高延迟) (明文) · TCP", highLatency.text)
        assertEquals(StatusTone.HIGH_LATENCY, highLatency.tone)
    }

    @Test
    fun `usb and bluetooth topbar status reflect state accurately`() {
        val usbReady = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "usb",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = 1L,
            activeServerIp = "127.0.0.1"
        )
        assertEquals("USB: 已连接 (<1ms)", usbReady.text)
        assertEquals(StatusTone.NORMAL, usbReady.tone)

        val btConnected = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "bluetooth",
            isBtConnected = true,
            isBtConnecting = false,
            btDeviceName = "ThinkPad",
            btLatencyMs = 18L,
            isNetConnected = false,
            isNetAuthenticated = false,
            isNetReconnecting = false,
            isNetEncrypted = false,
            netConnectionError = null,
            netLatencyMs = null,
            activeServerIp = "127.0.0.1"
        )
        assertEquals("蓝牙: 已连接至 ThinkPad (18ms)", btConnected.text)
        assertEquals(StatusTone.NORMAL, btConnected.tone)
    }

    @Test
    fun `networkClient rejects blank lan token or blank ip without connecting`() {
        val client = NetworkClient(context = null)
        try {
            client.serverIp = "192.168.1.50"
            client.authToken = "   "
            client.connect()

            assertEquals("请输入配对密钥", client.connectionError.value)
            assertFalse(client.isConnected.value)
            assertFalse(client.isConnecting.value)
            assertFalse(client.isAuthenticated.value)
            assertFalse(client.isReconnecting.value)

            client.serverIp = ""
            client.authToken = "secret"
            client.connect()
            assertEquals("请输入电脑 IP 地址", client.connectionError.value)
            assertFalse(client.isConnecting.value)

            client.disconnect()
            assertNull(client.connectionError.value)
            assertFalse(client.isConnecting.value)
            assertFalse(client.isReconnecting.value)
        } finally {
            client.destroy()
        }
    }

    @Test
    fun `reconnecting tone uses PENDING when no error and ERROR when error present`() {
        val reconnectingTop = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "usb",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = false,
            isNetAuthenticated = false,
            isNetReconnecting = true,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = null,
            activeServerIp = "127.0.0.1"
        )
        assertEquals("USB: 正在重连...", reconnectingTop.text)
        assertEquals(StatusTone.PENDING, reconnectingTop.tone)

        val usbErrDialog = ConnectionStatusFormatter.formatUsbDialogStatus(
            isUsbConnected = false,
            isUsbAuthenticated = false,
            isNetEncrypted = true,
            isNetReconnecting = true,
            connError = "连接超时",
            latencyMs = null
        )
        assertEquals("状态: 连接超时", usbErrDialog.text)
        assertEquals(StatusTone.ERROR, usbErrDialog.tone)

        val lanReconnectingDialog = ConnectionStatusFormatter.formatLanDialogStatus(
            isLanConnected = false,
            isLanAuthenticated = false,
            isNetEncrypted = true,
            isNetReconnecting = true,
            connError = null,
            latencyMs = null
        )
        assertEquals("状态: 正在重连...", lanReconnectingDialog.text)
        assertEquals(StatusTone.PENDING, lanReconnectingDialog.tone)
    }

    @Test
    fun `connecting state displays 正在连接 immediately on top bar and dialogs`() {
        val lanTop = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = false,
            isNetAuthenticated = false,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = null,
            activeServerIp = "192.168.1.20",
            isNetConnecting = true
        )
        assertEquals("局域网: 正在连接...", lanTop.text)
        assertEquals(StatusTone.PENDING, lanTop.tone)

        val lanDialog = ConnectionStatusFormatter.formatLanDialogStatus(
            isLanConnected = false,
            isLanAuthenticated = false,
            isNetEncrypted = true,
            isNetReconnecting = false,
            connError = null,
            latencyMs = null,
            isLanConnecting = true
        )
        assertEquals("状态: 正在连接...", lanDialog.text)
        assertEquals(StatusTone.PENDING, lanDialog.tone)

        val usbDialog = ConnectionStatusFormatter.formatUsbDialogStatus(
            isUsbConnected = false,
            isUsbAuthenticated = false,
            isNetEncrypted = true,
            isNetReconnecting = false,
            connError = null,
            latencyMs = null,
            isUsbConnecting = true
        )
        assertEquals("状态: 正在连接...", usbDialog.text)
        assertEquals(StatusTone.PENDING, usbDialog.tone)
    }

    @Test
    fun `bluetooth auto reconnect respects manual disconnect flag`() {
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectBluetooth(
                mode = "bluetooth",
                isBtConnected = false,
                isBtConnecting = false,
                manualDisconnected = true,
                isBluetoothEnabled = true,
                lastBtDeviceAddress = "AA:BB:CC:DD:EE:FF"
            )
        )
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectBluetooth(
                mode = "lan",
                isBtConnected = false,
                isBtConnecting = false,
                manualDisconnected = false,
                isBluetoothEnabled = true,
                lastBtDeviceAddress = "AA:BB:CC:DD:EE:FF"
            )
        )
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectBluetooth(
                mode = "bluetooth",
                isBtConnected = false,
                isBtConnecting = false,
                manualDisconnected = false,
                isBluetoothEnabled = false,
                lastBtDeviceAddress = "AA:BB:CC:DD:EE:FF"
            )
        )
        assertTrue(
            ConnectionStatusFormatter.shouldAutoReconnectBluetooth(
                mode = "bluetooth",
                isBtConnected = false,
                isBtConnecting = false,
                manualDisconnected = false,
                isBluetoothEnabled = true,
                lastBtDeviceAddress = "AA:BB:CC:DD:EE:FF"
            )
        )
    }

    @Test
    fun `network client connect with malformed host sets error and clears isConnecting`() {
        val client = NetworkClient()
        try {
            client.serverIp = "192.168.1. 10"
            client.authToken = "secret-token"
            client.isTlsEnabled = true
            client.connect()

            assertFalse(client.isConnected.value)
            assertFalse(client.isConnecting.value)
            assertFalse(client.isReconnecting.value)
            assertEquals("连接地址格式无效，请检查 IP 输入", client.connectionError.value)

            client.serverIp = "http://192.168.1.10"
            client.connect()

            assertFalse(client.isConnected.value)
            assertFalse(client.isConnecting.value)
            assertEquals("连接地址格式无效，请检查 IP 输入", client.connectionError.value)
        } finally {
            client.destroy()
        }
    }

    @Test
    fun `network client disconnect clears isConnecting and connectionError`() {
        val client = NetworkClient()
        try {
            client.serverIp = ""
            client.connect()
            assertEquals("请输入电脑 IP 地址", client.connectionError.value)
            assertFalse(client.isConnecting.value)

            client.disconnect()
            assertFalse(client.isConnecting.value)
            assertFalse(client.isReconnecting.value)
            assertNull(client.connectionError.value)
        } finally {
            client.destroy()
        }
    }

    @Test
    fun `app language parser and locale resolver handle system zh zhHant en and pl`() {
        assertEquals(AppLanguage.SYSTEM, AppLanguage.fromPref(null))
        assertEquals(AppLanguage.SYSTEM, AppLanguage.fromPref("unknown"))
        assertEquals(AppLanguage.ZH, AppLanguage.fromPref("zh"))
        assertEquals(AppLanguage.ZH, AppLanguage.fromPref("zh-Hans"))
        assertEquals(AppLanguage.ZH_HANT, AppLanguage.fromPref("zh-hant"))
        assertEquals(AppLanguage.ZH_HANT, AppLanguage.fromPref("zh_TW"))
        assertEquals(AppLanguage.EN, AppLanguage.fromPref("en"))
        assertEquals(AppLanguage.PL, AppLanguage.fromPref("pl"))

        assertEquals(ResolvedLanguage.ZH, AppLocaleResolver.resolve(AppLanguage.SYSTEM, Locale.SIMPLIFIED_CHINESE))
        assertEquals(ResolvedLanguage.ZH_HANT, AppLocaleResolver.resolve(AppLanguage.SYSTEM, Locale.TRADITIONAL_CHINESE))
        assertEquals(ResolvedLanguage.ZH_HANT, AppLocaleResolver.resolve(AppLanguage.SYSTEM, Locale.forLanguageTag("zh-HK")))
        assertEquals(ResolvedLanguage.ZH_HANT, AppLocaleResolver.resolve(AppLanguage.SYSTEM, Locale.forLanguageTag("zh-Hant")))
        assertEquals(ResolvedLanguage.PL, AppLocaleResolver.resolve(AppLanguage.SYSTEM, Locale.forLanguageTag("pl-PL")))
        assertEquals(ResolvedLanguage.EN, AppLocaleResolver.resolve(AppLanguage.SYSTEM, Locale.US))
        assertEquals(ResolvedLanguage.EN, AppLocaleResolver.resolve(AppLanguage.SYSTEM, Locale.JAPAN))
        assertEquals(ResolvedLanguage.EN, AppLocaleResolver.resolve(AppLanguage.EN, Locale.SIMPLIFIED_CHINESE))
        assertEquals(ResolvedLanguage.ZH, AppLocaleResolver.resolve(AppLanguage.ZH, Locale.US))
        assertEquals(ResolvedLanguage.ZH_HANT, AppLocaleResolver.resolve(AppLanguage.ZH_HANT, Locale.US))
        assertEquals(ResolvedLanguage.PL, AppLocaleResolver.resolve(AppLanguage.PL, Locale.US))
    }

    @Test
    fun `connection status formatter supports english and chinese outputs`() {
        val btEn = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "bluetooth",
            isBtConnected = true,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = 12L,
            isNetConnected = false,
            isNetAuthenticated = false,
            isNetReconnecting = false,
            isNetEncrypted = false,
            netConnectionError = null,
            netLatencyMs = null,
            activeServerIp = "127.0.0.1",
            language = ResolvedLanguage.EN
        )
        assertEquals("Bluetooth: Connected to PC (12ms)", btEn.text)
        assertEquals(StatusTone.NORMAL, btEn.tone)

        val lanHighEn = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = false,
            netConnectionError = null,
            netLatencyMs = 1200L,
            activeServerIp = "192.168.1.20",
            language = ResolvedLanguage.EN
        )
        assertEquals("LAN: Connected (1200ms high latency) (Plaintext) · TCP", lanHighEn.text)
        assertEquals(StatusTone.HIGH_LATENCY, lanHighEn.tone)

        val usbDialogEn = ConnectionStatusFormatter.formatUsbDialogStatus(
            isUsbConnected = true,
            isUsbAuthenticated = true,
            isNetEncrypted = true,
            isNetReconnecting = false,
            connError = null,
            latencyMs = 1L,
            language = ResolvedLanguage.EN
        )
        assertEquals("Status: Connected (<1ms) [TLS]", usbDialogEn.text)

        val lanDialogEn = ConnectionStatusFormatter.formatLanDialogStatus(
            isLanConnected = true,
            isLanAuthenticated = false,
            isNetEncrypted = true,
            isNetReconnecting = false,
            connError = null,
            latencyMs = null,
            language = ResolvedLanguage.EN
        )
        assertEquals("Status: Verifying pairing key...", lanDialogEn.text)
        assertEquals(StatusTone.PENDING, lanDialogEn.tone)

        val compactLanZh = ConnectionStatusFormatter.formatCompactPillStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = 12L,
            activeServerIp = "192.168.1.20",
            language = ResolvedLanguage.ZH
        )
        assertEquals("局域网 · 12ms", compactLanZh.text)
        assertEquals(StatusTone.NORMAL, compactLanZh.tone)
        assertTrue(compactLanZh.showTlsLock)

        val compactUsbOffline = ConnectionStatusFormatter.formatCompactPillStatus(
            mode = "usb",
            isBtConnected = false,
            isBtConnecting = false,
            btLatencyMs = null,
            isNetConnected = false,
            isNetAuthenticated = false,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = "Unable to connect",
            netLatencyMs = null,
            activeServerIp = "127.0.0.1",
            language = ResolvedLanguage.PL
        )
        assertEquals("USB · Rozłączono", compactUsbOffline.text)
        assertEquals(StatusTone.ERROR, compactUsbOffline.tone)
    }

    @Test
    fun `network client produces english errors and retranslates error on language switch`() {
        val client = NetworkClient(context = null, initialLanguage = AppLanguage.EN)
        try {
            client.serverIp = ""
            client.connect()
            assertEquals(AppStrings.EN.netErrEmptyIp, client.connectionError.value)

            client.serverIp = "192.168.1. 10"
            client.authToken = "tok"
            client.connect()
            assertEquals(AppStrings.EN.netErrInvalidIp, client.connectionError.value)

            client.serverIp = "192.168.1.20"
            client.authToken = ""
            client.connect()
            assertEquals(AppStrings.EN.netErrEmptyToken, client.connectionError.value)

            // Live language switch updates the currently displayed error without recreating client
            client.updateLanguage(AppLanguage.ZH)
            assertEquals(AppStrings.ZH.netErrEmptyToken, client.connectionError.value)
        } finally {
            client.destroy()
        }
    }

    @Test
    fun `network client destroy without connect does not initialize OkHttpClient`() {
        val client = NetworkClient(context = null)
        val initializedField = NetworkClient::class.java.getDeclaredField("baseClientInitialized")
        initializedField.isAccessible = true

        assertFalse(initializedField.getBoolean(client))
        client.destroy()
        assertFalse(initializedField.getBoolean(client))
    }

    @Test
    fun `network client background grace preserves shouldBeConnected while pausing reconnect`() {
        val client = NetworkClient(context = null)
        try {
            val shouldBeConnField = NetworkClient::class.java.getDeclaredField("shouldBeConnected")
            shouldBeConnField.isAccessible = true
            val isBgField = NetworkClient::class.java.getDeclaredField("isInBackground")
            isBgField.isAccessible = true

            // Pretend user had an active/desired LAN session
            client.serverIp = "192.168.1.20"
            client.authToken = "secret"
            shouldBeConnField.setBoolean(client, true)

            client.enterBackground()
            assertTrue(isBgField.getBoolean(client))
            assertFalse(client.isReconnecting.value)
            assertTrue(shouldBeConnField.getBoolean(client))

            client.suspendForBackground()
            assertFalse(client.isConnected.value)
            // Must remain true so foreground resume auto-reconnects
            assertTrue(shouldBeConnField.getBoolean(client))

            // Explicit user disconnect clears shouldBeConnected so exitBackground stays idle
            client.disconnect()
            assertFalse(shouldBeConnField.getBoolean(client))
            client.enterBackground()
            client.suspendForBackground()
            client.exitBackground()
            assertFalse(isBgField.getBoolean(client))
            assertFalse(client.isConnecting.value)
            assertFalse(client.isReconnecting.value)
        } finally {
            client.destroy()
        }
    }

    @Test
    fun `parseServerEndpoint handles ipv4 host port ipv6 and malformed inputs`() {
        val ipv4 = NetworkClient.parseServerEndpoint("192.168.1.20")
        assertEquals(NetworkClient.ParsedEndpoint("192.168.1.20", NetworkClient.DEFAULT_PORT), ipv4)
        assertEquals("wss://192.168.1.20:53318/", ipv4?.toWebSocketUrl(true))

        val withPort = NetworkClient.parseServerEndpoint("192.168.1.20:54000")
        assertEquals(NetworkClient.ParsedEndpoint("192.168.1.20", 54000), withPort)
        assertEquals("ws://192.168.1.20:54000/", withPort?.toWebSocketUrl(false))

        val bareIpv6 = NetworkClient.parseServerEndpoint("fd7a:115c:a1e0::1")
        assertEquals(NetworkClient.ParsedEndpoint("fd7a:115c:a1e0::1", NetworkClient.DEFAULT_PORT), bareIpv6)
        assertEquals("wss://[fd7a:115c:a1e0::1]:53318/", bareIpv6?.toWebSocketUrl(true))
        assertEquals("[fd7a:115c:a1e0::1]:53318", bareIpv6?.hostKey)

        val bracketedIpv6 = NetworkClient.parseServerEndpoint("[::1]:53319")
        assertEquals(NetworkClient.ParsedEndpoint("::1", 53319), bracketedIpv6)
        assertEquals("wss://[::1]:53319/", bracketedIpv6?.toWebSocketUrl(true))
        assertTrue(NetworkClient.isLoopbackHost(bracketedIpv6!!.host))

        assertTrue(NetworkClient.isLoopbackHost("127.0.0.1"))
        assertTrue(NetworkClient.isLoopbackHost("LOCALHOST"))
        assertFalse(NetworkClient.isLoopbackHost("192.168.1.1"))

        assertNull(NetworkClient.parseServerEndpoint(""))
        assertNull(NetworkClient.parseServerEndpoint("http://192.168.1.10"))
        assertNull(NetworkClient.parseServerEndpoint("192.168.1. 10"))
        assertNull(NetworkClient.parseServerEndpoint("192.168.1.10:0"))
        assertNull(NetworkClient.parseServerEndpoint("192.168.1.10:70000"))
        assertNull(NetworkClient.parseServerEndpoint("192.168.1.10:abc"))
        assertNull(NetworkClient.parseServerEndpoint("[::1"))
    }

    @Test
    fun `high latency tone and suffix share consistent 800ms threshold`() {
        val below = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = 799L,
            activeServerIp = "192.168.1.20"
        )
        assertEquals(StatusTone.NORMAL, below.tone)
        assertEquals("局域网: 已连接 (799ms) 🔒 · TCP", below.text)

        val atThreshold = ConnectionStatusFormatter.formatTopBarStatus(
            mode = "lan",
            isBtConnected = false,
            isBtConnecting = false,
            btDeviceName = null,
            btLatencyMs = null,
            isNetConnected = true,
            isNetAuthenticated = true,
            isNetReconnecting = false,
            isNetEncrypted = true,
            netConnectionError = null,
            netLatencyMs = 800L,
            activeServerIp = "192.168.1.20"
        )
        assertEquals(StatusTone.HIGH_LATENCY, atThreshold.tone)
        assertEquals("局域网: 已连接 (800ms 高延迟) 🔒 · TCP", atThreshold.text)
    }

    @Test
    fun `shouldAutoReconnectNetwork rules and manual disconnection flag`() {
        // LAN auto reconnect when expected and configured
        assertTrue(
            ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                mode = "lan",
                targetMode = "lan",
                isNetConnected = false,
                isNetConnecting = false,
                manualDisconnected = false,
                serverIp = "192.168.1.10"
            )
        )

        // Manual disconnection stops reconnect
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                mode = "lan",
                targetMode = "lan",
                isNetConnected = false,
                isNetConnecting = false,
                manualDisconnected = true,
                serverIp = "192.168.1.10"
            )
        )

        // Already connected stops redundant connect invocation
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                mode = "lan",
                targetMode = "lan",
                isNetConnected = true,
                isNetConnecting = false,
                manualDisconnected = false,
                serverIp = "192.168.1.10"
            )
        )

        // Mode mismatch does not trigger reconnect
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                mode = "bluetooth",
                targetMode = "lan",
                isNetConnected = false,
                isNetConnecting = false,
                manualDisconnected = false,
                serverIp = "192.168.1.10"
            )
        )

        // Blank IP does not trigger reconnect
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                mode = "lan",
                targetMode = "lan",
                isNetConnected = false,
                isNetConnecting = false,
                manualDisconnected = false,
                serverIp = ""
            )
        )

        // Suppressed auto-reconnect (e.g. TOFU mismatch or auth lockout) stays idle on resume
        assertFalse(
            ConnectionStatusFormatter.shouldAutoReconnectNetwork(
                mode = "lan",
                targetMode = "lan",
                isNetConnected = false,
                isNetConnecting = false,
                manualDisconnected = false,
                serverIp = "192.168.1.10",
                suppressAutoReconnect = true
            )
        )
    }

    @Test
    fun `app strings include loopback error daemon version and queue busy strings`() {
        assertTrue(AppStrings.ZH.lanErrLoopbackNotAllowed.contains("127.0.0.1"))
        assertTrue(AppStrings.EN.lanErrLoopbackNotAllowed.contains("127.0.0.1"))

        assertEquals("电脑端版本: v1.0.20", AppStrings.ZH.helpDaemonVersion("1.0.20"))
        assertEquals("PC Daemon: v1.0.20", AppStrings.EN.helpDaemonVersion("1.0.20"))

        assertTrue(AppStrings.ZH.txtTextTooLongError(300_000).contains("300000"))
        assertTrue(AppStrings.EN.txtTextTooLongError(300_000).contains("300000"))

        assertTrue(AppStrings.ZH.txtQueueBusyToast.contains("队列已满"))
        assertTrue(AppStrings.EN.txtQueueBusyToast.contains("busy"))

        assertEquals("密码", AppStrings.ZH.txtTargetDirect)
        assertEquals("Password", AppStrings.EN.txtTargetDirect)
        assertEquals("切换输入法\nShift", AppStrings.ZH.kbImeSwitch)
        assertEquals("切换输入法\nCtrl+Space", AppStrings.ZH.kbImeSwitchCustom("Ctrl+Space"))
        assertEquals("IME\nShift", AppStrings.EN.kbImeSwitch)
        assertFalse(AppStrings.ZH.txtPasswordPlaceholder.isBlank())
        assertFalse(AppStrings.EN.txtPasswordPlaceholder.isBlank())
        assertFalse(AppStrings.ZH.txtPasswordImeBtn.isBlank())
        assertFalse(AppStrings.EN.txtPasswordImeBtn.isBlank())
        assertFalse(AppStrings.ZH.txtPasswordKeyboardAllowUnicodeDesc.isBlank())
        assertFalse(AppStrings.EN.txtPasswordKeyboardSafeDesc.isBlank())
        assertFalse(AppStrings.ZH.txtPasswordLeaveTitle.isBlank())
        assertFalse(AppStrings.EN.txtPasswordLeaveConfirm.isBlank())
    }
}
