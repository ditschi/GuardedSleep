package org.guardedsleep.app.outputs

import java.io.File
import java.net.InetAddress
import java.net.InetSocketAddress
import java.net.Socket
import java.net.SocketAddress
import java.security.MessageDigest
import javax.net.SocketFactory
import kotlin.time.Duration.Companion.milliseconds
import okhttp3.Dns
import okhttp3.tls.HandshakeCertificates
import okhttp3.tls.HeldCertificate
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.net.GuardedConnections
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * The trust of design D7 on the raw MQTT `SSLSocket`, the half owed from slice 5: held test
 * certificates, a TLS [FakeMqttBroker] whose event list proves what was sent, and the guarded
 * factory with a test socket factory (every connect goes to the fake broker). "Public" is a
 * certificate the held CA vouches for, standing in for the system anchors.
 */
class MqttTlsTest {
    @get:Rule val tmp = TemporaryFolder()
    private val host = "broker.example.test"
    private val clock = ManualScheduler()
    private val brokers = mutableListOf<FakeMqttBroker>()

    @After fun stop() = brokers.forEach { it.close() }

    private fun certFor(name: String) =
        HeldCertificate.Builder().addSubjectAlternativeName(name).commonName(name).build()

    private fun fingerprint(cert: HeldCertificate): String =
        MessageDigest.getInstance("SHA-256").digest(cert.certificate.encoded).joinToString("") {
            "%02x".format(it)
        }

    private fun tlsBroker(cert: HeldCertificate) =
        FakeMqttBroker(
                tls = HandshakeCertificates.Builder().heldCertificate(cert).build().sslContext()
            )
            .also { brokers += it }

    private fun publiclyValid(cert: HeldCertificate): GuardedConnections.TestTrust {
        val client = HandshakeCertificates.Builder().addTrustedCertificate(cert.certificate).build()
        return GuardedConnections.TestTrust(client.sslSocketFactory(), client.trustManager)
    }

    private fun toBroker(broker: FakeMqttBroker) =
        object : SocketFactory() {
            private fun redirected() =
                object : Socket() {
                    override fun connect(endpoint: SocketAddress, timeout: Int) =
                        super.connect(
                            InetSocketAddress(InetAddress.getLoopbackAddress(), broker.port),
                            timeout,
                        )
                }

            override fun createSocket(): Socket = redirected()

            override fun createSocket(h: String, p: Int): Socket = redirected()

            override fun createSocket(h: String, p: Int, a: InetAddress, lp: Int): Socket =
                redirected()

            override fun createSocket(h: InetAddress, p: Int): Socket = redirected()

            override fun createSocket(h: InetAddress, p: Int, a: InetAddress, lp: Int) =
                redirected()
        }

    private fun client(
        broker: FakeMqttBroker,
        trust: GuardedConnections.TestTrust? = null,
        pin: String? = null,
    ) =
        MqttClient(
            GuardedMqttTransport(
                GuardedConnections(toBroker(broker), trust),
                Dns { listOf(InetAddress.getByName("192.168.1.20")) },
                { setOf(host) },
                { pin },
            ),
            clock,
            ackTimeout = 2_000.milliseconds,
        )

    private val config =
        MqttConfig(
            MqttEndpoint(host, 8883, tls = true),
            user = "gs-user",
            password = "s3cret-pass",
            installId = "abcd2345abcd2345abcd234567",
        )

    // spec: alert-outputs/host-name-does-not-match-failure
    @Test
    fun aWrongHostNameWithoutAPinIsACertificateError() {
        val wrongName = certFor("other.example.test")
        val broker = tlsBroker(wrongName)

        val outcome = client(broker, trust = publiclyValid(wrongName)).connect(config)

        assertEquals(SendOutcome.Failed(FailureReason.CertificateError), outcome)
        broker.awaitIdle()
        assertTrue("the broker saw no CONNECT", broker.events.isEmpty())
    }

    // spec: alert-outputs/self-signed-certificate-trusted-once
    @Test
    fun anUntrustedChainClosesAfterTheHandshakeAndOffersTheFingerprint() {
        val selfSigned = certFor(host)
        val broker = tlsBroker(selfSigned)

        val outcome = client(broker).connect(config)

        assertEquals(
            SendOutcome.Failed(FailureReason.CertificateUntrusted(fingerprint(selfSigned))),
            outcome,
        )
        broker.awaitIdle()
        assertTrue(
            "neither the user name nor the password reached the peer",
            broker.events.isEmpty(),
        )
    }

    // spec: alert-outputs/self-signed-certificate-trusted-once
    @Test
    fun onceTrustedThePinnedBrokerGetsTheConnect() {
        val selfSigned = certFor(host)
        val broker = tlsBroker(selfSigned)

        val outcome = client(broker, pin = fingerprint(selfSigned)).connect(config)

        assertEquals(SendOutcome.Delivered, outcome)
        assertEquals("gs-user", broker.connects.single().user)
    }

    // spec: alert-outputs/pinned-certificate-changes-attack
    @Test
    fun aPinnedBrokerRefusesAnotherPubliclyValidLeaf() {
        val presented = certFor(host)
        val broker = tlsBroker(presented)
        val pinned = fingerprint(certFor(host))

        val outcome = client(broker, trust = publiclyValid(presented), pin = pinned).connect(config)

        assertEquals(
            SendOutcome.Failed(FailureReason.CertificateChanged(fingerprint(presented))),
            outcome,
        )
        broker.awaitIdle()
        assertTrue("nothing is sent before the parent confirms", broker.events.isEmpty())
    }

    // spec: alert-outputs/trusted-fingerprint-overrides-the-host-name
    @Test
    fun aPinnedLeafPassesWhateverItsHostName() {
        val wrongName = certFor("other.example.test")
        val broker = tlsBroker(wrongName)

        val outcome = client(broker, pin = fingerprint(wrongName)).connect(config)

        assertEquals(SendOutcome.Delivered, outcome)
        assertEquals(1, broker.connects.size)
    }

    // spec: alert-outputs/pinned-certificate-changes-attack
    @Test
    fun editingTheHostOrThePortOfTheBrokerDeletesItsPin() {
        val store = OutputSettingsStore(File(tmp.root, OutputSettingsStore.FILE_NAME), FakeCipher())
        val endpoint = config.endpoint
        store.saveMqtt(config)
        store.trustMqttCertificate(endpoint, "ab".repeat(32))
        assertEquals("ab".repeat(32), store.mqttPin(endpoint))

        val otherPort = config.copy(endpoint = endpoint.copy(port = 8884))
        store.saveMqtt(otherPort)
        assertNull(store.mqttPin(otherPort.endpoint))
        store.saveMqtt(config)
        assertNull("the old pin does not come back after a port edit", store.mqttPin(endpoint))

        store.trustMqttCertificate(endpoint, "cd".repeat(32))
        val otherHost = config.copy(endpoint = endpoint.copy(host = "other.example.test"))
        store.saveMqtt(otherHost)
        assertNull(store.mqttPin(otherHost.endpoint))
        store.saveMqtt(config)
        assertNull("the old pin does not come back after a host edit", store.mqttPin(endpoint))
    }

    @Test
    fun aSavedPinSurvivesUnchangedSettings() {
        val store = OutputSettingsStore(File(tmp.root, OutputSettingsStore.FILE_NAME), FakeCipher())
        store.saveMqtt(config)
        store.trustMqttCertificate(config.endpoint, "ab".repeat(32))

        store.saveMqtt(config.copy(prefix = "home/baby"))

        assertEquals("a prefix edit keeps the pin", "ab".repeat(32), store.mqttPin(config.endpoint))
    }
}
