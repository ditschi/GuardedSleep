// aihealth: disable=primitive_obsession -- the WebSocketListener close and byte-count signatures
// are
// fixed by OkHttp and the JDK; the listener only forwards them.
package org.guardedsleep.app.net

import java.io.IOException
import java.util.concurrent.atomic.AtomicLong
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import okio.ByteString

/**
 * How many raw bytes one WebSocket may receive between two complete messages (C19). OkHttp buffers
 * a whole message before `onMessage`, so a rogue mailbox could send a gigabyte message and run the
 * parent app out of memory; this cuts the read before that happens.
 *
 * The limit is 1 MiB: a legitimate frame is at most 64 KiB (`signaling-mailboxes`), and between
 * messages an idle link only receives the relay's ping, 2 bytes every 10 s (`ping_interval_ms` of
 * `guardedsleep-relay`), about 17 KiB per day, so the budget lasts about two months of silence. A
 * false trip would only cost a reconnect.
 */
internal class ReceiveBudget(private val limit: Long = LIMIT_BYTES) {
    private val received = AtomicLong()

    /** A complete message (or the open) arrived: count from zero again. */
    fun reset() = received.set(0)

    /** Counts [n] received bytes; throws when more than the limit arrived since the last reset. */
    fun add(n: Int) {
        if (n > 0 && received.addAndGet(n.toLong()) > limit) {
            throw IOException("websocket receive budget exceeded")
        }
    }

    companion object {
        const val LIMIT_BYTES = 1L * 1024 * 1024
    }
}

/** Resets [budget] whenever the open or a complete message shows the peer is behaving. */
internal class BudgetResettingListener(
    private val budget: ReceiveBudget,
    private val delegate: WebSocketListener,
) : WebSocketListener() {
    override fun onOpen(webSocket: WebSocket, response: Response) {
        budget.reset()
        delegate.onOpen(webSocket, response)
    }

    override fun onMessage(webSocket: WebSocket, text: String) {
        budget.reset()
        delegate.onMessage(webSocket, text)
    }

    override fun onMessage(webSocket: WebSocket, bytes: ByteString) {
        budget.reset()
        delegate.onMessage(webSocket, bytes)
    }

    override fun onClosing(webSocket: WebSocket, code: Int, reason: String) =
        delegate.onClosing(webSocket, code, reason)

    override fun onClosed(webSocket: WebSocket, code: Int, reason: String) =
        delegate.onClosed(webSocket, code, reason)

    override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) =
        delegate.onFailure(webSocket, t, response)
}
