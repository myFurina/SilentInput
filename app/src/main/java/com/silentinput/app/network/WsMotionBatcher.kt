package com.silentinput.app.network

import com.silentinput.app.model.MouseAction
import com.silentinput.app.model.ProtocolPayloads
import com.silentinput.app.model.TouchpadContact
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Job
import kotlinx.coroutines.delay
import kotlinx.coroutines.isActive
import kotlinx.coroutines.launch
import okhttp3.WebSocket

/**
 * Coalesces high-frequency LAN mouse-move deltas and raw multi-touch frames on WebSocket
 * connections to avoid frame backlog while preserving strict ordering ahead of clicks/keys.
 */
internal class WsMotionBatcher(
    private val scope: CoroutineScope,
    private val coalesceIntervalMs: Long,
    private val currentSocket: () -> WebSocket?,
    private val isLanHost: () -> Boolean,
    private val onSendFailure: (WebSocket) -> Unit
) {
    private val lock = Any()
    private var pendingMoveDx = 0f
    private var pendingMoveDy = 0f
    private var hasPendingMove = false
    private var moveFlushJob: Job? = null

    private var pendingTouchpad: List<TouchpadContact>? = null
    private var pendingTouchpadTsUs = 0L
    private var touchFlushJob: Job? = null

    fun clear() {
        synchronized(lock) {
            moveFlushJob?.cancel()
            moveFlushJob = null
            pendingMoveDx = 0f
            pendingMoveDy = 0f
            hasPendingMove = false

            touchFlushJob?.cancel()
            touchFlushJob = null
            pendingTouchpad = null
            pendingTouchpadTsUs = 0L
        }
    }

    fun sendTouchpadFrame(
        ws: WebSocket,
        contacts: List<TouchpadContact>,
        isTransition: Boolean,
        timestampUs: Long
    ): Boolean {
        val isLan = isLanHost()
        val lanTs = if (isLan) timestampUs else null
        if (isTransition || !isLan) {
            var sendFailed = false
            synchronized(lock) {
                val stale = pendingTouchpad
                val staleTs = pendingTouchpadTsUs
                pendingTouchpad = null
                if (stale != null && stale != contacts && !ws.send(
                        ProtocolPayloads.buildTouchpadJson(stale, if (isLan) staleTs else null)
                    )
                ) {
                    sendFailed = true
                }
                if (!sendFailed && !ws.send(ProtocolPayloads.buildTouchpadJson(contacts, lanTs))) {
                    sendFailed = true
                }
            }
            if (sendFailed) {
                onSendFailure(ws)
                return false
            }
            return true
        }
        var sendFailed = false
        synchronized(lock) {
            if (pendingTouchpad == null && ws.queueSize() == 0L) {
                sendFailed = !ws.send(ProtocolPayloads.buildTouchpadJson(contacts, lanTs))
            } else {
                pendingTouchpad = contacts
                pendingTouchpadTsUs = timestampUs
                if (touchFlushJob?.isActive != true) {
                    touchFlushJob = scope.launch {
                        while (isActive && currentSocket() === ws) {
                            delay(coalesceIntervalMs)
                            if (!flushPendingTouchpad(ws)) break
                            val morePending = synchronized(lock) { pendingTouchpad != null }
                            if (!morePending) break
                        }
                        synchronized(lock) {
                            if (touchFlushJob === coroutineContext[Job]) {
                                touchFlushJob = null
                            }
                        }
                    }
                }
            }
        }
        if (sendFailed) {
            onSendFailure(ws)
            return false
        }
        return true
    }

    private fun flushPendingTouchpad(expectedWs: WebSocket): Boolean {
        var sendFailed = false
        synchronized(lock) {
            val pending = pendingTouchpad ?: return true
            val ts = if (isLanHost()) pendingTouchpadTsUs else null
            pendingTouchpad = null
            sendFailed = !expectedWs.send(ProtocolPayloads.buildTouchpadJson(pending, ts))
        }
        if (sendFailed) {
            onSendFailure(expectedWs)
            return false
        }
        return true
    }

    fun enqueueOrSendMove(ws: WebSocket, dx: Float, dy: Float): Boolean {
        if (!dx.isFinite() || !dy.isFinite() || (dx == 0f && dy == 0f)) return true

        // USB loopback (<1ms) needs zero artificial 8ms coalescing lag
        if (!isLanHost()) {
            return sendJsonOrdered(ws, ProtocolPayloads.buildMouseJson(dx, dy, action = MouseAction.MOVE.wireValue))
        }

        var sendFailed = false
        synchronized(lock) {
            if (!hasPendingMove && ws.queueSize() == 0L) {
                val directPayload = ProtocolPayloads.buildMouseJson(dx, dy, action = MouseAction.MOVE.wireValue)
                sendFailed = !ws.send(directPayload)
            } else {
                pendingMoveDx += dx
                pendingMoveDy += dy
                hasPendingMove = true
                if (moveFlushJob?.isActive != true) {
                    moveFlushJob = scope.launch {
                        while (isActive && currentSocket() === ws) {
                            delay(coalesceIntervalMs)
                            if (!flushPendingMoves(ws)) break
                            val morePending = synchronized(lock) { hasPendingMove }
                            if (!morePending) break
                        }
                        synchronized(lock) {
                            if (moveFlushJob === coroutineContext[Job]) {
                                moveFlushJob = null
                            }
                        }
                    }
                }
            }
        }
        if (sendFailed) {
            onSendFailure(ws)
            return false
        }
        return true
    }

    private fun flushPendingMoves(expectedWs: WebSocket): Boolean {
        var sendFailed = false
        synchronized(lock) {
            if (!hasPendingMove) return true
            val dx = pendingMoveDx
            val dy = pendingMoveDy
            pendingMoveDx = 0f
            pendingMoveDy = 0f
            hasPendingMove = false
            if (dx == 0f && dy == 0f) return true
            val payload = ProtocolPayloads.buildMouseJson(dx, dy, action = MouseAction.MOVE.wireValue)
            sendFailed = !expectedWs.send(payload)
        }
        if (sendFailed) {
            onSendFailure(expectedWs)
            return false
        }
        return true
    }

    fun sendJsonOrdered(
        ws: WebSocket,
        payload: String,
        preMove: Pair<Float, Float>? = null
    ): Boolean {
        var sendFailed = false
        synchronized(lock) {
            var moveDx = 0f
            var moveDy = 0f
            var hasMoveToFlush = false
            if (hasPendingMove) {
                moveDx += pendingMoveDx
                moveDy += pendingMoveDy
                pendingMoveDx = 0f
                pendingMoveDy = 0f
                hasPendingMove = false
                hasMoveToFlush = true
            }
            if (preMove != null) {
                moveDx += preMove.first
                moveDy += preMove.second
                hasMoveToFlush = true
            }
            if (hasMoveToFlush && (moveDx != 0f || moveDy != 0f)) {
                val movePayload = ProtocolPayloads.buildMouseJson(
                    moveDx,
                    moveDy,
                    action = MouseAction.MOVE.wireValue
                )
                if (!ws.send(movePayload)) {
                    sendFailed = true
                }
            }
            val pendingTouch = pendingTouchpad
            val pendingTouchTs = if (isLanHost()) pendingTouchpadTsUs else null
            pendingTouchpad = null
            if (!sendFailed && pendingTouch != null && !ws.send(
                    ProtocolPayloads.buildTouchpadJson(pendingTouch, pendingTouchTs)
                )
            ) {
                sendFailed = true
            }
            if (!sendFailed && !ws.send(payload)) {
                sendFailed = true
            }
        }
        if (sendFailed) {
            onSendFailure(ws)
            return false
        }
        return true
    }
}
