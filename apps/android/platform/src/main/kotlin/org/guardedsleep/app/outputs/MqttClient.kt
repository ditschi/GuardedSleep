// RED STAGE STUBS (add-local-alert-outputs 6.1): the real codec and client come with 6.2. Every
// function below compiles and does nothing, so the tests fail by assertion.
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
    override fun toString() = "MqttConfig(${endpoint.tls}, prefix=$prefix, discovery=$discovery)"
}

data class MqttMessage(val topic: String, val payload: String, val retained: Boolean)

/** One open connection to a broker: the byte streams of a (TLS) socket. */
interface MqttLink : Closeable {
    val input: InputStream
    val output: OutputStream

    fun setReadTimeout(ms: Int)
}

/** Opens a connection to the broker; production uses the guarded factory (`GuardedMqttTransport`). */
fun interface MqttTransport {
    @Throws(IOException::class) fun open(endpoint: MqttEndpoint): MqttLink
}

/** One MQTT control packet: [type] is the high nibble, [flags] the low nibble of byte 1. */
class MqttPacket(val type: Int, val flags: Int, val body: ByteArray)

/** The peer sent something the bounded parser refuses. */
class MqttProtocolException(message: String) : IOException(message)

/** The bounded MQTT 3.1.1 packet reader (design D4: remaining length at most 4 bytes, 4 KiB). */
object MqttPackets {
    const val MAX_PACKET_BYTES = 4096

    fun read(input: InputStream): MqttPacket = MqttPacket(0, 0, ByteArray(0))
}

object MqttTopics {
    const val DEFAULT_PREFIX = "guardedsleep"

    /** No `+`, `#`, NUL or leading `$`, at most 64 characters, not `homeassistant` (design D4). */
    fun isValidPrefix(prefix: String): Boolean = true
}

/** The Home Assistant discovery documents of one config (retained, QoS 1). */
object MqttDiscovery {
    fun messages(config: MqttConfig): List<MqttMessage> = emptyList()
}

/**
 * The publish-only MQTT 3.1.1 client (design D4): persistent connection with a retained last will,
 * QoS 1 events, retained state, availability and discovery. Reconnects at most once a minute.
 */
class MqttClient(
    private val transport: MqttTransport,
    private val clock: Clock,
    private val ackTimeout: Duration = 5.seconds,
) {
    /** CONNECT, then retained availability `online`, discovery (if on) and state `idle`. */
    fun connect(config: MqttConfig): SendOutcome = SendOutcome.Failed(FailureReason.NotReachable)

    /** One event at QoS 1, not retained; delivered when its PUBACK (same packet id) arrived. */
    fun publishEvent(body: String): SendOutcome = SendOutcome.Failed(FailureReason.NotReachable)

    /** The retained state: idle, alert, paused or connection_alarm. */
    fun publishState(state: String): SendOutcome = SendOutcome.Failed(FailureReason.NotReachable)

    /**
     * Another config (or null: output off): the old retained state, availability and discovery
     * messages are cleared first, then the connection ends and the new one starts.
     */
    fun reconfigure(config: MqttConfig?): SendOutcome =
        SendOutcome.Failed(FailureReason.NotReachable)

    /** A clean DISCONNECT (the broker drops the last will). */
    fun close() = Unit
}

/** The production transport: sockets from the guarded factory, the D7 trust per destination. */
class GuardedMqttTransport(
    private val connections: org.guardedsleep.app.net.GuardedConnections,
    private val dns: okhttp3.Dns,
    private val confirmedHosts: () -> Set<String>,
    /** The pinned leaf SHA-256 (lower-case hex) of a destination key `mqtts://host:port`. */
    private val pinFor: (String) -> String? = { null },
) : MqttTransport {
    override fun open(endpoint: MqttEndpoint): MqttLink = throw IOException("not implemented")
}
