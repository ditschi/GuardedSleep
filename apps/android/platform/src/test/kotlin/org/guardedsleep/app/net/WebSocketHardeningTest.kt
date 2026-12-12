package org.guardedsleep.app.net

import java.net.InetAddress
import java.net.Proxy
import java.net.ServerSocket
import java.security.MessageDigest
import java.util.Base64
import java.util.concurrent.CountDownLatch
import java.util.concurrent.TimeUnit
import java.util.concurrent.atomic.AtomicInteger
import java.util.concurrent.atomic.AtomicLong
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

    /** Reads the upgrade request into [seen] and answers 101, with [answerExtension] if given. */
    private fun upgrade(
        sock: java.net.Socket,
        answerExtension: String?,
        seen: MutableList<String>,
    ) {
        val lines = sock.getInputStream().bufferedReader()
        var line = lines.readLine()
        var key = ""
        while (!line.isNullOrEmpty()) {
            seen += line
            if (line.startsWith("Sec-WebSocket-Key:")) key = line.substringAfter(":").trim()
            line = lines.readLine()
        }
        val accept =
            Base64.getEncoder()
                .encodeToString(
                    MessageDigest.getInstance("SHA-1")
                        .digest((key + "258EAFA5-E914-47DA-95CA-C5AB0DC85B11").toByteArray())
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
    }

    /** A one-shot loopback server that answers the upgrade with [answerExtension] if given. */
    private fun serve(answerExtension: String?, seen: MutableList<String>): ServerSocket {
        val server = ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))
        thread(isDaemon = true) {
            runCatching {
                server.accept().use { sock ->
                    upgrade(sock, answerExtension, seen)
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

    /**
     * A loopback server that upgrades, then writes [frames] (already encoded) in 8 KiB chunks until
     * the client drops the connection. [written] ends as the bytes the client let through.
     */
    private fun flood(frames: ByteArray, written: AtomicLong): ServerSocket {
        val server = ServerSocket(0, 1, InetAddress.getByName("127.0.0.1"))
        thread(isDaemon = true) {
            runCatching {
                server.accept().use { sock ->
                    upgrade(sock, null, mutableListOf())
                    val out = sock.getOutputStream()
                    var at = 0
                    while (at < frames.size) {
                        val n = minOf(CHUNK, frames.size - at)
                        out.write(frames, at, n)
                        out.flush()
                        at += n
                        written.set(at.toLong())
                    }
                    Thread.sleep(500)
                }
            }
        }
        return server
    }

    /** One server frame header + payload; [fin] false leaves the message open for continuations. */
    private fun frame(opcode: Int, fin: Boolean, payload: ByteArray): ByteArray {
        val head = java.io.ByteArrayOutputStream()
        head.write((if (fin) 0x80 else 0) or opcode)
        // RFC 6455 minimal length encoding; OkHttp rejects the 8-byte form for a short payload.
        when {
            payload.size < 126 -> head.write(payload.size)
            payload.size < 65536 -> {
                head.write(126)
                head.write(java.nio.ByteBuffer.allocate(2).putShort(payload.size.toShort()).array())
            }
            else -> {
                head.write(127)
                head.write(java.nio.ByteBuffer.allocate(8).putLong(payload.size.toLong()).array())
            }
        }
        return head.toByteArray() + payload
    }

    /**
     * The loopback is not an allowed address, so the checked [GuardedConnections.openWebSocket]
     * refuses it.
     */
    private fun openLoopback(server: ServerSocket, listener: WebSocketListener): WebSocket =
        connections.connect(
            Request.Builder().url("ws://127.0.0.1:${server.localPort}/").build(),
            listener,
            2.seconds,
            0.seconds,
        )

    private data class Outcome(val gotMessage: Boolean, val failed: Boolean, val written: Long)

    private fun receive(frames: ByteArray): Outcome {
        val written = AtomicLong()
        val server = flood(frames, written)
        val message = CountDownLatch(1)
        val failed = CountDownLatch(1)
        val ws =
            openLoopback(
                server,
                object : WebSocketListener() {
                    override fun onMessage(webSocket: WebSocket, text: String) = message.countDown()

                    override fun onFailure(
                        webSocket: WebSocket,
                        t: Throwable,
                        response: Response?,
                    ) = failed.countDown()
                },
            )
        val sawFailure = failed.await(10, TimeUnit.SECONDS)
        val sawMessage = message.await(0, TimeUnit.SECONDS)
        ws?.cancel()
        server.close()
        return Outcome(sawMessage, sawFailure, written.get())
    }

    @Test
    fun aHugeSingleFrameIsCutOffBeforeItIsBuffered() {
        val huge = frame(OP_TEXT, true, ByteArray(HUGE) { 'a'.code.toByte() })
        val out = receive(huge)
        assertFalse("onMessage must not see the payload", out.gotMessage)
        assertTrue("socket must fail", out.failed)
        assertTrue("server wrote ${out.written} of ${huge.size}", out.written < huge.size)
    }

    @Test
    fun aHugeFragmentedMessageIsCutOffBeforeItIsBuffered() {
        val piece = ByteArray(FRAGMENT) { 'a'.code.toByte() }
        val all = java.io.ByteArrayOutputStream()
        all.write(frame(OP_TEXT, false, piece))
        repeat(HUGE / FRAGMENT) { all.write(frame(OP_CONTINUATION, false, piece)) }
        all.write(frame(OP_CONTINUATION, true, piece))
        val frames = all.toByteArray()
        val out = receive(frames)
        assertFalse(out.gotMessage)
        assertTrue(out.failed)
        assertTrue("server wrote ${out.written} of ${frames.size}", out.written < frames.size)
    }

    @Test
    fun manyLegitimateMessagesNeverTripTheBudget() {
        val msg = frame(OP_TEXT, true, ByteArray(60 * 1024) { 'a'.code.toByte() })
        val ping = byteArrayOf(0x89.toByte(), 0)
        val all = java.io.ByteArrayOutputStream()
        // 100 messages are 6 MiB, six times the budget: only a counter that never resets trips.
        repeat(100) {
            all.write(msg)
            all.write(ping)
        }
        all.write(frame(OP_TEXT, true, "done".toByteArray()))
        val written = AtomicLong()
        val server = flood(all.toByteArray(), written)
        val count = AtomicInteger()
        val done = CountDownLatch(1)
        val failed = CountDownLatch(1)
        val ws =
            openLoopback(
                server,
                object : WebSocketListener() {
                    override fun onMessage(webSocket: WebSocket, text: String) {
                        count.incrementAndGet()
                        if (text == "done") done.countDown()
                    }

                    override fun onFailure(
                        webSocket: WebSocket,
                        t: Throwable,
                        response: Response?,
                    ) = failed.countDown()
                },
            )
        assertTrue(done.await(10, TimeUnit.SECONDS))
        assertEquals(101, count.get())
        assertEquals(1, failed.count.toInt())
        ws?.cancel()
        server.close()
    }

    private companion object {
        const val CHUNK = 8 * 1024
        const val HUGE = 8 * 1024 * 1024
        const val FRAGMENT = 32 * 1024
        const val OP_TEXT = 1
        const val OP_CONTINUATION = 0
    }
}
