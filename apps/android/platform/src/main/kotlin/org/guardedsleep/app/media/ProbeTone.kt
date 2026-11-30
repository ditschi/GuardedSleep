package org.guardedsleep.app.media

import java.nio.ByteBuffer
import kotlin.math.PI
import kotlin.math.sin

/**
 * Probe tone for the test alert (ADR-018 "Test alert"): mixed into the outgoing microphone buffer
 * only. The baby never plays it, and the core's level measurement is taken before mixing.
 */
class ProbeTone(private val freqHz: Double = 1000.0, private val amplitude: Double = 0.4) {
    private var remaining = 0L
    private var phase = 0.0
    private var queuedMs = 0L

    @Synchronized
    fun request(durationMs: Long) {
        queuedMs = durationMs
    }

    @Synchronized
    fun mix(buffer: ByteBuffer, channels: Int, sampleRate: Int) {
        if (queuedMs > 0) {
            remaining = queuedMs * sampleRate / 1000
            queuedMs = 0
        }
        if (remaining <= 0) return
        val step = 2 * PI * freqHz / sampleRate
        Pcm.mixInPlace(buffer, channels) {
            if (remaining <= 0) {
                0
            } else {
                remaining--
                phase += step
                (sin(phase) * amplitude * Short.MAX_VALUE).toInt()
            }
        }
    }
}
