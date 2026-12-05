package org.guardedsleep.app.media

import kotlin.math.PI
import kotlin.math.sin
import uniffi.guardedsleep_core.ToneSegment

/**
 * Synthesizes the tone recipes of the core (`alarm_tone`): sine partials with a short fade in and
 * out so a tone never clicks. A segment without partials is silence.
 */
object PcmSynth {
    /** Renders [segments] one after another into 16-bit mono samples. */
    fun render(segments: List<ToneSegment>, sampleRate: Int): ShortArray =
        segments.map { segment(it, sampleRate) }.fold(ShortArray(0)) { all, part -> all + part }

    /** The same samples as [render], scaled by [gain] (0..1); used by the quiet preview. */
    fun render(segments: List<ToneSegment>, sampleRate: Int, gain: Double): ShortArray =
        render(segments, sampleRate).also { samples ->
            for (i in samples.indices) samples[i] = (samples[i] * gain).toInt().toShort()
        }

    private fun segment(seg: ToneSegment, sampleRate: Int): ShortArray {
        val n = sampleRate * seg.ms.toInt() / 1000
        if (seg.partials.isEmpty()) return ShortArray(n)
        val fade = (sampleRate * seg.fadeMs.toInt() / 1000).coerceAtLeast(1)
        return ShortArray(n) { i ->
            val env =
                minOf(1.0, i / fade.toDouble(), (n - 1 - i) / fade.toDouble()).coerceAtLeast(0.0)
            var sum = 0.0
            for (p in seg.partials) sum += sin(2 * PI * p.freqHz * i / sampleRate) * p.amplitude
            (sum * env * Short.MAX_VALUE).toInt().coerceIn(-32768, 32767).toShort()
        }
    }

    /**
     * The warning tone: [segments] repeated with a short gap while a whole repeat fits, then silence,
     * so the samples last exactly [WARNING_TONE_MS] (`parent-alerts` "Alert sequence").
     */
    fun renderWarning(segments: List<ToneSegment>, sampleRate: Int): ShortArray {
        val total = sampleRate * WARNING_TONE_MS / 1000
        val one = render(segments, sampleRate) + ShortArray(sampleRate * REPEAT_GAP_MS / 1000)
        val out = ShortArray(total)
        if (one.isEmpty()) return out
        var at = 0
        while (at + one.size - REPEAT_GAP_MS * sampleRate / 1000 <= total) {
            one.copyInto(out, at, 0, minOf(one.size, total - at))
            at += one.size
        }
        return out
    }

    /** The core's `ALERT_TONE_MS`: the child's audio starts right after it. */
    const val WARNING_TONE_MS = 2_000

    private const val REPEAT_GAP_MS = 150
}
