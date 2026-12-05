package org.guardedsleep.app.devsound

/** What the noise gate did with one level sample (the core's `GateObserver`, mirrored). */
sealed interface GateEdge {
    /** The gate turned loud; the noisy stretch that made it loud began at [stretchStartMs]. */
    data class Loud(val rms: Double, val stretchStartMs: Long) : GateEdge

    data object Quiet : GateEdge

    data object None : GateEdge
}

data class ScoredClass(val name: String, val score: Double)

/** One snippet scored: top classes, zero-shot groups and the cost of getting them. */
data class SoundResult(
    val topClasses: List<ScoredClass>,
    val groupScores: Map<String, Double>,
    /** Null when no classification head ships. */
    val headGroupScores: Map<String, Double>?,
    val inferenceMs: Long,
    val memoryKb: Long,
)

/**
 * The only door from Kotlin to the sound engine (`spike-sound-classification`). The real
 * implementation sits on the UniFFI binding of the Rust sound crate and arrives with that crate;
 * JVM tests use a fake and never load a native library. All calls come from one gate thread except
 * [score], which runs on the worker thread.
 */
interface SoundEngine {
    val modelId: String
    val modelVersion: String

    /** The gate in effect on the baby device. */
    fun gateSetParams(threshold: Double, holdMs: Long)

    /**
     * The core's gate rule over a level sample, with the stretch start. The core's `GateObserver`
     * is not exposed through the binding, so the engine carries its own copy of the rule.
     */
    fun gateSample(nowMs: Long, rms: Double): GateEdge

    /** The hold restarts after noise detection was paused. */
    fun gateRestartHold(nowMs: Long)

    /** Scores [len] mono 16-bit samples at 32 kHz. */
    fun score(pcm: ShortArray, len: Int): SoundResult

    fun close()
}

/** Finds the real engine by name, so a build without it simply has none. */
object SoundEngineLoader {
    /** The class the Rust-backed implementation will have; absent until that crate lands. */
    const val CLASS_NAME = "org.guardedsleep.app.devsound.NativeSoundEngine"

    fun isPresent(): Boolean =
        try {
            Class.forName(CLASS_NAME, false, SoundEngineLoader::class.java.classLoader)
            true
        } catch (_: Throwable) {
            false
        }

    fun load(): SoundEngine? =
        try {
            Class.forName(CLASS_NAME).getDeclaredConstructor().newInstance() as? SoundEngine
        } catch (_: Throwable) {
            null
        }
}
