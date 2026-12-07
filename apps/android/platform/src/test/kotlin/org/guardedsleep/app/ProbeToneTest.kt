package org.guardedsleep.app

import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.abs
import org.guardedsleep.app.media.CaptureTap
import org.guardedsleep.app.media.Pcm
import org.guardedsleep.app.media.PcmFormat
import org.guardedsleep.app.media.RmsWindow
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.guardedsleep_core.LinkAction

class ProbeToneTest {
    private val format = PcmFormat(1, 48_000)
    private val tone = LinkAction.ProbeTone(hz = 1000u, ms = 3000uL, rms = 0.25)

    private fun silence(frames: Int): ByteBuffer =
        ByteBuffer.allocate(frames * 2).order(ByteOrder.LITTLE_ENDIAN)

    private fun feed(tap: CaptureTap, buffers: Int): List<ByteBuffer> =
        List(buffers) { silence(480).also { tap.onBuffer(it, format, 960, 0L) } }

    private fun rms(buffers: List<ByteBuffer>): Double {
        val sums = buffers.map { Pcm.sumSquares(it) }
        return Math.sqrt(sums.sumOf { it.first } / sums.sumOf { it.second })
    }

    // spec: parent-alerts/test-before-going-to-bed
    @Test
    fun theToneLastsTheGivenMillisecondsAtTheGivenLevelAndThenStops() {
        val tap = CaptureTap(RmsWindow())
        tap.startProbeTone(tone)
        // 10 ms buffers: 300 carry the 3 s tone, the rest stay silent.
        val out = feed(tap, 320)
        assertEquals(0.25, rms(out.take(300)), 0.01)
        assertEquals(0.0, rms(out.drop(300)), 0.0)
    }

    // spec: parent-alerts/test-does-not-count-as-noise
    @Test
    fun theLevelTheCoreHearsLeavesTheToneOut() {
        val window = RmsWindow()
        val tap = CaptureTap(window)
        tap.startProbeTone(tone)
        feed(tap, 50)
        // The capture is silent, so the measured level stays zero although the tone is mixed in.
        assertEquals(0.0, window.drain() ?: Double.NaN, 0.0)
    }

    @Test
    fun noToneIsMixedBeforeItIsStarted() {
        val tap = CaptureTap(RmsWindow())
        val out = feed(tap, 5)
        assertEquals(
            0,
            out.count { b -> (0 until 480).any { abs(b.getShort(it * 2).toInt()) > 0 } },
        )
    }
}
