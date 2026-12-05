package org.guardedsleep.app.devsound

import android.content.Context
import org.guardedsleep.app.link.ElapsedMs

/**
 * A finished segment of a loud period, as the Rust collector reports it. [start] is the snippet
 * start: for [segmentIndex] 0, 2 s before the noisy stretch that made the gate loud; for a follow-on
 * segment, the end of the previous one. [end] is the quiet edge or the 30 s cap.
 */
data class SoundPeriod(
    val start: ElapsedMs,
    val end: ElapsedMs,
    val peakRms: Double,
    val segmentIndex: Int,
) {
    /** The noisy stretch itself: without the 2 s lead-in, which only segment 0 has. */
    val stretchStart: ElapsedMs
        get() = if (segmentIndex == 0) start + LEAD_IN_MS else start

    companion object {
        const val LEAD_IN_MS = 2_000L
    }
}

data class ScoredClass(val name: String, val score: Double)

/**
 * One snippet scored: top classes, zero-shot groups, the cost of getting them and the model used.
 */
data class SoundResult(
    val topClasses: List<ScoredClass>,
    val groupScores: Map<String, Double>,
    /** Null when no classification head ships. */
    val headGroupScores: Map<String, Double>?,
    val inferenceMs: Long,
    val memoryKb: Long,
    val modelId: String,
    /** Names the exact model bytes. */
    val modelVersion: String,
)

/**
 * The only door from Kotlin to the sound engine (`spike-sound-classification`). The gate rule lives
 * once, in the Rust collector: [sample] returns finished periods and Kotlin cuts their audio from
 * its ring. The real implementation sits on the UniFFI binding of the Rust sound crate
 * (`NativeSoundEngine`, built only with `GS_SOUND=1`); JVM tests use a fake and never load a native
 * library. All calls come from one core thread except [score], which runs on the worker thread.
 */
interface SoundEngine {
    /** The gate in effect on the baby device. */
    fun setParams(gate: GateParams)

    /** Noise detection paused or resumed; the hold restarts at [at] on resume. */
    fun pause(paused: Boolean, at: ElapsedMs)

    /** One level sample; a period once it is finished. */
    fun sample(at: ElapsedMs, rms: Double): SoundPeriod?

    /**
     * Mono 16-bit [pcm] captured at [fromHz] as 32 kHz (the snippet and scorer rate) through the
     * core's low-pass resampler (D47); the output length follows the rates.
     */
    fun toSnippetRate(pcm: ShortArray, fromHz: Int): ShortArray

    /** Scores [len] mono 16-bit samples at 32 kHz. */
    fun score(pcm: ShortArray, len: Int): SoundResult

    fun close()
}

/** Finds the real engine by name, so a build without it (or without its model) simply has none. */
object SoundEngineLoader {
    /** The class the Rust-backed implementation has; absent unless built with `GS_SOUND=1` (D4). */
    const val CLASS_NAME = "org.guardedsleep.app.devsound.NativeSoundEngine"

    /** The folder of the app assets that holds `model.onnx`, `labels.csv` and `model-kind.txt`. */
    const val ASSET_DIR = "sound"
    const val MODEL_ASSET = "model.onnx"

    fun isPresent(context: Context): Boolean =
        classPresent() && context.assets.list(ASSET_DIR).orEmpty().contains(MODEL_ASSET)

    private fun classPresent(): Boolean =
        try {
            Class.forName(CLASS_NAME, false, SoundEngineLoader::class.java.classLoader)
            true
        } catch (_: Throwable) {
            false
        }

    /** Null when the class, the library or the model is missing or the model does not load. */
    fun load(context: Context): SoundEngine? =
        try {
            Class.forName(CLASS_NAME)
                .getDeclaredConstructor(Context::class.java)
                .newInstance(context) as? SoundEngine
        } catch (_: Throwable) {
            null
        }
}
