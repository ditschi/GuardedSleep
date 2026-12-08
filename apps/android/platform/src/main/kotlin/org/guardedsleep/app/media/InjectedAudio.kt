package org.guardedsleep.app.media

import java.nio.ByteBuffer
import kotlin.math.sqrt
import org.guardedsleep.app.config.DebugOptions
import org.guardedsleep.app.platform.BuildConfig

/**
 * Debug-only synthetic "cry" (gate scripts). The emulator microphone is silent, so the debug
 * `INJECT_AUDIO` broadcast adds noise of a given RMS to the real record buffer, which exercises the
 * normal AudioRecord → core path. Release builds never call [inject].
 */
object InjectedAudio {
    @Volatile private var rms = 0.0
    @Volatile private var untilMs = 0L
    private val random = java.util.Random(7)

    fun inject(level: Double, durationMs: Long, nowMs: Long = System.currentTimeMillis()) {
        rms = level.coerceIn(0.0, 1.0)
        untilMs = nowMs + durationMs
    }

    fun active(nowMs: Long = System.currentTimeMillis()): Boolean =
        BuildConfig.DEBUG && nowMs < untilMs

    /**
     * The injected level while active, for a fallback when the record callback is not running. The
     * gate turns the fallback off (`inject_fallback false`) so a stopped capture cannot hide.
     */
    fun level(nowMs: Long = System.currentTimeMillis()): Double? =
        if (DebugOptions.injectFallback && active(nowMs)) rms else null

    fun mix(buffer: ByteBuffer, channels: Int) {
        if (!active()) return
        // Uniform noise in [-a, a] has RMS a / sqrt(3).
        val a = rms * sqrt(3.0) * Short.MAX_VALUE
        synchronized(random) {
            Pcm.mixInPlace(buffer, channels) { ((random.nextDouble() * 2 - 1) * a).toInt() }
        }
    }
}
