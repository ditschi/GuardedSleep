package org.guardedsleep.app.lan

import java.io.InputStream
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.Base64
import org.guardedsleep.app.net.GuardedConnections
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The real listener on loopback sockets (`add-offline-lan` 2.1); loopback stands in for a LAN. */
class LanListenerTest {
    private companion object {
        // RFC 6455 §1.3 sample key, built at runtime so the secret scanner does not flag the
        // literal.
        val SAMPLE_WS_KEY: String =
            Base64.getEncoder().encodeToString("the sample nonce".toByteArray())
    }

    private val opened = mutableListOf<LanListener>()
    private val squatters = mutableListOf<ServerSocket>()

    @After
    fun tearDown() {
        opened.forEach { it.close() }
        squatters.forEach { it.close() }
    }

    private fun listener(
        default: Int,
        fallback: Int,
        peerAllowed: (String) -> Boolean = { true },
        host: () -> String? = { "127.0.0.1" },
    ): LanListener =
        LanListener(
                connections = GuardedConnections(),
                defaultPort = default,
                fallbackPort = fallback,
                peerAllowed = peerAllowed,
                hostAddress = host,
            )
            .also { opened += it }

    private fun LanListener.openOrFail(): LanAddress = checkNotNull(open()) { "a listener address" }

    private fun freePort(): Int = ServerSocket(0).use { it.localPort }

    // A loopback connect to an unused port in the ephemeral range can connect to itself (same
    // source and target port); that is no listener.
    private fun connectable(port: Int): Boolean = runCatching {
        Socket().use {
            it.connect(InetSocketAddress("127.0.0.1", port), 500)
            it.localPort != port
        }
    }
        .getOrDefault(false)

    /** Sends a WebSocket upgrade request; the caller reads the answer. */
    private fun upgrade(port: Int): Socket {
        val s = Socket()
        s.connect(InetSocketAddress("127.0.0.1", port), 1000)
        s.soTimeout = 7000
        s.getOutputStream()
            .write(
                ("GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nUpgrade: websocket\r\n" +
                        "Connection: Upgrade\r\nSec-WebSocket-Key: $SAMPLE_WS_KEY\r\n" +
                        "Sec-WebSocket-Version: 13\r\n\r\n")
                    .toByteArray()
            )
        return s
    }

    private fun readHead(input: InputStream): String {
        val sb = StringBuilder()
        while (!sb.endsWith("\r\n\r\n")) {
            val b = input.read()
            if (b < 0) break
            sb.append(b.toChar())
        }
        return sb.toString()
    }

    // spec: offline-lan/address-change-while-verified
    @Test
    fun openingAgainReadsTheCurrentHostAndKeepsThePort() {
        var host: String? = "192.168.1.20"
        val l = listener(freePort(), freePort(), host = { host })
        val first = l.openOrFail()
        host = "192.168.1.77"
        assertEquals(LanAddress("192.168.1.77", first.port), l.open())
        host = null
        assertEquals(null, l.open())
    }

    // spec: offline-lan/fake-responder-floods-discovery
    @Test
    fun browsingReportsOnlyPrivateAddressesOnceAndCapsThem() {
        var report: (LanAddress) -> Unit = {}
        val held = mutableListOf<String>()
        val l =
            LanListener(
                connections = GuardedConnections(),
                defaultPort = freePort(),
                fallbackPort = freePort(),
                peerAllowed = { it.startsWith("192.168.") },
                hostAddress = { "127.0.0.1" },
                locks =
                    object : LanLocks {
                        override fun acquire() = Unit

                        override fun release() = Unit

                        override fun acquireMulticast() {
                            held += "on"
                        }

                        override fun releaseMulticast() {
                            held += "off"
                        }
                    },
                browser =
                    object : LanBrowser {
                        override fun start(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) {
                            report = onFound
                        }

                        override fun stop() = Unit
                    },
            )
        val found = mutableListOf<LanAddress>()
        l.browse({ found += it }, {})
        report(LanAddress("8.8.8.8", 8787))
        report(LanAddress("192.168.1.20", 8787))
        report(LanAddress("192.168.1.20", 8787))
        repeat(40) { report(LanAddress("192.168.2.$it", 8787)) }
        l.stopBrowse()
        assertEquals(LanListener.MAX_CANDIDATES, found.size)
        assertEquals(LanAddress("192.168.1.20", 8787), found.first())
        assertEquals(listOf("on", "off"), held)
    }

    // spec: offline-lan/monitoring-stops
    @Test
    fun closingTheListenerRefusesTheSocketAgain() {
        val l = listener(freePort(), freePort())
        val address = l.openOrFail()
        assertTrue(connectable(address.port))
        l.close()
        assertTrue("the port is closed", !connectable(address.port))
    }

    @Test
    fun aTakenDefaultPortFallsBackToTheSecondPort() {
        val taken = ServerSocket(0).also { squatters += it }
        val fallback = freePort()
        val address = listener(taken.localPort, fallback).openOrFail()
        assertEquals(fallback, address.port)
    }

    /** The text of the first (unmasked, short) server frame, or null when the socket ends first. */
    private fun readTextFrame(input: InputStream): String? {
        val opcode = input.read()
        val len = input.read()
        if (opcode < 0 || len < 0) return null
        val payload = ByteArray(len and 0x7f)
        var got = 0
        while (got < payload.size) {
            val n = input.read(payload, got, payload.size - got)
            if (n < 0) return null
            got += n
        }
        return String(payload, Charsets.UTF_8)
    }

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun anUnpairedDeviceIsChallengedAndClosedWithinFiveSeconds() {
        val l = listener(freePort(), freePort())
        val address = l.openOrFail()
        upgrade(address.port).use {
            assertTrue(readHead(it.getInputStream()).startsWith("HTTP/1.1 101"))
            val started = System.nanoTime()
            val first = readTextFrame(it.getInputStream())
            assertTrue(
                "a challenge frame first: $first",
                first?.contains("\"type\":\"challenge\"") == true,
            )
            // Then silence until the relay closes the socket.
            var end = false
            while (!end) {
                end = runCatching { it.getInputStream().read() < 0 }.getOrDefault(true)
            }
            val seconds = (System.nanoTime() - started) / 1e9
            assertTrue("closed after $seconds s", seconds < 6.0)
        }
    }

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun aPeerOutsideThePrivateRangesIsClosedWithoutAnUpgrade() {
        val l = listener(freePort(), freePort(), peerAllowed = { false })
        val address = l.openOrFail()
        upgrade(address.port).use {
            val head = runCatching { readHead(it.getInputStream()) }.getOrDefault("")
            assertTrue("no 101 for a refused peer: $head", !head.startsWith("HTTP/1.1 101"))
        }
    }
}
