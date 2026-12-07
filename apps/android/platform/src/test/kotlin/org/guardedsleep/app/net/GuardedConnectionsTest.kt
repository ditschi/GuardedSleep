package org.guardedsleep.app.net

import kotlin.time.Duration.Companion.seconds
import okhttp3.Response
import okhttp3.WebSocket
import okhttp3.WebSocketListener
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The cleartext rule at the URL level: `wss://` anywhere, `ws://` only toward private literals. */
class GuardedConnectionsTest {
    private val connections = GuardedConnections()

    private fun allowed(vararg urls: String) = urls.forEach {
        assertTrue("should allow $it", connections.allows(it))
    }

    private fun refused(vararg urls: String) = urls.forEach {
        assertFalse("should refuse $it", connections.allows(it))
    }

    @Test
    fun tlsPassesToAnyHost() {
        allowed("wss://gs.mydata.rocks/ws", "wss://relay.example:8443/x", "https://a.example/")
        allowed("wss://8.8.8.8/ws", "wss://[2001:db8::1]:443/ws")
    }

    @Test
    fun cleartextPassesOnlyToPrivateLiterals() {
        allowed(
            "ws://192.168.1.20:8787",
            "ws://10.0.2.2:8787/",
            "ws://172.20.0.5/ws",
            "http://10.0.0.1/",
        )
        allowed("ws://[fd00::1]:8787", "ws://[fc00::7]/ws?x=1", "ws://192.168.1.20:8787#f")
    }

    @Test
    fun cleartextToTheInternetLinkLocalAndNamesIsRefused() {
        refused(
            "ws://8.8.8.8:8787",
            "ws://gs.mydata.rocks/ws",
            "ws://localhost:8787",
            "ws://gs.local:8787",
        )
        refused(
            "ws://169.254.1.1:8787",
            "ws://100.64.0.1:8787",
            "ws://127.0.0.1:8787",
            "ws://0.0.0.0:1",
        )
        refused("ws://[fe80::1]:8787", "ws://[::ffff:10.0.0.1]:8787", "ws://[fd00::1%25wlan0]:8787")
        refused(
            "ws://167772161:8787",
            "ws://012.0.0.1:8787",
            "ws://0x0a.0.0.1:8787",
            "http://example.com/",
        )
    }

    @Test
    fun aTrickyAuthorityIsRefused() {
        refused(
            "ws://10.0.0.1@evil.example/",
            "ws://evil.example#@10.0.0.1/",
            "ws://evil.example\\@10.0.0.1/",
        )
        refused(
            "ws://10.0.0.1.evil.example/",
            "ws://evil.example?@10.0.0.1/",
            "ws://10.0.0.1 @evil.example/",
        )
    }

    @Test
    fun otherSchemesAndGarbageAreRefused() {
        refused(
            "ftp://10.0.0.1/",
            "file:///etc/hosts",
            "10.0.0.1:8787",
            "",
            "ws://",
            "ws:///x",
            "//10.0.0.1",
        )
        refused("WS://10.0.0.1", "ws:10.0.0.1", "ws://10.0.0.1:99999x/")
    }

    @Test
    fun aRefusedUrlOpensNothingAndCallsNoListener() {
        val listener =
            object : WebSocketListener() {
                override fun onOpen(webSocket: WebSocket, response: Response) = error("opened")

                override fun onFailure(webSocket: WebSocket, t: Throwable, response: Response?) =
                    error("failed")
            }
        assertNull(connections.openWebSocket("ws://8.8.8.8:8787", listener, 1.seconds))
        assertNull(connections.openWebSocket("not a url", listener, 1.seconds))
    }
}
