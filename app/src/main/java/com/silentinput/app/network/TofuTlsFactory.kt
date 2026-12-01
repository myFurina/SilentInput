package com.silentinput.app.network

import android.content.Context
import android.content.SharedPreferences
import android.util.Log
import okhttp3.OkHttpClient
import java.net.InetAddress
import java.net.Socket
import java.security.MessageDigest
import java.security.SecureRandom
import java.security.cert.CertificateException
import java.security.cert.X509Certificate
import javax.net.SocketFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.TrustManager
import javax.net.ssl.X509TrustManager

/** Socket factory that disables Nagle's algorithm on outbound TCP sockets for low latency. */
internal class TcpNoDelaySocketFactory : SocketFactory() {
    private val delegate = getDefault()

    private fun configure(socket: Socket): Socket {
        try {
            socket.tcpNoDelay = true
        } catch (_: Exception) {}
        return socket
    }

    override fun createSocket(): Socket = configure(delegate.createSocket())
    override fun createSocket(host: String?, port: Int): Socket = configure(delegate.createSocket(host, port))
    override fun createSocket(host: String?, port: Int, localHost: InetAddress?, localPort: Int): Socket =
        configure(delegate.createSocket(host, port, localHost, localPort))
    override fun createSocket(host: InetAddress?, port: Int): Socket = configure(delegate.createSocket(host, port))
    override fun createSocket(address: InetAddress?, port: Int, localAddress: InetAddress?, localPort: Int): Socket =
        configure(delegate.createSocket(address, port, localAddress, localPort))
}

/** Manages Trust-On-First-Use (TOFU) TLS certificate pinning and OkHttpClient construction. */
internal class TofuTlsFactory(
    context: Context?,
    prefsName: String,
    private val stateLock: Any,
    private val tag: String
) {
    private val tofuPrefs: SharedPreferences? =
        context?.applicationContext?.getSharedPreferences(prefsName, Context.MODE_PRIVATE)

    fun buildClient(
        baseClient: OkHttpClient,
        hostKey: String,
        isLocalhost: Boolean,
        onMismatch: (savedFingerprint: String, pendingFingerprint: String) -> Unit
    ): OkHttpClient {
        val trustManager = object : X509TrustManager {
            override fun checkClientTrusted(chain: Array<out X509Certificate>?, authType: String?) {}
            override fun getAcceptedIssuers(): Array<X509Certificate> = arrayOf()

            override fun checkServerTrusted(chain: Array<out X509Certificate>?, authType: String?) {
                if (isLocalhost) return
                if (chain.isNullOrEmpty()) {
                    throw CertificateException("Empty server certificate chain")
                }
                val fingerprint = sha256Hex(chain[0])
                val prefs = tofuPrefs
                    ?: throw CertificateException("TOFU certificate store unavailable")
                synchronized(stateLock) {
                    val saved = prefs.getString(hostKey, null)
                    if (saved == null) {
                        // Zero-friction TOFU: silently pin leaf cert SHA-256 on first connect
                        prefs.edit().putString(hostKey, fingerprint).apply()
                        Log.i(
                            tag,
                            "TOFU pinned new certificate for $hostKey (${NetworkClient.formatShortFingerprint(fingerprint)})"
                        )
                    } else if (!saved.equals(fingerprint, ignoreCase = true)) {
                        onMismatch(saved, fingerprint)
                        Log.w(tag, "TOFU certificate mismatch for $hostKey!")
                        throw CertificateException("TOFU_CERT_MISMATCH:$hostKey")
                    }
                    Unit
                }
            }
        }

        val sslContext = SSLContext.getInstance("TLS")
        sslContext.init(null, arrayOf<TrustManager>(trustManager), SecureRandom())

        return baseClient.newBuilder()
            .sslSocketFactory(sslContext.socketFactory, trustManager)
            .hostnameVerifier { _, _ -> true } // LAN/Tailscale connections authenticate via pinned cert fingerprint
            .build()
    }

    fun pinFingerprint(hostKey: String, fingerprintHex: String): Boolean {
        val prefs = tofuPrefs ?: return false
        val cleanFp = fingerprintHex.trim().lowercase()
        if (cleanFp.length != 64 || !cleanFp.all { it in '0'..'9' || it in 'a'..'f' }) {
            return false
        }
        synchronized(stateLock) {
            prefs.edit().putString(hostKey, cleanFp).apply()
        }
        return true
    }

    fun saveFingerprintLocked(hostKey: String, fingerprintHex: String) {
        tofuPrefs?.edit()?.putString(hostKey, fingerprintHex)?.apply()
    }

    fun getPinnedFingerprint(hostKey: String): String? {
        val prefs = tofuPrefs ?: return null
        return synchronized(stateLock) {
            prefs.getString(hostKey, null)
        }
    }

    fun clearPinnedFingerprint(hostKey: String): Boolean {
        val prefs = tofuPrefs ?: return false
        prefs.edit().remove(hostKey).apply()
        return true
    }

    companion object {
        fun sha256Hex(cert: X509Certificate): String {
            val digest = MessageDigest.getInstance("SHA-256").digest(cert.encoded)
            return digest.joinToString("") { "%02x".format(it) }
        }
    }
}
