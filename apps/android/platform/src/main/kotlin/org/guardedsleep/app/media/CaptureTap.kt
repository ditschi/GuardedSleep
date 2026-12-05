package org.guardedsleep.app.media

import java.nio.ByteBuffer

/** Channel count and sample rate of a captured PCM buffer. */
data class PcmFormat(val channels: Int, val rate: Int)

/**
 * The microphone PCM that is about to be encoded: (a) mixes the debug cry injection, (b) measures
 * the level for the core, (c) mixes the probe tone after measuring so the tone cannot trigger the
 * gate. Vendor-free so it is unit-testable; the engine adapts its audio-buffer callback to it.
 */
class CaptureTap(
    private val micWindow: RmsWindow,
    private val probe: ProbeTone,
    sink: PcmSink? = null,
) {
    /**
     * A pure observer of the measured PCM (dev builds only): it never changes the buffer, and the
     * first throwable it raises switches it off, so it cannot reach the alert or media path.
     */
    @Volatile private var sink: PcmSink? = sink

    /** True while a sink is attached and has not failed. */
    val sinkActive: Boolean
        get() = sink != null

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
        val pcm: ByteBuffer = buffer.duplicate().clear().limit(bytesRead) as ByteBuffer
        InjectedAudio.mix(pcm, format.channels)
        val (sum, n) = Pcm.sumSquares(pcm)
        micWindow.add(sum, n)
        notifySink(pcm, format)
        probe.mix(pcm, format.channels, format.rate)
        return captureTimeNs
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
 * Receives each captured buffer after measuring and before the probe tone. Called on the audio
 * thread: no allocation, lock or I/O; the implementation reads through its own duplicate.
 */
fun interface PcmSink {
    fun onPcm(pcm: ByteBuffer, channels: Int, rate: Int)
}
