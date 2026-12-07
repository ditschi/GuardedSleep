package org.guardedsleep.app.outputs

import java.io.ByteArrayInputStream
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.fail
import org.junit.Test

/** The bounded MQTT packet reader (design D4): hostile input never allocates or loops. */
class MqttPacketsTest {
    private fun bytes(vararg b: Int) = ByteArray(b.size) { b[it].toByte() }

    @Test
    fun aConnackIsParsedIntoTypeFlagsAndBody() {
        val packet = MqttPackets.read(ByteArrayInputStream(bytes(0x20, 0x02, 0x00, 0x00)))

        assertEquals(2, packet.type)
        assertEquals(0, packet.flags)
        assertArrayEquals(bytes(0x00, 0x00), packet.body)
    }

    @Test
    fun aMultiByteRemainingLengthIsRead() {
        val body = ByteArray(300) { 7 }
        val stream = ByteArrayInputStream(bytes(0x30, 0xAC, 0x02) + body)

        val packet = MqttPackets.read(stream)

        assertEquals(3, packet.type)
        assertEquals(300, packet.body.size)
    }

    // spec: alert-outputs/topics-and-discovery
    @Test
    fun aRemainingLengthOfFiveBytesIsRefusedWithoutReadingMore() {
        val stream =
            ByteArrayInputStream(bytes(0x30, 0x80, 0x80, 0x80, 0x80, 0x01) + ByteArray(100))

        expectRefused(stream)

        assertEquals("only the length bytes were consumed", 100, stream.available())
    }

    @Test
    fun aPacketAbove4KiBIsRefusedBeforeItsBodyIsRead() {
        // remaining length 4097 = 0x81 0x20
        val stream = ByteArrayInputStream(bytes(0x30, 0x81, 0x20) + ByteArray(5000))

        expectRefused(stream)

        assertEquals("the body was not read", 5000, stream.available())
    }

    @Test
    fun aTruncatedPacketIsRefused() {
        expectRefused(ByteArrayInputStream(bytes(0x30, 0x0A, 0x00, 0x01)))
        expectRefused(ByteArrayInputStream(bytes()))
    }

    private fun expectRefused(stream: ByteArrayInputStream) {
        try {
            MqttPackets.read(stream)
            fail("the packet was accepted")
        } catch (_: MqttProtocolException) {}
    }
}
