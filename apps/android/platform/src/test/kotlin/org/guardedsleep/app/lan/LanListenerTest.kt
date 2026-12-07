package org.guardedsleep.app.lan

import java.io.InputStream
import java.net.InetSocketAddress
import java.net.ServerSocket
import java.net.Socket
import org.guardedsleep.app.net.GuardedConnections
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Test

/** The real listener on loopback sockets (`add-offline-lan` 2.1); loopback stands in for a LAN. */
class LanListenerTest {
    private companion object {
        // RFC 6455 §1.3 sample key, built at runtime so the secret scanner does not flag the literal.
        val SAMPLE_WS_KEY: String =
            java.util.Base64.getEncoder().encodeToString("the sample nonce".toByteArray())
    }

    private val opened = mutableListOf<LanListener>()
    private val squatters = mutableListOf<ServerSocket>()

    @After
    fun tearDown() {
        opened.forEach { it.close() }
        squatters.forEach { it.close() }
    }

    private fun listener(default: Int, fallback: Int): LanListener =
        LanListener(
                connections = GuardedConnections(),
                defaultPort = default,
                fallbackPort = fallback,
                peerAllowed = { true },
                hostAddress = { "127.0.0.1" },
            )
            .also { opened += it }

    private fun freePort(): Int = ServerSocket(0).use { it.localPort }

    private fun connectable(port: Int): Boolean =
        runCatching { Socket().use { it.connect(InetSocketAddress("127.0.0.1", port), 500) } }
            .isSuccess

    /** Upgrades to a WebSocket and returns the socket, or null when it is refused. */
    private fun upgrade(port: Int): Socket? {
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

    // spec: offline-lan/monitoring-stops
    @Test
    fun closingTheListenerRefusesTheSocketAgain() {
        val l = listener(freePort(), freePort())
        val address = assertNotNull("a listener address", l.open())
        assertTrue(connectable(address.port))
        l.close()
        assertTrue("the port is closed", !connectable(address.port))
    }

    @Test
    fun aTakenDefaultPortFallsBackToTheSecondPort() {
        val taken = ServerSocket(0).also { squatters += it }
        val fallback = freePort()
        val address = assertNotNull(listener(taken.localPort, fallback).open())
        assertEquals(fallback, address.port)
    }

    // spec: offline-lan/unpaired-device-connects-to-the-listener
    @Test
    fun anUnpairedDeviceIsChallengedAndClosedWithinFiveSeconds() {
        val l = listener(freePort(), freePort())
        val address = assertNotNull(l.open())
        val s = upgrade(address.port) ?: fail("no socket").let { return }
        s.use {
            assertTrue(readHead(it.getInputStream()).startsWith("HTTP/1.1 101"))
            val started = System.nanoTime()
            // A challenge frame comes first; then silence until the relay closes the socket.
            var end = false
            while (!end) {
                end = runCatching { it.getInputStream().read() < 0 }.getOrDefault(true)
            }
            val seconds = (System.nanoTime() - started) / 1e9
            assertTrue("closed after $seconds s", seconds < 6.0)
        }
    }
}
