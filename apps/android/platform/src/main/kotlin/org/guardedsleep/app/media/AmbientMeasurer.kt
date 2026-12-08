package org.guardedsleep.app.media

import java.util.concurrent.atomic.AtomicBoolean
import kotlin.math.sqrt

// aihealth: disable=primitive_obsession -- audio frames are sample counts, milliseconds and RMS
// values; the measurer works on those primitives by nature

/** One open microphone for one measurement. Closed by the measurer in every case. */
interface AmbientCapture : AutoCloseable {
    /** Starts recording; false when the recorder is not initialised or not recording. */
    fun start(): Boolean

    /** Reads one frame into [buf]; the count read, or 0 or less on an error. */
    fun read(buf: ShortArray): Int
}

/** Opens a capture (`UNPROCESSED` first, then `MIC`); null when none can be opened. */
fun interface AmbientCaptureFactory {
    fun open(): AmbientCapture?

    /** Whether the microphone permission is held now; the core hears it as "allowed". */
    fun permitted(): Boolean = true

    /**
     * Whether the phone is in a call or a communication session; nothing is measured then, and
     * nothing is requested from or changed in the audio stack (`parent-alerts`).
     */
    fun inCall(): Boolean = false
}

/** What one request gave. [Dropped] and [Refused] mean the request was not even started. */
sealed interface AmbientResult {
    class Frames(val values: DoubleArray) : AmbientResult {
        // Neither the values nor their count may reach a log or a message.
        override fun toString(): String = "Frames"
    }

    data object Unavailable : AmbientResult

    data object Dropped : AmbientResult

    data object Refused : AmbientResult
}

/**
 * Measures the room for the start volume of an alert (`adapt-alert-volume-to-surroundings`). It
 * holds ten values for the length of one call and nothing else: no field keeps a frame, a level or
 * a buffer; it logs nothing and writes no file. Limits, each tested:
 * - only while an alert is in flight ([alertInFlight]), never for a request out of the blue;
 * - one measurement at a time, a second request is dropped;
 * - a fixed window of [FRAMES] frames of 100 ms, whatever the core asks for;
 * - the output route is the phone speaker ([routeIsSpeaker]) and no call is going on, both checked
 *   before any capture opens.
 *
 * Blocking: the caller runs it off the core thread.
 */
class AmbientMeasurer(
    private val captures: AmbientCaptureFactory,
    private val routeIsSpeaker: () -> Boolean,
    private val alertInFlight: () -> Boolean,
) {
    private val busy = AtomicBoolean(false)

    /** [windowMs] is the core's wish and is ignored: the window is fixed. */
    @Suppress("UNUSED_PARAMETER")
    fun measure(windowMs: Long): AmbientResult {
        if (!alertInFlight()) return AmbientResult.Refused
        if (!busy.compareAndSet(false, true)) return AmbientResult.Dropped
        try {
            if (!routeIsSpeaker() || captures.inCall()) return AmbientResult.Unavailable
            return capture()
        } finally {
            busy.set(false)
        }
    }

    private fun capture(): AmbientResult {
        val cap = captures.open() ?: return AmbientResult.Unavailable
        return try {
            if (!cap.start()) AmbientResult.Unavailable else readFrames(cap)
        } catch (_: Exception) {
            AmbientResult.Unavailable
        } finally {
            runCatching { cap.close() }
        }
    }

    private fun readFrames(cap: AmbientCapture): AmbientResult {
        val buf = ShortArray(FRAME_SAMPLES)
        val values = DoubleArray(FRAMES)
        for (i in 0 until FRAMES) {
            if (cap.read(buf) < FRAME_SAMPLES) return AmbientResult.Unavailable
            values[i] = rms(buf)
            // The audio of the frame is gone before the next one is read.
            buf.fill(0)
        }
        return AmbientResult.Frames(values)
    }

    private fun rms(buf: ShortArray): Double {
        var sum = 0.0
        for (s in buf) {
            val v = s / FULL_SCALE
            sum += v * v
        }
        return sqrt(sum / buf.size)
    }

    internal companion object {
        const val SAMPLE_RATE = 16_000
        const val FRAMES = 10
        const val FRAME_SAMPLES = SAMPLE_RATE / 10
        private const val FULL_SCALE = 32768.0
    }
}
