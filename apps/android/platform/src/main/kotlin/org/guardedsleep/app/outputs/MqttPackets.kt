package org.guardedsleep.app.outputs

import java.io.ByteArrayOutputStream
import java.io.IOException
import java.io.InputStream

/** One MQTT control packet: [type] is the high nibble, [flags] the low nibble of byte 1. */
class MqttPacket(val type: Int, val flags: Int, val body: ByteArray)

/** What CONNECT carries: the client id, the optional credentials and the last will. */
class MqttLogin(
    val clientId: String,
    val user: String?,
    val password: String?,
    val will: MqttMessage,
)

/** The peer sent something the bounded parser refuses. */
class MqttProtocolException(message: String) : IOException(message)

/**
 * The MQTT 3.1.1 packets this client sends and the bounded reader for what it receives (design D4):
 * remaining length at most 4 bytes and 4 KiB, so a hostile broker can neither allocate nor loop.
 * Everything it reads is untrusted.
 */
object MqttPackets {
    const val MAX_PACKET_BYTES = 4096
    const val CONNACK = 2
    const val PUBACK = 4
    const val PINGRESP = 13

    private const val CONNECT_FIRST = 0x10
    private const val PUBLISH_FIRST = 0x30
    private const val QOS1 = 0x02
    private const val RETAIN = 0x01
    private const val PINGREQ_FIRST = 0xC0
    private const val DISCONNECT_FIRST = 0xE0
    private const val USER = 0x80
    private const val PASSWORD = 0x40
    private const val WILL_RETAIN = 0x20
    private const val WILL_QOS1 = 0x08
    private const val WILL = 0x04
    private const val CLEAN_SESSION = 0x02
    private const val MAX_LENGTH_BYTES = 4
    private const val CONTINUATION = 0x80
    private const val LENGTH_BITS = 7
    private const val PROTOCOL_LEVEL = 4
    private const val BYTE_MASK = 0xFF

    /** The keep-alive the CONNECT asks for; the broker drops the client after 1.5 times it. */
    const val KEEP_ALIVE_S = 60

    fun read(input: InputStream): MqttPacket {
        val first = input.read()
        if (first < 0) throw MqttProtocolException("closed")
        val length = readLength(input)
        if (length > MAX_PACKET_BYTES) throw MqttProtocolException("packet too large")
        // InputStream.readNBytes needs API 33, minSdk is 26: read exactly `length` bytes by hand.
        val body = ByteArray(length)
        var done = 0
        while (done < length) {
            val n = input.read(body, done, length - done)
            if (n < 0) throw MqttProtocolException("truncated")
            done += n
        }
        return MqttPacket(first shr 4, first and 0x0F, body)
    }

    private fun readLength(input: InputStream): Int {
        var length = 0
        var count = 0
        do {
            val b = input.read()
            if (b < 0) throw MqttProtocolException("closed in length")
            if (++count > MAX_LENGTH_BYTES) throw MqttProtocolException("length too long")
            length = length or ((b and 0x7F) shl (LENGTH_BITS * (count - 1)))
        } while (b and CONTINUATION != 0)
        return length
    }

    /** CONNECT: clean session, the retained QoS 1 last will of [login]. */
    fun connect(login: MqttLogin): ByteArray {
        var flags = WILL or WILL_QOS1 or WILL_RETAIN or CLEAN_SESSION
        if (login.user != null) flags = flags or USER
        if (login.password != null) flags = flags or PASSWORD
        val body = ByteArrayOutputStream()
        body.string("MQTT")
        body.write(PROTOCOL_LEVEL)
        body.write(flags)
        body.u16(KEEP_ALIVE_S)
        body.string(login.clientId)
        body.string(login.will.topic)
        body.string(login.will.payload)
        login.user?.let { body.string(it) }
        login.password?.let { body.string(it) }
        return packet(CONNECT_FIRST, body.toByteArray())
    }

    /** PUBLISH at QoS 1 with [packetId]; an empty payload that is retained clears the topic. */
    fun publish(message: MqttMessage, packetId: Int): ByteArray {
        val body = ByteArrayOutputStream()
        body.string(message.topic)
        body.u16(packetId)
        body.write(message.payload.toByteArray(Charsets.UTF_8))
        val retain = if (message.retained) RETAIN else 0
        return packet(PUBLISH_FIRST or QOS1 or retain, body.toByteArray())
    }

    fun pingRequest(): ByteArray = packet(PINGREQ_FIRST, ByteArray(0))

    fun disconnect(): ByteArray = packet(DISCONNECT_FIRST, ByteArray(0))

    private fun packet(first: Int, body: ByteArray): ByteArray {
        val out = ByteArrayOutputStream()
        out.write(first)
        var rest = body.size
        do {
            var b = rest and 0x7F
            rest = rest shr LENGTH_BITS
            if (rest > 0) b = b or CONTINUATION
            out.write(b)
        } while (rest > 0)
        out.write(body)
        return out.toByteArray()
    }

    private fun ByteArrayOutputStream.u16(v: Int) {
        write((v shr 8) and BYTE_MASK)
        write(v and BYTE_MASK)
    }

    private fun ByteArrayOutputStream.string(s: String) {
        val bytes = s.toByteArray(Charsets.UTF_8)
        u16(bytes.size)
        write(bytes)
    }
}
