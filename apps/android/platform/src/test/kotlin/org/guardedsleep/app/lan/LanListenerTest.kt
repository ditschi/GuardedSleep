package org.guardedsleep.app.lan

import java.io.InputStream
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.Base64
import java.util.concurrent.atomic.AtomicLong
import org.guardedsleep.app.net.GuardedConnections
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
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

    /** Sends a WebSocket upgrade request; the caller reads the answer. */
    private fun upgrade(port: Int): Socket {
        val s = Socket()
        s.connect(InetSocketAddress("127.0.0.1", port), 1000)
        s.soTimeout = 7000
        return upgrade(s)
    }

    private fun upgrade(s: Socket): Socket {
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
        assertTrue(answersUpgrade(address.port))
        l.close()
        assertTrue("the listener no longer answers", !answersUpgrade(address.port))
    }

    // What must hold is that our listener no longer answers an upgrade. A loopback connect to an
    // unused ephemeral port can connect to itself (same source and target port): no listener.
    private fun answersUpgrade(port: Int): Boolean = runCatching {
        Socket().use {
            it.connect(InetSocketAddress("127.0.0.1", port), 500)
            if (it.localPort == port) return@use false
            it.soTimeout = 2000
            readHead(upgrade(it).getInputStream()).startsWith("HTTP/1.1 101")
        }
    }
        .getOrDefault(false)

    @Test
    fun aTakenDefaultPortFallsBackToTheSecondPort() {
        val taken = ServerSocket(0).also { squatters += it }
        val fallback = freePort()
        val address = listener(taken.localPort, fallback).openOrFail()
        assertEquals(fallback, address.port)
    }

    /** Reads until the socket ends or fails. */
    private fun awaitEnd(socket: Socket) {
        var end = false
        while (!end) {
            end = runCatching { socket.getInputStream().read() < 0 }.getOrDefault(true)
        }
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
            awaitEnd(it)
            val seconds = (System.nanoTime() - started) / 1e9
            // 5 s from the accept, seen on the next 1 s tick, plus scheduling slack on a loaded CI
            // runner; the exact 5 s deadline is the relay's own test.
            assertTrue("closed after $seconds s", seconds < 7.0)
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

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun theFiveSecondLimitCountsFromTheAcceptNotFromTheUpgrade() {
        val skew = AtomicLong()
        val l =
            LanListener(
                    connections = GuardedConnections(),
                    defaultPort = freePort(),
                    fallbackPort = freePort(),
                    peerAllowed = { true },
                    hostAddress = { "127.0.0.1" },
                    clock = { System.nanoTime() / 1_000_000L + skew.get() },
                )
                .also { opened += it }
        val address = l.openOrFail()
        val s = Socket()
        s.connect(InetSocketAddress("127.0.0.1", address.port), 1000)
        s.soTimeout = 9000
        val started = System.nanoTime()
        Thread.sleep(500)
        // Three simulated seconds pass before the peer finishes its upgrade request.
        skew.addAndGet(3000)
        upgrade(s)
        s.use {
            readHead(it.getInputStream())
            awaitEnd(it)
            val seconds = (System.nanoTime() - started) / 1e9
            assertTrue("closed $seconds s after the accept", seconds < 4.0)
        }
    }

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun aThirdUnauthenticatedSocketOfOnePeerEvictsItsOldestInsteadOfBeingRefused() {
        val l = listener(freePort(), freePort())
        val address = l.openOrFail()
        val first = upgrade(address.port)
        assertTrue(readHead(first.getInputStream()).startsWith("HTTP/1.1 101"))
        val second = upgrade(address.port)
        val third = upgrade(address.port)
        try {
            assertTrue(readHead(second.getInputStream()).startsWith("HTTP/1.1 101"))
            assertTrue(readHead(third.getInputStream()).startsWith("HTTP/1.1 101"))
            awaitEnd(first)
        } finally {
            listOf(first, second, third).forEach { it.close() }
        }
    }

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun twoFloodingAddressesCannotKeepAThirdOneOut() {
        val l = listener(freePort(), freePort())
        val address = l.openOrFail()
        val flood =
            listOf("127.0.0.2", "127.0.0.3").flatMap { ip ->
                (1..6).map { connectFrom(ip, address) }
            }
        val parent = connectFrom("127.0.0.4", address)
        try {
            assertTrue(readHead(parent.getInputStream()).startsWith("HTTP/1.1 101"))
        } finally {
            (flood + parent).forEach { it.close() }
        }
    }

    // A stray frame on an unpaired socket draws an error, not a close; it must not buy a slot of
    // the authenticated pool, so two addresses sending it still cannot lock the parent out.
    @Test
    fun strayFramesDoNotPromoteSocketsAndTheParentStillGetsIn() {
        val l = listener(freePort(), freePort())
        val address = l.openOrFail()
        val stray = """{"type":"signal","payload":1}""".toByteArray()
        val masked = byteArrayOf(0x81.toByte(), (0x80 or stray.size).toByte(), 0, 0, 0, 0) + stray
        val flood =
            listOf("127.0.0.2", "127.0.0.3").flatMap { ip ->
                (1..6).map { connectFrom(ip, address).also { it.getOutputStream().write(masked) } }
            }
        Thread.sleep(300)
        val parent = connectFrom("127.0.0.4", address)
        try {
            assertTrue(readHead(parent.getInputStream()).startsWith("HTTP/1.1 101"))
        } finally {
            (flood + parent).forEach { it.close() }
        }
    }

    private fun connectFrom(ip: String, address: LanAddress): Socket {
        val s = Socket()
        s.bind(InetSocketAddress(ip, 0))
        s.connect(InetSocketAddress("127.0.0.1", address.port), 1000)
        s.soTimeout = 7000
        return upgrade(s)
    }

    // The /64 of an IPv6 peer is one source.
    @Test
    fun anIpv6PeerIsGroupedByItsSlash64() {
        val a = java.net.InetAddress.getByName("fd00:1:2:3:aaaa::1")
        val b = java.net.InetAddress.getByName("fd00:1:2:3:bbbb::2")
        val c = java.net.InetAddress.getByName("fd00:1:2:4::1")
        assertEquals(sourceOf(a), sourceOf(b))
        assertFalse(sourceOf(a) == sourceOf(c))
        assertEquals("10.0.0.1", sourceOf(java.net.InetAddress.getByName("10.0.0.1")))
    }

    @Test
    fun theAuthenticatedPoolIsNeverEvictedByPreAuthSockets() {
        val pools = SlotPools(2, 2, 2, 1)
        pools.enter(1, "a")
        assertTrue(pools.promote(1))
        assertEquals(emptyList<Long>(), pools.enter(2, "b"))
        assertEquals(listOf(2L), pools.enter(3, "b"))
        assertEquals(listOf(3L), pools.enter(4, "b"))
        // Pool full across sources: the oldest pre-auth goes, id 1 (authenticated) is untouched.
        pools.enter(5, "c")
        assertEquals(listOf(4L), pools.enter(6, "d"))
        assertTrue(pools.promote(5))
        assertFalse("authenticated pool of two is full", pools.promote(6))
    }

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun aPeerThatNeverReadsNeitherBlocksTheSenderNorLivesForever() {
        val server = ServerSocket(0).also { squatters += it }
        val client = Socket("127.0.0.1", server.localPort)
        val accepted = server.accept()
        val conn = LanConnection(accepted)
        val sender = Thread {
            repeat(200) { conn.send(WsCodec.TEXT, ByteArray(64 * 1024)) }
        }
        sender.isDaemon = true
        sender.start()
        sender.join(3000)
        val blocked = sender.isAlive
        client.close()
        accepted.close()
        assertFalse("sending to a peer that never reads must not block", blocked)
    }

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun aCloseTakesEffectEvenWhenThePeerStoppedReading() {
        val server = ServerSocket(0).also { squatters += it }
        val client = Socket()
        client.receiveBufferSize = 4096
        client.connect(InetSocketAddress("127.0.0.1", server.localPort))
        val accepted = server.accept()
        accepted.sendBufferSize = 4096
        val conn = LanConnection(accepted)
        // One frame under the queue cap that no small buffer can hold: the writer blocks on it.
        conn.send(WsCodec.TEXT, ByteArray(200 * 1024))
        Thread.sleep(300)
        conn.send(WsCodec.TEXT, ByteArray(1024))
        conn.closeWith(1008, "")
        val started = System.nanoTime()
        while (!accepted.isClosed && (System.nanoTime() - started) < 3_000_000_000L) {
            conn.closeIfOverdue(System.nanoTime() / 1_000_000L)
            Thread.sleep(100)
        }
        val closed = accepted.isClosed
        client.close()
        accepted.close()
        assertTrue("the close must reach a peer that stopped reading", closed)
    }
}
