package org.guardedsleep.app.readiness

import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicBoolean
import okhttp3.OkHttpClient
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener

/** Opens a WebSocket to a relay mailbox and closes it again: reachable or not. */
internal class MailboxProbe(connectTimeoutMs: Long) {
    private val client: OkHttpClient =
        OkHttpClient.Builder().connectTimeout(connectTimeoutMs, TimeUnit.MILLISECONDS).build()

    fun reachable(url: String, timeoutMs: Long): Boolean {
        val request = runCatching { Request.Builder().url(url).build() }.getOrNull() ?: return false
        val opened = CountDownLatch(1)
        val ok = AtomicBoolean(false)
        val socket =
            client.newWebSocket(
                request,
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
            )
        val done = opened.await(timeoutMs, TimeUnit.MILLISECONDS)
        if (!done) socket.cancel()
        return done && ok.get()
    }
}
