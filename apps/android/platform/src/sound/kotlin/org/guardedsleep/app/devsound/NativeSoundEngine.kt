package org.guardedsleep.app.devsound

import android.content.Context
import android.os.Debug
import org.guardedsleep.app.link.ElapsedMs
import uniffi.guardedsleep_sound.LabelScore
import uniffi.guardedsleep_sound.Scores
import uniffi.guardedsleep_sound.SoundCollector
import uniffi.guardedsleep_sound.SoundModelKind
import uniffi.guardedsleep_sound.SoundScorer
import uniffi.guardedsleep_sound.resamplePcm

/**
 * The Rust sound engine over UniFFI (`guardedsleep-sound-ffi`). This file is compiled only into
 * debug builds made with `GS_SOUND=1` (platform/build.gradle.kts), next to the generated bindings;
 * [SoundEngineLoader] finds it by name. The model comes from the app assets that
 * `scripts/sound-model.sh` fetched (`sound/model.onnx`, `labels.csv`, `model-kind.txt`, and a
 * `head.json` only if a head ever wins).
 */
class NativeSoundEngine(context: Context) : SoundEngine {
    private val collector = SoundCollector(DEFAULT_THRESHOLD, DEFAULT_HOLD_MS)
    private val scorer: SoundScorer

    init {
        val assets = context.assets
        fun read(name: String) = assets.open("${SoundEngineLoader.ASSET_DIR}/$name").readBytes()
        val kind =
            if (String(read("model-kind.txt")).trim() == "ced") SoundModelKind.CED
            else SoundModelKind.YAMNET
        val head =
            if (assets.list(SoundEngineLoader.ASSET_DIR).orEmpty().contains("head.json"))
                String(read("head.json"))
            else null
        scorer =
            SoundScorer(read(SoundEngineLoader.MODEL_ASSET), String(read("labels.csv")), kind, head)
    }

    override fun setParams(gate: GateParams) =
        collector.setParams(gate.threshold, gate.holdMs.toULong())

    override fun pause(paused: Boolean, at: ElapsedMs) = collector.pause(paused, at.value.toULong())

    override fun sample(at: ElapsedMs, rms: Double): SoundPeriod? =
        collector.sample(at.value.toULong(), rms)?.let {
            SoundPeriod(
                start = ElapsedMs(it.startMs.toLong()),
                end = ElapsedMs(it.endMs.toLong()),
                peakRms = it.peakRms,
                segmentIndex = it.index.toInt(),
            )
        }

    override fun toSnippetRate(pcm: ShortArray, fromHz: Int): ShortArray =
        resamplePcm(pcm.asList(), fromHz.toUInt(), SNIPPET_HZ.toUInt()).toShortArray()

    override fun score(pcm: ShortArray, len: Int): SoundResult =
        scorer.score(pcm.asList().subList(0, len)).toResult()

    override fun close() {
        collector.destroy()
        scorer.destroy()
    }

    private fun Scores.toResult() =
        SoundResult(
            topClasses = top10.map { ScoredClass(it.label, it.score.toDouble()) },
            groupScores = groups.asMap(),
            headGroupScores = headGroups?.asMap(),
            inferenceMs = inferenceMs.toLong(),
            memoryKb = Debug.getNativeHeapAllocatedSize() / BYTES_PER_KB,
            modelId = modelId,
            modelVersion = modelVersion,
        )

    private fun List<LabelScore>.asMap(): Map<String, Double> = associate {
        it.label to it.score.toDouble()
    }

    private companion object {
        // Replaced by the baby run's gate before the first sample (DevSound.onNoiseSettings).
        const val DEFAULT_THRESHOLD = 0.1
        const val DEFAULT_HOLD_MS = 5_000UL
        const val BYTES_PER_KB = 1024L
        const val SNIPPET_HZ = 32_000
    }
}
