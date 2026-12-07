package org.guardedsleep.app.outputs

import java.io.Closeable
import java.io.IOException
import java.io.InputStream
import java.io.OutputStream
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.link.Clock

/** Where the broker is; `mqtts://` (TLS, default port 8883) when [tls]. */
data class MqttEndpoint(val host: String, val port: Int, val tls: Boolean)

/** Everything the MQTT output needs to connect and publish (design D4). */
data class MqttConfig(
    val endpoint: MqttEndpoint,
    val user: String?,
    val password: String?,
    val prefix: String = MqttTopics.DEFAULT_PREFIX,
    val discovery: Boolean = true,
    /** The random install id of design D8; it is the only identifier in topics and unique ids. */
    val installId: String,
) {
    // Never the host, login or install id: the text may reach a log.
    override fun toString() =
        "MqttConfig(tls=${endpoint.tls}, prefix=$prefix, discovery=$discovery)"
}

data class MqttMessage(val topic: String, val payload: String, val retained: Boolean)

/** One open connection to a broker: the byte streams of a (TLS) socket. */
interface MqttLink : Closeable {
    val input: InputStream
    val output: OutputStream

    fun setReadTimeout(ms: Int)
}

/**
 * Opens a connection to the broker; production uses the guarded factory (`GuardedMqttTransport`).
 */
fun interface MqttTransport {
    @Throws(IOException::class) fun open(endpoint: MqttEndpoint): MqttLink
}

/**
 * The publish-only MQTT 3.1.1 client (design D4): a persistent connection with a retained last
 * will, QoS 1 events, retained state, availability and discovery. It reconnects only on the next
 * event and at most once a minute, never in a loop. Calls block (a try is bounded by [ackTimeout]
 * per packet) and belong on the output executor. Failures come from the fixed enum only.
 */
