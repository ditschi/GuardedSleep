package org.guardedsleep.app.net

import java.net.InetAddress
import java.net.Proxy
import java.net.ServerSocket
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import kotlin.concurrent.thread
import kotlin.time.Duration.Companion.seconds
import okhttp3.Request
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** No proxy (§7.8) and no permessage-deflate on the WebSocket client (C4, C19). */
class WebSocketHardeningTest {
    private val connections = GuardedConnections()

    @Test
    fun everyClientTheFactoryBuildsUsesNoProxy() {
        assertEquals(Proxy.NO_PROXY, connections.webSocketClient(1.seconds, 1.seconds).proxy)
        assertEquals(Proxy.NO_PROXY, connections.httpClient().proxy)
    }

    /** A one-shot loopback server that answers the upgrade with [answerExtension] if given. */
    private fun serve(answerExtension: String?, seen: MutableList<String>): ServerSocket {
        val server = ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))
        thread(isDaemon = true) {
            runCatching {
                server.accept().use { sock ->
                    val lines = sock.getInputStream().bufferedReader()
                    var line = lines.readLine()
                    var key = ""
                    while (!line.isNullOrEmpty()) {
                        seen += line
                        if (line.startsWith("Sec-WebSocket-Key:"))
                            key = line.substringAfter(":").trim()
                        line = lines.readLine()
                    }
                    val accept =
                        Base64.getEncoder()
                            .encodeToString(
                                MessageDigest.getInstance("SHA-1")
                                    .digest(
                                        ("$key" + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11")
                                            .toByteArray()
                                    )
                            )
                    val ext = answerExtension?.let { "Sec-WebSocket-Extensions: $it\r\n" } ?: ""
                    sock
                        .getOutputStream()
                        .write(
                            ("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\n" +
                                    "Connection: Upgrade\r\nSec-WebSocket-Accept: $accept\r\n$ext\r\n")
                                .toByteArray()
                        )
                    sock.getOutputStream().flush()
                    Thread.sleep(500)
                }
            }
        }
        return server
    }

    private fun connect(server: ServerSocket): Pair<Boolean, Boolean> {
        val opened = CountDownLatch(1)
        val failed = CountDownLatch(1)
        val client = connections.webSocketClient(2.seconds, 2.seconds)
        val ws =
            client.newWebSocket(
                Request.Builder().url("ws://127.0.0.1:${server.localPort}/").build(),
                object : WebSocketListener() {
                    override fun onOpen(webSocket: WebSocket, response: Response) =
                        opened.countDown()

                    override fun onFailure(
                        webSocket: WebSocket,
                        t: Throwable,
                        response: Response?,
                    ) = failed.countDown()
                },
            )
        val result = opened.await(2, TimeUnit.SECONDS) to failed.await(1, TimeUnit.SECONDS)
        ws.cancel()
        server.close()
        return result
    }

    @Test
    fun theDeflateOfferIsNotSent() {
        val seen = mutableListOf<String>()
        val (opened, _) = connect(serve(null, seen))
        assertTrue(opened)
        assertFalse(seen.any { it.startsWith("Sec-WebSocket-Extensions", ignoreCase = true) })
    }

    @Test
    fun aServerThatNegotiatesDeflateAnywayIsRefused() {
        val (opened, failed) = connect(serve("permessage-deflate", mutableListOf()))
        assertFalse(opened)
        assertTrue(failed)
    }
}
