package org.guardedsleep.app.outputs

import java.net.ConnectException
import java.net.InetAddress
import java.net.Socket
import kotlin.time.Duration.Companion.milliseconds
import org.guardedsleep.app.fixtures.ManualScheduler
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The MQTT client (design D4) against the byte-level [FakeMqttBroker]: what goes on the wire, in
 * which order, and what the client reports. Time is the [ManualScheduler]'s.
 */
class MqttClientTest {
    private val clock = ManualScheduler()
    private val brokers = mutableListOf<FakeMqttBroker>()
    private val id = "abcd2345abcd2345abcd234567"

    @After fun stop() = brokers.forEach { it.close() }

    private fun broker(
        connackCode: Int = 0,
        rawConnack: ByteArray? = null,
        pubackIdOffset: Int = 0,
        eventPubackIdOffset: Int = 0,
    ) =
        FakeMqttBroker(null, connackCode, rawConnack, pubackIdOffset, eventPubackIdOffset).also {
            brokers += it
        }

    private fun toLoopback(broker: FakeMqttBroker) = MqttTransport { _ ->
        val socket = Socket(InetAddress.getLoopbackAddress(), broker.port)
        object : MqttLink {
            override val input = socket.getInputStream()
            override val output = socket.getOutputStream()

            override fun setReadTimeout(ms: Int) {
                socket.soTimeout = ms
            }

            override fun close() = socket.close()
        }
    }

    private fun config(
        broker: FakeMqttBroker,
        prefix: String = "guardedsleep",
        discovery: Boolean = true,
    ) =
        MqttConfig(
            MqttEndpoint("192.168.1.20", broker.port, tls = false),
            user = "gs-user",
            password = "s3cret-pass",
            prefix = prefix,
            discovery = discovery,
            installId = id,
        )

    private fun client(broker: FakeMqttBroker) =
        MqttClient(toLoopback(broker), clock, ackTimeout = 300.milliseconds)

    private fun topics(prefix: String = "guardedsleep") =
        listOf("state", "availability").map { "$prefix/$id/$it" } +
            listOf(
                "homeassistant/binary_sensor/gs_$id/noise_alert/config",
                "homeassistant/sensor/gs_$id/volume_step/config",
                "homeassistant/sensor/gs_$id/connection/config",
            )

    @Test
    fun connectCarriesClientIdCredentialsAndTheRetainedLastWill() {
        val broker = broker()
        val outcome = client(broker).connect(config(broker))

        assertEquals(SendOutcome.Delivered, outcome)
        val connect = broker.connects.single()
        assertEquals("MQTT", connect.protocol)
        assertEquals(4, connect.level)
        assertEquals("gs-$id", connect.clientId)
        assertEquals("gs-user", connect.user)
        assertEquals("s3cret-pass", connect.password)
        assertEquals("guardedsleep/$id/availability", connect.willTopic)
        assertEquals("offline", connect.willPayload)
        assertEquals(
            "user, password, will retain, will QoS 1, will, clean session",
            FakeMqttBroker.USER or
                FakeMqttBroker.PASSWORD or
                FakeMqttBroker.WILL_RETAIN or
                0x08 or
                FakeMqttBroker.WILL or
                FakeMqttBroker.CLEAN_SESSION,
            connect.flags,
        )
        assertTrue(
            "keep-alive 60 s or less: 1.5 x is the 90 s of the spec",
            connect.keepAliveS in 1..60,
        )
    }

