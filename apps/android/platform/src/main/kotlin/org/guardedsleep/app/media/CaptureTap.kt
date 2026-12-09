package org.guardedsleep.app.media

import java.nio.ByteBuffer
import java.util.concurrent.atomic.AtomicLong
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.platform.BuildConfig
import uniffi.guardedsleep_core.LinkAction

/** Channel count and sample rate of a captured PCM buffer. */
data class PcmFormat(val channels: Int, val rate: Int)

/**
 * The microphone PCM that is about to be encoded: (a) mixes the debug cry injection, (b) measures
 * the level for the core, (c) mixes the probe tone of a test alert after that measurement, so the
 * tone never reaches the noise gate, and notifies a dev-only sink. Vendor-free so it is
 * unit-testable; the engine adapts its audio-buffer callback to it.
 */
class CaptureTap(
    private val micWindow: RmsWindow,
    sink: PcmSink? = null,
    private val probeTone: ProbeTone = ProbeTone(),
) {
    /**
     * A pure observer of the measured PCM (dev builds only): it never changes the buffer, and the
     * first throwable it raises switches it off, so it cannot reach the alert or media path.
     */
    @Volatile private var sink: PcmSink? = sink

    /** True while a sink is attached and has not failed. */
    val sinkActive: Boolean
        get() = sink != null

    private val buffers = AtomicLong()

    /**
     * Buffers seen so far: the gate's proof that capture runs while the sender is idle. A buffer
     * comes from either source, libwebrtc's record callback or the own gate recorder that covers
     * the time that record is off (`GateCaptureHandover`).
     */
    val buffersSeen: Long
        get() = buffers.get()

    /** The real microphone's level since the last call, without the probe tone. */
    fun drainRms(): Double? = micWindow.drain()

    /** Starts the probe tone of a test alert with the core's values. */
    fun startProbeTone(tone: LinkAction.ProbeTone) = probeTone.start(tone)

    /**
     * Returns [captureTimeNs] unchanged: libwebrtc replaces its capture timestamp with the result.
     */
    fun onBuffer(
        buffer: ByteBuffer,
        format: PcmFormat,
        bytesRead: Int,
        captureTimeNs: Long,
    ): Long {
        // The valid PCM is [0, bytesRead); the helpers read position..limit of a view.
        val count = buffers.incrementAndGet()
        // Gate evidence (debug only): the record callback keeps running while the link is quiet.
        if (BuildConfig.DEBUG && count % LOG_EVERY == 0L) PocLog.event("mic_buffers", "n" to count)
        val pcm: ByteBuffer = buffer.duplicate().clear().limit(bytesRead) as ByteBuffer
        InjectedAudio.mix(pcm, format.channels)
        val (sum, n) = Pcm.sumSquares(pcm)
        micWindow.add(sum, n)
        probeTone.mix(pcm, format)
        notifySink(pcm, format)
        return captureTimeNs
    }

    private companion object {
        /** 100 buffers a second: one `mic_buffers` line every 5 s. */
        const val LOG_EVERY = 500L
    }

    private fun notifySink(pcm: ByteBuffer, format: PcmFormat) {
        val s = sink ?: return
        try {
            s.onPcm(pcm, format.channels, format.rate)
        } catch (_: Throwable) {
            sink = null
        }
    }
}

/**
 * Receives each captured buffer after measuring. Called on the audio thread: no allocation, lock or
 * I/O; the implementation reads through its own duplicate.
 */
fun interface PcmSink {
    fun onPcm(pcm: ByteBuffer, channels: Int, rate: Int)
}
