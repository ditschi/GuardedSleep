package org.guardedsleep.app.outputs

import java.io.Closeable
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import java.net.InetAddress
import java.net.ServerSocket
import java.net.Socket
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import javax.net.ServerSocketFactory
import javax.net.ssl.SSLContext
import javax.net.ssl.SSLSocket

/** What the broker saw, in arrival order across all connections. */
sealed interface BrokerEvent {
    data class Connect(
        val protocol: String,
        val level: Int,
        val flags: Int,
        val keepAliveS: Int,
        val clientId: String,
        val willTopic: String?,
        val willPayload: String?,
        val user: String?,
        val password: String?,
    ) : BrokerEvent

    data class Publish(
        val topic: String,
        val payload: String,
        val qos: Int,
        val retain: Boolean,
        val packetId: Int?,
    ) : BrokerEvent

    data object Disconnect : BrokerEvent

    data object PingRequest : BrokerEvent
}

/**
 * A byte-level fake MQTT 3.1.1 broker on a loopback socket, optionally over TLS. It parses packets
 * with its own small reader (independent of the code under test), records [events], acknowledges
 * CONNECT and QoS 1 PUBLISH, and, like a real broker, publishes the last will of a connection that
 * ended without DISCONNECT ([willsPublished]).
 *
 * [rawConnack] replaces the CONNACK bytes (a hostile broker); [pubackIdOffset] acknowledges with a
 * wrong packet id when not 0; [eventPubackIdOffset] does so only for PUBLISH to an `/event` topic,
 * so a connect (announcements) succeeds and only the event is not acknowledged correctly.
 */