    // spec: alert-outputs/parent-device-disappears
    @Test
    fun aBrokenConnectionLeavesTheWillToTheBrokerAndTheClientSendsNoOfflineItself() {
        val broker = broker()
        val client = client(broker)
        assertEquals(SendOutcome.Delivered, client.connect(config(broker)))

        broker.dropConnections()
        broker.awaitIdle()
        val outcome = client.publishEvent("""{"event":"test"}""")

        assertEquals(SendOutcome.Failed(FailureReason.NotReachable), outcome)
        assertEquals(
            "the broker publishes the will of the connection that ended without DISCONNECT",
            listOf(BrokerEvent.Publish("guardedsleep/$id/availability", "offline", 1, true, null)),
            broker.willsPublished.toList(),
        )
        assertTrue(
            "the client never publishes offline on its own",
            broker.publishes.none { it.topic.endsWith("/availability") && it.payload == "offline" },
        )
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun eventsAreQos1NotRetainedAndDeliveredByPubackOfTheirPacketId() {
        val broker = broker()
        val client = client(broker)
        client.connect(config(broker))

        assertEquals(SendOutcome.Delivered, client.publishEvent("""{"event":"test","ts":"t"}"""))
        assertEquals(SendOutcome.Delivered, client.publishEvent("""{"event":"test","ts":"u"}"""))

        val events = broker.publishes.filter { it.topic == "guardedsleep/$id/event" }
        assertEquals(
            listOf("""{"event":"test","ts":"t"}""", """{"event":"test","ts":"u"}"""),
            events.map { it.payload },
        )
        assertTrue(events.all { it.qos == 1 && !it.retain })
        val ids = events.map { it.packetId }
        assertTrue("non-zero packet ids", ids.all { it != null && it != 0 })
        assertEquals("distinct packet ids", 2, ids.toSet().size)
    }

    @Test
    fun aPubackWithAnotherPacketIdIsNotDelivery() {
        val broker = broker(eventPubackIdOffset = 1)
        val client = client(broker)
        assertEquals(SendOutcome.Delivered, client.connect(config(broker)))

        val outcome = client.publishEvent("""{"event":"test"}""")

        assertEquals(SendOutcome.Failed(FailureReason.Timeout), outcome)
    }

    @Test
    fun aWrongPubackOfTheAnnouncementsFailsTheConnect() {
        val broker = broker(pubackIdOffset = 1)
        val client = client(broker)

        val outcome = client.connect(config(broker))

        assertTrue(
            "a connect is delivered only by matching ids: $outcome",
            outcome is SendOutcome.Failed,
        )
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun connectPublishesRetainedAvailabilityDiscoveryAndStateAtQos1() {
        val broker = broker()
        client(broker).connect(config(broker))

        val retained = broker.publishes.filter { it.retain }
        assertTrue("all retained messages are QoS 1", retained.all { it.qos == 1 })
        assertEquals(
            "retained messages of a first connect",
            topics().toSet(),
            retained.map { it.topic }.toSet(),
        )
        val byTopic = retained.associateBy { it.topic }
        assertEquals("online", byTopic.getValue("guardedsleep/$id/availability").payload)
        assertEquals("idle", byTopic.getValue("guardedsleep/$id/state").payload)
    }

    @Test
    fun stateIsRetainedQos1AtTheStateTopic() {
        val broker = broker()
        val client = client(broker)
        client.connect(config(broker))

        assertEquals(SendOutcome.Delivered, client.publishState("alert"))

        val last = broker.publishes.last()
        assertEquals(
            BrokerEvent.Publish("guardedsleep/$id/state", "alert", 1, true, last.packetId),
            last,
        )
    }

    @Test
    fun discoveryOffAnnouncesNothing() {
        val broker = broker()
        client(broker).connect(config(broker, discovery = false))

        assertTrue(broker.publishes.none { it.topic.startsWith("homeassistant/") })
        assertTrue(broker.publishes.any { it.topic == "guardedsleep/$id/availability" })
    }

    // spec: alert-outputs/output-turned-off-clears-the-broker
    @Test
    fun turningTheOutputOffClearsTheRetainedMessagesBeforeItDisconnects() {
        val broker = broker()
        val client = client(broker)
        client.connect(config(broker))
        val before = broker.events.size

        client.reconfigure(null)
        broker.awaitIdle()

        val after = broker.events.drop(before)
        val cleared = after.filterIsInstance<BrokerEvent.Publish>()
        assertEquals(
            "state, availability and the three discovery documents, each cleared",
            topics().toSet(),
            cleared.filter { it.payload.isEmpty() && it.retain }.map { it.topic }.toSet(),
        )
        assertEquals(
            "nothing else is published",
            cleared.size,
            cleared.count { it.payload.isEmpty() },
        )
        assertEquals("the clearing comes before DISCONNECT", BrokerEvent.Disconnect, after.last())
    }

    // spec: alert-outputs/output-turned-off-clears-the-broker
    @Test
    fun aPrefixChangeClearsTheOldTopicsBeforeTheNewConnectionStarts() {
        val broker = broker()
        val client = client(broker)
        client.connect(config(broker))
        val before = broker.events.size

        client.reconfigure(config(broker, prefix = "home/baby"))
        broker.awaitIdle(connections = 2)

        val after = broker.events.drop(before)
        val firstConnect = after.indexOfFirst { it is BrokerEvent.Connect }
        assertTrue("a new connection follows", firstConnect > 0)
        val clearedFirst =
            after.take(firstConnect).filterIsInstance<BrokerEvent.Publish>().filter {
                it.payload.isEmpty() && it.retain
            }
        assertEquals(topics("guardedsleep").toSet(), clearedFirst.map { it.topic }.toSet())
        assertEquals(
            "home/baby/$id/availability",
            (after[firstConnect] as BrokerEvent.Connect).willTopic,
        )
    }

    // spec: alert-outputs/output-turned-off-clears-the-broker
    @Test
    fun turningDiscoveryOffClearsTheOldRetainedMessages() {
        val broker = broker()
        val client = client(broker)
        client.connect(config(broker))
        val before = broker.events.size

        client.reconfigure(config(broker, discovery = false))
        broker.awaitIdle(connections = 2)

        val cleared =
            broker.events.drop(before).filterIsInstance<BrokerEvent.Publish>().filter {
                it.payload.isEmpty() && it.retain
            }
        assertEquals(topics().toSet(), cleared.map { it.topic }.toSet())
        assertTrue(
            "no discovery document is announced afterwards",
            broker.events.drop(before).filterIsInstance<BrokerEvent.Publish>().none {
                it.topic.startsWith("homeassistant/") && it.payload.isNotEmpty()
            },
        )
    }

    @Test
    fun aBrokerThatAnswersWithAnOversizedRemainingLengthIsRefused() {
        val broker = broker(rawConnack = FakeMqttBroker.OVERSIZED_CONNACK)
        val client = client(broker)

        val outcome = client.connect(config(broker))

        assertEquals(SendOutcome.Failed(FailureReason.NotReachable), outcome)
        broker.awaitIdle()
        assertEquals("the client did connect", 1, broker.connects.size)
        assertTrue("nothing is published after the refused answer", broker.publishes.isEmpty())
    }

    @Test
    fun aBrokerThatRefusesTheLoginIsReportedAsRejectedWithItsCode() {
        val broker = broker(connackCode = 5)

        val outcome = client(broker).connect(config(broker))

        assertEquals(SendOutcome.Failed(FailureReason.Rejected(5)), outcome)
        assertTrue(broker.publishes.isEmpty())
    }

    @Test
    fun aDownBrokerIsTriedAtMostOncePerMinute() {
        var opens = 0
        val down = MqttTransport { _ ->
            opens++
            throw ConnectException("down")
        }
        val client = MqttClient(down, clock, ackTimeout = 300.milliseconds)
        val cfg = config(broker())

        assertTrue(client.connect(cfg) is SendOutcome.Failed)
        assertEquals(1, opens)
        clock.advanceBy(10_000)
        assertTrue(client.publishEvent("""{"event":"test"}""") is SendOutcome.Failed)
        assertEquals("no tighter loop than once a minute", 1, opens)
        clock.advanceBy(51_000)
        client.publishEvent("""{"event":"test"}""")
        assertEquals("after a minute the next event tries again", 2, opens)
    }
}
