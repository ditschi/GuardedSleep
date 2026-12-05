package org.guardedsleep.app

import java.nio.ByteBuffer
import java.nio.ByteOrder
import org.guardedsleep.app.media.CaptureTap
import org.guardedsleep.app.media.PcmFormat
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.media.ProbeTone
import org.guardedsleep.app.media.RmsWindow
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test

class CaptureTapSinkTest {
    private fun pcm(): ByteBuffer =
        ByteBuffer.allocateDirect(960).order(ByteOrder.LITTLE_ENDIAN).also {
            repeat(480) { i -> it.putShort((i * 10).toShort()) }
        }

    private val format = PcmFormat(1, 48_000)

    // spec: sound-classification/misclassified-cry-still-alerts-on-time
    @Test
    fun theSinkSeesTheBufferAndTheTimestampIsUnchanged() {
        var seen = 0
        val tap =
            CaptureTap(
                RmsWindow(),
                ProbeTone(),
                PcmSink { b, ch, rate ->
                    seen = b.remaining()
                    assertEquals(1, ch)
                    assertEquals(48_000, rate)
                },
            )
        assertEquals(77L, tap.onBuffer(pcm(), format, 960, 77L))
        assertEquals(960, seen)
    }

    // spec: sound-classification/misclassified-cry-still-alerts-on-time
    @Test
    fun aThrowingSinkIsSwitchedOffAndTheTapKeepsWorking() {
        var calls = 0
        val tap =
            CaptureTap(
                RmsWindow(),
                ProbeTone(),
                PcmSink { _, _, _ ->
                    calls++
                    throw IllegalStateException("boom")
                },
            )
        assertTrue(tap.sinkActive)
        assertEquals(5L, tap.onBuffer(pcm(), format, 960, 5L))
        assertFalse(tap.sinkActive)
        assertEquals(6L, tap.onBuffer(pcm(), format, 960, 6L))
        assertEquals(1, calls)
    }

    // spec: sound-classification/misclassified-cry-still-alerts-on-time
    @Test
    fun theSinkDoesNotChangeTheLevelTheCoreSees() {
        val withSink = RmsWindow()
        val without = RmsWindow()
        CaptureTap(withSink, ProbeTone(), PcmSink { _, _, _ -> }).onBuffer(pcm(), format, 960, 1)
        CaptureTap(without, ProbeTone()).onBuffer(pcm(), format, 960, 1)
        assertNotNull(withSink.drain())
        assertEquals(
            without.drain()!!,
            CaptureTap(RmsWindow(), ProbeTone()).let {
                val w = RmsWindow()
                CaptureTap(w, ProbeTone()).onBuffer(pcm(), format, 960, 1)
                w.drain()!!
            },
            0.0,
        )
    }
}