class FakeMqttBroker(
    tls: SSLContext? = null,
    private val connackCode: Int = 0,
    private val rawConnack: ByteArray? = null,
    private val pubackIdOffset: Int = 0,
    private val eventPubackIdOffset: Int = 0,
) : Closeable {
    private val server: ServerSocket =
        (tls?.serverSocketFactory ?: ServerSocketFactory.getDefault()).createServerSocket(
            0,
            5,
            InetAddress.getLoopbackAddress(),
        )
    private val sockets = CopyOnWriteArrayList<Socket>()
    private val accepted = AtomicInteger()
    private val open = AtomicInteger()
    private val acceptor = Thread(::acceptLoop, "fake-mqtt-broker").apply { isDaemon = true }

    val port: Int
        get() = server.localPort

    val events = CopyOnWriteArrayList<BrokerEvent>()
    val willsPublished = CopyOnWriteArrayList<BrokerEvent.Publish>()
    val handshakeFailures = AtomicInteger()

    init {
        acceptor.start()
    }

    val connects: List<BrokerEvent.Connect>
        get() = events.filterIsInstance<BrokerEvent.Connect>()

    val publishes: List<BrokerEvent.Publish>
        get() = events.filterIsInstance<BrokerEvent.Publish>()

    /** The connection ends abruptly, as when the parent phone's battery dies. */
    fun dropConnections() = sockets.forEach { runCatching { it.close() } }

    /** Waits (at most [ms]) until [connections] were accepted and all of them have ended. */
    fun awaitIdle(connections: Int = 1, ms: Long = 3_000) {
        val end = System.nanoTime() + ms * 1_000_000
        while (!idle(connections) && System.nanoTime() < end) {
            Thread.sleep(10)
        }
    }

    private fun idle(connections: Int) = accepted.get() >= connections && open.get() == 0

    override fun close() {
        runCatching { server.close() }
        dropConnections()
    }

    private fun acceptLoop() {
        while (!server.isClosed) {
            val socket = runCatching { server.accept() }.getOrNull() ?: return
            sockets += socket
            accepted.incrementAndGet()
            open.incrementAndGet()
            Thread({ serve(socket) }, "fake-mqtt-connection").apply { isDaemon = true }.start()
        }
    }

    /** One connection's state: its CONNECT (for the will) and whether it ended with DISCONNECT. */
    private class Session(val output: OutputStream) {
        var connect: BrokerEvent.Connect? = null
        var clean = false
    }

    private fun serve(socket: Socket) {
        val session = Session(socket.getOutputStream())
        try {
            if (handshakeFails(socket)) return
            val input = socket.getInputStream()
            while (true) {
                val (first, body) = readPacket(input) ?: break
                if (!handle(session, first, body)) break
            }
        } catch (_: IOException) {
            // the connection broke: handled below as an abrupt end
        } finally {
            publishWill(session)
            runCatching { socket.close() }
            open.decrementAndGet()
        }
    }

    private fun handshakeFails(socket: Socket): Boolean {
        val tls = socket as? SSLSocket ?: return false
        return try {
            tls.startHandshake()
            false
        } catch (e: IOException) {
            handshakeFailures.incrementAndGet()
            true
        }
    }

    /** Answers one packet; false when the connection ended with DISCONNECT. */
    private fun handle(session: Session, first: Int, body: ByteArray): Boolean {
        when (first shr 4) {
            CONNECT -> {
                session.connect = parseConnect(body).also(events::add)
                send(session, rawConnack ?: byteArrayOf(0x20, 0x02, 0x00, connackCode.toByte()))
            }
            PUBLISH -> acknowledge(session, parsePublish(first, body).also(events::add))
            PINGREQ -> {
                events += BrokerEvent.PingRequest
                send(session, byteArrayOf(0xD0.toByte(), 0x00))
            }
            DISCONNECT -> {
                events += BrokerEvent.Disconnect
                session.clean = true
                return false
            }
        }
        return true
    }

    private fun acknowledge(session: Session, publish: BrokerEvent.Publish) {
        if (publish.qos != 1) return
        val offset =
            pubackIdOffset + if (publish.topic.endsWith("/event")) eventPubackIdOffset else 0
        val id = (publish.packetId!! + offset) and 0xFFFF
        send(session, byteArrayOf(0x40, 0x02, (id shr 8).toByte(), id.toByte()))
    }

    private fun send(session: Session, bytes: ByteArray) {
        session.output.write(bytes)
        session.output.flush()
    }

    /** Like a real broker: the will of a connection that ended without DISCONNECT is published. */
    private fun publishWill(session: Session) {
        val will = session.connect
        if (!session.clean && will?.willTopic != null) {
            willsPublished +=
                BrokerEvent.Publish(will.willTopic, will.willPayload.orEmpty(), 1, true, null)
        }
    }

    private fun readPacket(input: InputStream): Pair<Int, ByteArray>? {
        val first = input.read()
        if (first < 0) return null
        var length = 0
        var shift = 0
        while (true) {
            val b = input.read()
            if (b < 0) return null
            length = length or ((b and 0x7F) shl shift)
            if (b and 0x80 == 0) break
            shift += 7
        }
        val body = input.readNBytes(length)
        return if (body.size < length) null else first to body
    }

    private class Reader(val b: ByteArray) {
        var at = 0

        fun u8() = b[at++].toInt() and 0xFF

        fun u16() = (u8() shl 8) or u8()

        fun string(): String {
            val n = u16()
            return String(b, at, n, Charsets.UTF_8).also { at += n }
        }

        fun rest() = String(b, at, b.size - at, Charsets.UTF_8)
    }

    private fun parseConnect(body: ByteArray): BrokerEvent.Connect {
        val r = Reader(body)
        val protocol = r.string()
        val level = r.u8()
        val flags = r.u8()
        val keepAlive = r.u16()
        val clientId = r.string()
        val willTopic = if (flags and WILL != 0) r.string() else null
        val willPayload = if (flags and WILL != 0) r.string() else null
        val user = if (flags and USER != 0) r.string() else null
        val password = if (flags and PASSWORD != 0) r.string() else null
        return BrokerEvent.Connect(
            protocol,
            level,
            flags,
            keepAlive,
            clientId,
            willTopic,
            willPayload,
            user,
            password,
        )
    }

    private fun parsePublish(first: Int, body: ByteArray): BrokerEvent.Publish {
        val qos = (first shr 1) and 3
        val r = Reader(body)
        val topic = r.string()
        val id = if (qos > 0) r.u16() else null
        return BrokerEvent.Publish(topic, r.rest(), qos, first and 1 == 1, id)
    }

    companion object {
        const val CONNECT = 1
        const val PUBLISH = 3
        const val PINGREQ = 12
        const val DISCONNECT = 14
        const val USER = 0x80
        const val PASSWORD = 0x40
        const val WILL_RETAIN = 0x20
        const val WILL_QOS_MASK = 0x18
        const val WILL = 0x04
        const val CLEAN_SESSION = 0x02

        /** A CONNACK whose remaining length takes 5 bytes (MQTT allows 4). */
        val OVERSIZED_CONNACK =
            byteArrayOf(0x20, 0x80.toByte(), 0x80.toByte(), 0x80.toByte(), 0x80.toByte(), 0x01)
    }
}
