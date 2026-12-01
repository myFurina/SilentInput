package com.silentinput.app.network

import android.content.Context
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.net.wifi.WifiManager
import android.os.Build
import android.util.Log
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch

/**
 * Acquires a low-latency Wi-Fi lock while LAN trackpad/mouse traffic is active and releases it
 * automatically after an idle timeout or disconnect/background transition.
 */
internal class WifiLowLatencyController(
    context: Context?,
    private val scope: CoroutineScope,
    private val stateLock: Any,
    private val idleTimeoutMs: Long,
    private val tag: String,
    private val canHoldLock: () -> Boolean
) {
    private val wifiManager =
        context?.applicationContext?.getSystemService(Context.WIFI_SERVICE) as? WifiManager
    private val connectivityManager =
        context?.applicationContext?.getSystemService(Context.CONNECTIVITY_SERVICE) as? ConnectivityManager
    private var wifiLock: WifiManager.WifiLock? = null
    private var wifiLockIdleJob: Job? = null
    @Volatile
    private var wifiLockHeldFast: Boolean = false
    @Volatile
    private var wifiLockRefreshInFlight: Boolean = false
    @Volatile
    private var lastMouseActivityNs: Long = 0L

    private fun isOnWifiNetwork(): Boolean {
        val cm = connectivityManager ?: return true
        return try {
            val active = cm.activeNetwork ?: return false
            val caps = cm.getNetworkCapabilities(active) ?: return false
            if (caps.hasTransport(NetworkCapabilities.TRANSPORT_WIFI)) {
                return true
            }
            if (caps.hasTransport(NetworkCapabilities.TRANSPORT_VPN)) {
                @Suppress("DEPRECATION")
                val hasUnderlyingWifi = cm.allNetworks.any { net ->
                    cm.getNetworkCapabilities(net)?.hasTransport(NetworkCapabilities.TRANSPORT_WIFI) == true
                }
                if (hasUnderlyingWifi) return true
                if (wifiManager?.isWifiEnabled == true) return true
            }
            false
        } catch (_: Exception) {
            true
        }
    }

    fun noteActivity() {
        if (!canHoldLock()) return
        lastMouseActivityNs = System.nanoTime()
        if (wifiLockHeldFast || wifiLockRefreshInFlight) return
        wifiLockRefreshInFlight = true
        scope.launch {
            try {
                ensureOnIo()
            } finally {
                wifiLockRefreshInFlight = false
            }
        }
    }

    private fun ensureOnIo() {
        if (!canHoldLock()) return
        val onWifi = isOnWifiNetwork()
        synchronized(stateLock) {
            if (!canHoldLock()) return
            if (!onWifi) {
                releaseLocked()
                return
            }
            acquireLocked()
            if (wifiLockIdleJob?.isActive != true) {
                val timeoutNs = idleTimeoutMs.coerceAtLeast(100L) * 1_000_000L
                wifiLockIdleJob = scope.launch {
                    while (isActive) {
                        val elapsedNs = System.nanoTime() - lastMouseActivityNs
                        val remainingMs = ((timeoutNs - elapsedNs) / 1_000_000L).coerceAtLeast(0L)
                        if (remainingMs == 0L) {
                            synchronized(stateLock) {
                                if ((System.nanoTime() - lastMouseActivityNs) >= timeoutNs) {
                                    releaseLocked()
                                    if (wifiLockIdleJob === coroutineContext[Job]) {
                                        wifiLockIdleJob = null
                                    }
                                }
                            }
                            break
                        }
                        delay(remainingMs.coerceAtLeast(50L))
                    }
                }
            }
        }
    }

    private fun acquireLocked() {
        val wm = wifiManager ?: return
        if (!canHoldLock()) return
        try {
            if (wifiLock == null) {
                val mode = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.Q) {
                    WifiManager.WIFI_MODE_FULL_LOW_LATENCY
                } else {
                    @Suppress("DEPRECATION")
                    WifiManager.WIFI_MODE_FULL_HIGH_PERF
                }
                wifiLock = wm.createWifiLock(mode, "SilentInput:LowLatencyLan")?.apply {
                    setReferenceCounted(false)
                }
            }
            val lock = wifiLock
            if (lock != null && !lock.isHeld) {
                lock.acquire()
                Log.d(tag, "Acquired low-latency Wi-Fi lock")
            }
            wifiLockHeldFast = lock?.isHeld == true
        } catch (e: Exception) {
            wifiLockHeldFast = false
            Log.w(tag, "Failed to acquire Wi-Fi lock: ${e.message}")
        }
    }

    fun releaseLocked() {
        wifiLockHeldFast = false
        wifiLockIdleJob?.cancel()
        wifiLockIdleJob = null
        try {
            val lock = wifiLock
            if (lock != null && lock.isHeld) {
                lock.release()
                Log.d(tag, "Released low-latency Wi-Fi lock")
            }
        } catch (_: Exception) {}
    }
}