class MqttClient(
    private val transport: MqttTransport,
    private val clock: Clock,
    private val ackTimeout: Duration = 5.seconds,
) {
    private var config: MqttConfig? = null
    private var link: MqttLink? = null
    private var lastAttemptMs: Long? = null
    private var lastIoMs = 0L
    private var packetId = 0
    private var state = IDLE

    /** CONNECT, then retained availability `online`, discovery (if on) and state. */
    @Synchronized
    fun connect(config: MqttConfig): SendOutcome {
        this.config = config
        dropLink()
        return establish()
    }

    /** One event at QoS 1, not retained; delivered when its PUBACK (same packet id) arrived. */
    @Synchronized
    fun publishEvent(body: String): SendOutcome {
        val cfg = config ?: return NOT_REACHABLE
        return connected()
            ?: guarded { publishAcked(MqttMessage(MqttTopics.event(cfg), body, retained = false)) }
    }

    /** The retained state: idle, alert, paused or connection_alarm. */
    @Synchronized
    fun publishState(state: String): SendOutcome {
        val cfg = config ?: return NOT_REACHABLE
        this.state = state
        val wasConnected = link != null
        connected()?.let {
            return it
        }
        // A new connection published the state with its announcements.
        if (!wasConnected) return SendOutcome.Delivered
        return guarded { publishAcked(MqttMessage(MqttTopics.state(cfg), state, retained = true)) }
    }

    /**
     * Another config (or null: output off): the old retained state, availability and discovery
     * messages are cleared first, then the connection ends and the new one starts at once.
     */
    @Synchronized
    fun reconfigure(config: MqttConfig?): SendOutcome {
        val old = this.config
        if (old != null && link != null) {
            runCatching {
                MqttTopics.retained(old).forEach {
                    publishAcked(MqttMessage(it, "", retained = true))
                }
                sendDisconnect()
            }
        }
        dropLink()
        this.config = config
        state = IDLE
        return if (config == null) SendOutcome.Delivered else establish()
    }

    /**
     * PINGREQ when the connection was quiet for half the keep-alive; true while a connection
     * stands. The caller schedules it; a dead connection is left to the next event.
     */
    @Synchronized
    fun keepAlive(): Boolean {
        val l = link ?: return false
        if (clock.elapsedMs() - lastIoMs < PING_AFTER_MS) return true
        return try {
            l.output.write(MqttPackets.pingRequest())
            l.output.flush()
            l.setReadTimeout(ackTimeout.inWholeMilliseconds.toInt())
            repeat(MAX_PACKETS_PER_WAIT) {
                if (MqttPackets.read(l.input).type == MqttPackets.PINGRESP) {
                    lastIoMs = clock.elapsedMs()
                    return true
                }
            }
            dropLink()
            false
        } catch (_: IOException) {
            dropLink()
            false
        }
    }

    /**
     * Monitoring ended: `offline` retained, then a clean DISCONNECT (the broker drops the will).
     */
    @Synchronized
    fun close() {
        val cfg = config
        if (cfg != null && link != null) {
            runCatching {
                publishAcked(MqttMessage(MqttTopics.availability(cfg), OFFLINE, retained = true))
                sendDisconnect()
            }
        }
        dropLink()
    }

    /** Failure when there is no connection and none may start now; null when one stands. */
    private fun connected(): SendOutcome? {
        if (link != null) return null
        val last = lastAttemptMs
        if (last != null && clock.elapsedMs() - last < MIN_RECONNECT_MS) return NOT_REACHABLE
        return establish().takeIf { it is SendOutcome.Failed }
    }

    private fun establish(): SendOutcome {
        val cfg = config ?: return NOT_REACHABLE
        lastAttemptMs = clock.elapsedMs()
        return try {
            val opened = transport.open(cfg.endpoint)
            try {
                opened.setReadTimeout(ackTimeout.inWholeMilliseconds.toInt())
                val code = handshake(opened, cfg)
                if (code != 0) {
                    opened.close()
                    return SendOutcome.Failed(FailureReason.Rejected(code))
                }
                link = opened
                announce(cfg)
                SendOutcome.Delivered
            } catch (e: IOException) {
                opened.close()
                throw e
            }
        } catch (e: IOException) {
            dropLink()
            SendOutcome.Failed(classifyFailure(e))
        }
    }

    /** CONNECT and the CONNACK return code. */
    private fun handshake(opened: MqttLink, cfg: MqttConfig): Int {
        opened.output.write(
            MqttPackets.connect(
                MqttLogin(
                    "gs-${cfg.installId}",
                    cfg.user,
                    cfg.password,
                    MqttMessage(MqttTopics.availability(cfg), OFFLINE, retained = true),
                )
            )
        )
        opened.output.flush()
        val ack = MqttPackets.read(opened.input)
        if (ack.type != MqttPackets.CONNACK || ack.body.size != 2) {
            throw MqttProtocolException("no CONNACK")
        }
        lastIoMs = clock.elapsedMs()
        return ack.body[1].toInt() and 0xFF
    }

    private fun announce(cfg: MqttConfig) {
        publishAcked(MqttMessage(MqttTopics.availability(cfg), ONLINE, retained = true))
        if (cfg.discovery) {
            MqttDiscovery.messages(cfg).forEach(::publishAcked)
        }
        publishAcked(MqttMessage(MqttTopics.state(cfg), state, retained = true))
    }

    /** Runs [block] on the open connection; any I/O error ends the connection. */
    private fun guarded(block: () -> Unit): SendOutcome =
        try {
            block()
            SendOutcome.Delivered
        } catch (e: IOException) {
            dropLink()
            SendOutcome.Failed(classifyFailure(e))
        }

    /** PUBLISH at QoS 1 and wait for the PUBACK of the same packet id. */
    private fun publishAcked(message: MqttMessage) {
        val l = link ?: throw IOException("not connected")
        packetId = packetId % MAX_PACKET_ID + 1
        val id = packetId
        l.setReadTimeout(ackTimeout.inWholeMilliseconds.toInt())
        l.output.write(MqttPackets.publish(message, id))
        l.output.flush()
        repeat(MAX_PACKETS_PER_WAIT) {
            val ack = MqttPackets.read(l.input)
            if (isPubackOf(ack, id)) {
                lastIoMs = clock.elapsedMs()
                return
            }
        }
        throw MqttProtocolException("no PUBACK")
    }

    private fun isPubackOf(ack: MqttPacket, id: Int) =
        ack.type == MqttPackets.PUBACK && ack.body.size == 2 && ackedId(ack) == id

    private fun ackedId(ack: MqttPacket) =
        ((ack.body[0].toInt() and 0xFF) shl 8) or (ack.body[1].toInt() and 0xFF)

    private fun sendDisconnect() {
        val l = link ?: return
        l.output.write(MqttPackets.disconnect())
        l.output.flush()
    }

    private fun dropLink() {
        runCatching { link?.close() }
        link = null
    }

    companion object {
        const val ONLINE = "online"
        const val OFFLINE = "offline"
        const val IDLE = "idle"
        private const val MIN_RECONNECT_MS = 60_000L
        private const val PING_AFTER_MS = 30_000L
        private const val MAX_PACKET_ID = 65_535
        private const val MAX_PACKETS_PER_WAIT = 8
        private val NOT_REACHABLE = SendOutcome.Failed(FailureReason.NotReachable)
    }
}
