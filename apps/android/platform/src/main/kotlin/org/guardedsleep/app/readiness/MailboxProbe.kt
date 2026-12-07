package org.guardedsleep.app.readiness

import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import kotlin.time.Duration
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.guardedsleep.app.net.GuardedConnections

/** Opens a WebSocket to a relay mailbox and closes it again: reachable or not. */
internal class MailboxProbe(
    private val connections: GuardedConnections,
    private val connectTimeout: Duration,
) {
    fun reachable(url: String, timeout: Duration): Boolean {
        val opened = CountDownLatch(1)
        val ok = AtomicBoolean(false)
        val socket =
            connections.openWebSocket(
                url,
                object : WebSocketListener() {
                    override fun onOpen(webSocket: WebSocket, response: Response) {
                        ok.set(true)
                        opened.countDown()
                        webSocket.close(1000, null)
                    }

                    override fun onFailure(
                        webSocket: WebSocket,
                        t: Throwable,
                        response: Response?,
                    ) = opened.countDown()
                },
                connectTimeout,
            ) ?: return false
        val done = opened.await(timeout.inWholeMilliseconds, TimeUnit.MILLISECONDS)
        if (!done) socket.cancel()
        return done && ok.get()
    }
}
