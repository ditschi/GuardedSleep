package org.guardedsleep.app.net

import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Proxy
import java.net.Socket
import java.net.SocketAddress
import javax.net.SocketFactory
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import okhttp3.Dns
import okhttp3.OkHttpClient
import okhttp3.Request
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Test

/**
 * The connection-time check of the `AlertOutput` policy (add-local-alert-outputs D3): every
 * connection resolves again and checks every address; the test socket factory sends each connect to
 * the local [server], whatever address the check admitted, so the server's request count proves
 * what left the device.
 */
class AlertOutputConnectionTest {
    private val server = MockWebServer()

    @Before fun start() = server.start()

    @After fun stop() = server.close()

    /** Resolver that answers with the saved address first and the public one afterwards. */
    private class MovingDns(private val first: String, private val later: String) : Dns {
        var calls = 0

        override fun lookup(hostname: String): List<InetAddress> =
            listOf(InetAddress.getByName(if (calls++ == 0) first else later))
    }

    private fun toServer() =
        object : SocketFactory() {
            private fun redirected() =
                object : Socket() {
                    override fun connect(endpoint: SocketAddress, timeout: Int) =
                        super.connect(InetSocketAddress(server.hostName, server.port), timeout)
                }

            override fun createSocket(): Socket = redirected()

            override fun createSocket(host: String, port: Int): Socket = redirected()

            override fun createSocket(host: String, port: Int, a: InetAddress, p: Int): Socket =
                redirected()

            override fun createSocket(host: InetAddress, port: Int): Socket = redirected()

            override fun createSocket(host: InetAddress, port: Int, a: InetAddress, p: Int) =
                redirected()
        }

    private fun ok() = server.enqueue(MockResponse.Builder().code(200).build())

    private fun client(policy: AddressPolicy, dns: Dns): OkHttpClient =
        GuardedConnections(toServer()).httpClient(policy, dns)

    private fun refusal(url: String, client: OkHttpClient): AddressRefusedException? {
        val error = runCatching { client.newCall(Request.Builder().url(url).build()).execute() }
        var cause: Throwable? = error.exceptionOrNull()
        while (cause != null && cause !is AddressRefusedException) cause = cause.cause
        return cause
    }

    @Test
    fun host_name_moves_to_a_public_address() {
        // spec: alert-outputs/host-name-moves-to-a-public-address-attack
        ok()
        ok() // a refusal must leave this one unused
        val dns = MovingDns("192.168.1.20", "203.0.113.5")
        val client = client(AddressPolicy.AlertOutput(savedLocal = true), dns)
        val url = "http://ha.lan/api/webhook/gs"
        client.newCall(Request.Builder().url(url).build()).execute().close()
        assertEquals(1, server.requestCount)
        client.connectionPool.evictAll() // the next send connects, so it resolves and checks again
        val refused = refusal(url, client)
        assertNotNull("second connection must be refused", refused)
        assertEquals(false, refused?.needsWarning)
        assertEquals("nothing leaves the device", 1, server.requestCount)
    }

    @Test
    fun encrypted_local_host_moves_to_the_internet() {
        // spec: alert-outputs/encrypted-local-host-moves-to-the-internet-attack
        ok()
        val dns = Dns { listOf(InetAddress.getByName("203.0.113.5")) }
        val unconfirmed =
            AddressPolicy.AlertOutput(savedLocal = true, encrypted = true, warningConfirmed = false)
        val refused = refusal("https://ha.lan/api/webhook/gs", client(unconfirmed, dns))
        assertEquals(true, refused?.needsWarning)
        assertEquals("nothing is sent", 0, server.requestCount)
    }

    @Test
    fun redirect_is_not_followed() {
        // spec: alert-outputs/redirect-is-not-followed-attack
        server.enqueue(
            MockResponse.Builder()
                .code(302)
                .addHeader("Location", "https://203.0.113.5/collect")
                .build()
        )
        ok() // what a followed redirect would receive
        val dns = Dns { listOf(InetAddress.getByName("192.168.1.20")) }
        val client = client(AddressPolicy.AlertOutput(savedLocal = true), dns)
        val result = runCatching {
            client.newCall(Request.Builder().url("http://ha.lan/hook").build()).execute()
        }
        val code = result.getOrNull()?.use { it.code }
        assertEquals("redirect was followed: ${result.exceptionOrNull() ?: code}", 302, code)
        assertEquals("the redirect target is not contacted", 1, server.requestCount)
    }

    @Test
    fun public_address_is_refused_although_the_socket_factory_would_reach_the_server() {
        // The test socket factory only redirects the connect; the check still sees the fake Dns.
        ok()
        val dns = Dns { listOf(InetAddress.getByName("203.0.113.5")) }
        val client = client(AddressPolicy.AlertOutput(savedLocal = true), dns)
        assertTrue("public address must be refused", refusal("http://ha.lan/hook", client) != null)
        assertEquals("connected to 203.0.113.5", 0, server.requestCount)
    }

    @Test
    fun every_resolved_address_is_checked_and_no_proxy_resolves_the_name() {
        val mixed = Dns {
            listOf("192.168.1.20", "203.0.113.5").map { InetAddress.getByName(it) }
        }
        ok()
        val client = client(AddressPolicy.AlertOutput(savedLocal = true), mixed)
        assertEquals(Proxy.NO_PROXY, client.proxy)
        assertTrue(refusal("http://ha.lan/hook", client) != null)
        assertEquals(0, server.requestCount)
    }

    @Test
    fun lan_only_refuses_a_shared_address_that_the_output_policy_allows() {
        val dns = Dns { listOf(InetAddress.getByName("100.101.102.103")) }
        ok()
        assertTrue(refusal("http://x.ts.net/", client(AddressPolicy.LanOnly, dns)) != null)
        assertEquals("LanOnly sent nothing", 0, server.requestCount)
        client(AddressPolicy.AlertOutput(savedLocal = true), dns)
            .newCall(Request.Builder().url("http://x.ts.net/").build())
            .execute()
            .close()
        assertEquals(1, server.requestCount)
    }
}
