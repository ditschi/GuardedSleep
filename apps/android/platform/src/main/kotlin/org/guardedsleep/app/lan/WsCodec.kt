// aihealth: disable=primitive_obsession -- RFC 6455 opcodes, lengths and close codes are the wire's
// integers and bytes
package org.guardedsleep.app.lan

import java.io.InputStream
import java.security.MessageDigest
import java.util.Base64

/** What one read of a client frame produced. */
internal sealed interface WsRead {
    class Frame(val opcode: Int, val payload: ByteArray) : WsRead

    /** The client broke the protocol; the socket closes with [code]. */
    class Violation(val code: Int) : WsRead

    object End : WsRead
}

/**
 * The few bytes of RFC 6455 the LAN listener needs (`add-offline-lan` 2.1): the opening handshake
 * of a server and the frames of a client. Only text, ping, pong and close pass; binary and
 * continuation frames are refused, so a joiner can only speak the relay's JSON.
 */
internal object WsCodec {
    const val TEXT = 1
    const val BINARY = 2
    const val CLOSE = 8
    const val PING = 9
    const val PONG = 10

    const val MAX_HEAD = 8 * 1024
    const val MAX_PAYLOAD = 64 * 1024

    const val CLOSE_PROTOCOL = 1002
    const val CLOSE_UNSUPPORTED = 1003
    const val CLOSE_BAD_DATA = 1007
    const val CLOSE_TOO_BIG = 1009

    private const val GUID = "258EAFA5-E914-47DA-95CA-C5AB0DC85B11"
    private const val KEY_BYTES = 16
    private const val MASK_BYTES = 4
    private const val MAX_CONTROL = 125
    private const val LEN_16 = 126
    private const val LEN_64 = 127
    private const val BYTE = 0xff
    private const val FIN = 0x80
    private const val RSV = 0x70
    private const val OPCODE = 0x0f
    private const val LEN_MASK = 0x7f

    /**
     * The `Sec-WebSocket-Accept` value for [head], or null when it is not a plain WebSocket upgrade
     * (GET, `Upgrade: websocket`, a 16-byte key, version 13). A request with an `Origin` header
     * comes from a browser page and is refused: a page must never reach a LAN listener.
     */
    fun acceptFor(head: String): String? {
        val lines = head.split("\r\n")
        val headers =
            lines
                .drop(1)
                .filter { ':' in it }
                .associate {
                    it.substringBefore(':').trim().lowercase() to it.substringAfter(':').trim()
                }
        val key = headers["sec-websocket-key"]
        val upgrade = isGetUpgrade(lines.firstOrNull().orEmpty(), headers)
        if (!upgrade || key == null) return null
        return if (decodesToKey(key)) accept(key) else null
    }

    private fun isGetUpgrade(requestLine: String, headers: Map<String, String>): Boolean {
        val request = requestLine.split(' ')
        val requestOk = request.size == 3 && request[0] == "GET" && request[2] == "HTTP/1.1"
        val upgradeOk = headers["upgrade"].equals("websocket", ignoreCase = true)
        val connectionOk = headers["connection"]?.lowercase()?.contains("upgrade") == true
        val versionOk = headers["sec-websocket-version"] == "13"
        return requestOk && upgradeOk && connectionOk && versionOk && "origin" !in headers
    }

    private fun decodesToKey(key: String): Boolean = runCatching {
        Base64.getDecoder().decode(key).size == KEY_BYTES
    }
        .getOrDefault(false)

    private fun accept(key: String): String =
        Base64.getEncoder()
            .encodeToString(MessageDigest.getInstance("SHA-1").digest((key + GUID).toByteArray()))

    fun upgradeResponse(accept: String): ByteArray =
        ("HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\n" +
                "Sec-WebSocket-Accept: $accept\r\n\r\n")
            .toByteArray()

    /** One unmasked server frame. */
    fun encode(opcode: Int, payload: ByteArray): ByteArray {
        val n = payload.size
        val header =
            when {
                n < LEN_16 -> byteArrayOf((FIN or opcode).toByte(), n.toByte())
                else ->
                    byteArrayOf(
                        (FIN or opcode).toByte(),
                        LEN_16.toByte(),
                        (n shr 8).toByte(),
                        n.toByte(),
                    )
            }
        return header + payload
    }

    fun closePayload(code: Int, reason: String): ByteArray =
        byteArrayOf((code shr 8).toByte(), code.toByte()) +
            reason.toByteArray().copyOf(minOf(reason.toByteArray().size, MAX_CONTROL - 2))

    /** The next client frame; blocks on [input]. */
    fun read(input: InputStream): WsRead {
        val b0 = input.read()
        val b1 = input.read()
        if (b0 < 0 || b1 < 0) return WsRead.End
        val masked = b1 and FIN != 0
        val opcode = b0 and OPCODE
        val length = readLength(input, b1 and LEN_MASK)
        return when {
            b0 and RSV != 0 || !masked -> WsRead.Violation(CLOSE_PROTOCOL)
            length == null -> WsRead.End
            length > MAX_PAYLOAD -> WsRead.Violation(CLOSE_TOO_BIG)
            else -> readPayload(input, b0 and FIN != 0, opcode, length.toInt())
        }
    }

    private fun readLength(input: InputStream, first: Int): Long? =
        when (first) {
            LEN_16 ->
                readBytes(input, 2)?.fold(0L) { acc, b ->
                    (acc shl 8) or (b.toLong() and BYTE.toLong())
                }
            LEN_64 ->
                readBytes(input, 8)
                    ?.fold(0L) { acc, b -> (acc shl 8) or (b.toLong() and BYTE.toLong()) }
                    ?.takeIf { it >= 0 } ?: Long.MAX_VALUE
            else -> first.toLong()
        }

    /** The close code for a frame this listener refuses by its header alone, else null. */
    private fun violationOf(fin: Boolean, opcode: Int, length: Int): Int? =
        when {
            opcode >= CLOSE -> controlViolation(fin, opcode, length)
            opcode == BINARY -> CLOSE_UNSUPPORTED
            opcode == TEXT && fin -> null
            else -> CLOSE_PROTOCOL
        }

    private fun controlViolation(fin: Boolean, opcode: Int, length: Int): Int? =
        if (!fin || length > MAX_CONTROL) CLOSE_PROTOCOL
        else if (opcode > PONG) CLOSE_PROTOCOL else null

    private fun readPayload(input: InputStream, fin: Boolean, opcode: Int, length: Int): WsRead {
        val violation = violationOf(fin, opcode, length)
        if (violation != null) return WsRead.Violation(violation)
        val mask = readBytes(input, MASK_BYTES) ?: return WsRead.End
        val payload = readBytes(input, length) ?: return WsRead.End
        for (i in payload.indices) {
            payload[i] = (payload[i].toInt() xor mask[i % MASK_BYTES].toInt()).toByte()
        }
        return WsRead.Frame(opcode, payload)
    }

    private fun readBytes(input: InputStream, n: Int): ByteArray? {
        val out = ByteArray(n)
        var got = 0
        while (got < n) {
            val r = input.read(out, got, n - got)
            if (r < 0) return null
            got += r
        }
        return out
    }
}
