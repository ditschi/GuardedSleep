package org.guardedsleep.app.media

import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlin.math.sqrt

/** Little-endian PCM16 helpers; buffers are the ones libwebrtc hands to the record callback. */
object Pcm {
    const val PCM16_BYTES = 2

    /** Sum of squares of the normalized samples between position and limit. */
    fun sumSquares(buffer: ByteBuffer): Pair<Double, Int> {
        val b = buffer.duplicate().order(ByteOrder.LITTLE_ENDIAN)
        var sum = 0.0
        var n = 0
        var i = b.position()
        while (i + 1 < b.limit()) {
            val x = b.getShort(i) / 32768.0
            sum += x * x
            n++
            i += PCM16_BYTES
        }
        return sum to n
    }

    fun rms(buffer: ByteBuffer): Double {
        val (sum, n) = sumSquares(buffer)
        return if (n == 0) 0.0 else sqrt(sum / n)
    }

    fun rms(samples: ShortArray): Double {
        if (samples.isEmpty()) return 0.0
        var sum = 0.0
        for (s in samples) {
            val x = s / 32768.0
            sum += x * x
        }
        return sqrt(sum / samples.size)
    }

    /** Adds [source] to every channel of every frame (saturating). */
    inline fun mixInPlace(buffer: ByteBuffer, channels: Int, source: (frame: Int) -> Int) {
        val b = buffer.duplicate().order(ByteOrder.LITTLE_ENDIAN)
        val ch = channels.coerceAtLeast(1)
        var i = b.position()
        var frame = 0
        while (i + PCM16_BYTES * ch <= b.limit()) {
            val add = source(frame)
            for (c in 0 until ch) {
                val at = i + c * PCM16_BYTES
                b.putShort(at, (b.getShort(at) + add).coerceIn(-32768, 32767).toShort())
            }
            i += PCM16_BYTES * ch
            frame++
        }
    }
}

/** RMS over everything added since the last [drain]; written by audio threads, read at ~10 Hz. */
class RmsWindow {
    private var sum = 0.0
    private var count = 0L

    @Synchronized
    fun add(sumSquares: Double, samples: Int) {
        sum += sumSquares
        count += samples
    }

    /** Null when no audio arrived since the previous call (so the core is not fed zeros). */
    @Synchronized
    fun drain(): Double? {
        if (count == 0L) return null
        val rms = sqrt(sum / count)
        sum = 0.0
        count = 0
        return rms
    }
}
