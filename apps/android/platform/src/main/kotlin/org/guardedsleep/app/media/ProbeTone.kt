package org.guardedsleep.app.media

import java.nio.ByteBuffer
import kotlin.math.PI
import kotlin.math.sin
import kotlin.math.sqrt
import uniffi.guardedsleep_core.LinkAction

/**
 * The probe tone of a test alert (`multi-parent-pairings`, design 4.1): a sine written into the
 * captured PCM, never to a speaker, so the asking parent hears that the audio path works. Its
 * frequency, length and level come from the core's `ProbeTone` action; the length is counted in
 * frames, so no clock is involved. It is no debug feature: release builds render it too.
 */
class ProbeTone {
    private var step = 0.0
    private var amplitude = 0.0
    private var phase = 0.0
    private var framesLeft = 0L
    private var rate = 0
    private var hz = 0
    private var ms = 0L
    private var rmsLevel = 0.0

    /** Arms the tone; it starts with the next buffer. */
    @Synchronized
    fun start(tone: LinkAction.ProbeTone) {
        hz = tone.hz.toInt()
        ms = tone.ms.toLong()
        rmsLevel = tone.rms.coerceIn(0.0, 1.0)
        rate = 0
        framesLeft = Long.MAX_VALUE
    }

    /** Adds the tone to [buffer] in place; call it after the level was measured. */
    @Synchronized
    fun mix(buffer: ByteBuffer, format: PcmFormat) {
        if (framesLeft <= 0 || format.rate <= 0) return
        if (rate != format.rate) {
            // First buffer after start: the sample rate is known only now.
            rate = format.rate
            framesLeft = ms * rate / 1000
            step = 2 * PI * hz / rate
            // A sine of amplitude A has RMS A / sqrt(2).
            amplitude = rmsLevel * sqrt(2.0) * Short.MAX_VALUE
            phase = 0.0
        }
        Pcm.mixInPlace(buffer, format.channels) {
            if (framesLeft <= 0) {
                0
            } else {
                framesLeft--
                phase += step
                (amplitude * sin(phase)).toInt()
            }
        }
    }
}
