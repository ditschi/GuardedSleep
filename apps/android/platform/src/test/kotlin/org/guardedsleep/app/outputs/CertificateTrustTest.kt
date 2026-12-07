package org.guardedsleep.app.outputs

import java.io.File
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket
import java.net.SocketAddress
import java.security.MessageDigest
import javax.net.SocketFactory
import kotlin.time.Duration.Companion.seconds
import mockwebserver3.MockResponse
import mockwebserver3.MockWebServer
import okhttp3.Dns
import okhttp3.tls.HandshakeCertificates
import okhttp3.tls.HeldCertificate
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.net.GuardedConnections
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * Certificate trust of the webhook (design D7) over real TLS: held test certificates, a
 * [MockWebServer] whose request count proves what was sent, and the guarded client with a test
 * socket factory. "Public" below means a certificate the system trust would accept; the held CA
 * stands in for it through [GuardedConnections.TestTrust].
 *
 * The MQTT half of D7 (same trust manager on a raw `SSLSocket`) waits for slice 6: there is no MQTT
 * socket abstraction yet.
 */
class CertificateTrustTest {
    @get:Rule val tmp = TemporaryFolder()
    private val server = MockWebServer()
    private val host = "gs.example.test"
    private val destination = OutputDestination("https://$host/hook")
    private val body = """{"event":"noise_alert_started"}"""

    @After fun stop() = server.close()

    private fun certFor(name: String) =
        HeldCertificate.Builder().addSubjectAlternativeName(name).commonName(name).build()

    private fun fingerprint(cert: HeldCertificate): String =
        MessageDigest.getInstance("SHA-256").digest(cert.certificate.encoded).joinToString("") {
            "%02x".format(it)
        }

    private fun startTls(cert: HeldCertificate) {
        server.useHttps(
            HandshakeCertificates.Builder().heldCertificate(cert).build().sslSocketFactory()
        )
        server.start()
        server.enqueue(MockResponse.Builder().code(200).build())
    }

    /** The test stand-in for the system anchors: this certificate counts as publicly valid. */
    private fun publiclyValid(cert: HeldCertificate): GuardedConnections.TestTrust {
        val client = HandshakeCertificates.Builder().addTrustedCertificate(cert.certificate).build()
        return GuardedConnections.TestTrust(client.sslSocketFactory(), client.trustManager)
    }

    private fun toServer() =
        object : SocketFactory() {
            private fun redirected() =
                object : Socket() {
                    override fun connect(endpoint: SocketAddress, timeout: Int) =
                        super.connect(InetSocketAddress(server.hostName, server.port), timeout)
                }

            override fun createSocket(): Socket = redirected()

            override fun createSocket(h: String, p: Int): Socket = redirected()

            override fun createSocket(h: String, p: Int, a: InetAddress, lp: Int): Socket =
                redirected()

            override fun createSocket(h: InetAddress, p: Int): Socket = redirected()

            override fun createSocket(h: InetAddress, p: Int, a: InetAddress, lp: Int) =
                redirected()
        }

    private fun sender(trust: GuardedConnections.TestTrust? = null, pin: () -> String? = { null }) =
        WebhookSender(
            GuardedConnections(toServer(), trust),
            Dns { listOf(InetAddress.getByName("192.168.1.20")) },
            { setOf(host) },
            callTimeout = 2.seconds,
            pinFor = { pin() },
        )

    @Test
    fun aSelfSignedCertificateEndsAfterTheHandshakeAndIsSentToOnlyOnceTrusted() {
        // spec: alert-outputs/self-signed-certificate-trusted-once
        val cert = certFor(host)
        startTls(cert)
        var pin: String? = null
        val sender = sender(pin = { pin })

        val first = sender.send(destination, body)

        assertEquals(
            SendOutcome.Failed(FailureReason.CertificateUntrusted(fingerprint(cert))),
            first,
        )
        assertEquals("the server sees no request before trust", 0, server.requestCount)

        pin = fingerprint(cert)
        assertEquals(SendOutcome.Delivered, sender.send(destination, body))
        assertEquals(1, server.requestCount)
    }

    @Test
    fun aPinnedDestinationRefusesADifferentPubliclyValidCertificate() {
        // spec: alert-outputs/pinned-certificate-changes-attack
        val presented = certFor(host)
        startTls(presented)
        val pinned = fingerprint(certFor(host))

        val outcome =
            sender(trust = publiclyValid(presented), pin = { pinned }).send(destination, body)

        assertEquals(
            SendOutcome.Failed(FailureReason.CertificateChanged(fingerprint(presented))),
            outcome,
        )
        assertEquals("nothing is sent before the parent confirms", 0, server.requestCount)
    }

    @Test
    fun aWrongHostNameWithoutAPinIsACertificateError() {
        // spec: alert-outputs/host-name-does-not-match-failure
        val wrongName = certFor("other.example.test")
        startTls(wrongName)

        val outcome = sender(trust = publiclyValid(wrongName)).send(destination, body)

        assertEquals(SendOutcome.Failed(FailureReason.CertificateError), outcome)
        assertEquals(0, server.requestCount)
    }

    @Test
    fun aPinnedLeafPassesWhateverItsHostName() {
        // spec: alert-outputs/trusted-fingerprint-overrides-the-host-name
        val wrongName = certFor("other.example.test")
        startTls(wrongName)

        val outcome = sender(pin = { fingerprint(wrongName) }).send(destination, body)

        assertEquals(SendOutcome.Delivered, outcome)
        assertEquals(1, server.requestCount)
    }

    @Test
    fun editingThePortDeletesThePin() {
        val store = OutputSettingsStore(File(tmp.root, OutputSettingsStore.FILE_NAME), FakeCipher())
        val url = "https://$host:8123/hook"
        val other = "https://$host:8124/hook"
        store.saveWebhook(url)
        store.trustCertificate(url, "ab".repeat(32))
        assertEquals("ab".repeat(32), store.pinFor(url))

        store.saveWebhook(other)

        assertNull(store.pinFor(other))
        store.saveWebhook(url)
        assertNull("the old pin does not come back", store.pinFor(url))
    }
}
