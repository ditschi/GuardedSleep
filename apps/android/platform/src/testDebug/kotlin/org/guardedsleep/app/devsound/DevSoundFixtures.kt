// aihealth: disable=low_cohesion -- a fake engine records each call kind separately, like the
// interface it fakes
package org.guardedsleep.app.devsound

import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import javax.crypto.spec.SecretKeySpec
import kotlin.math.roundToLong
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.FakeClock
import org.guardedsleep.app.link.ElapsedMs

/**
 * Replays scripted periods: the gate rule is the Rust collector's and is tested there, so the fake
 * only reports each scripted [SoundPeriod] at the first sample at or after its trigger instant.
 */
class FakeSoundEngine(
    private val result: SoundResult = RESULT,
    private val onScore: () -> Unit = {},
) : SoundEngine {
    var closed = false
    var scored = 0
    val scoredLens = mutableListOf<Int>()
    val params = mutableListOf<GateParams>()
    val pauses = mutableListOf<Pair<Boolean, ElapsedMs>>()
    val resampled = mutableListOf<Int>()
    private val script = ArrayDeque<Pair<ElapsedMs, SoundPeriod>>()

    fun script(trigger: ElapsedMs, period: SoundPeriod) = script.addLast(trigger to period)

    override fun setParams(gate: GateParams) {
        params += gate
    }

    override fun pause(paused: Boolean, at: ElapsedMs) {
        pauses += paused to at
    }

    override fun sample(at: ElapsedMs, rms: Double): SoundPeriod? {
        val next = script.firstOrNull() ?: return null
        if (at < next.first) return null
        return script.removeFirst().second
    }

    /** Nearest sample: the tests encode the sample index in the value; the filter is Rust's. */
    override fun toSnippetRate(pcm: ShortArray, fromHz: Int): ShortArray {
        resampled += fromHz
        val toHz = 32_000
        return ShortArray((pcm.size.toLong() * toHz / fromHz).toInt()) {
            pcm[(it.toLong() * fromHz / toHz).toInt()]
        }
    }

    override fun score(pcm: ShortArray, len: Int): SoundResult {
        scored++
        scoredLens += len
        onScore()
        return result
    }

    override fun close() {
        closed = true
    }

    companion object {
        val RESULT =
            SoundResult(
                topClasses = (1..10).map { ScoredClass("class $it", 1.0 / it) },
                groupScores =
                    mapOf(
                        "baby_child" to 0.7,
                        "adult_speech" to 0.1,
                        "music_tv" to 0.1,
                        "door_knock" to 0.05,
                        "other" to 0.05,
                    ),
                headGroupScores = null,
                inferenceMs = 42,
                memoryKb = 1234,
                modelId = "fake-model",
                modelVersion = "1",
            )
    }
}

class MemorySwitches(var saved: PersistedSwitches = PersistedSwitches()) : SwitchStore {
    override suspend fun load() = saved

    override suspend fun save(value: PersistedSwitches) {
        saved = value
    }
}

val testKey = SecretKeySpec(ByteArray(32) { (it * 7 + 1).toByte() }, "AES")

/** A fully wired [DevSound] over temp folders and a virtual clock. */
/** Records what the review would play; never touches an audio device. */
class FakePcmPlayer : PcmPlayer {
    val played = mutableListOf<ShortArray>()
    var stops = 0
    private var done: (() -> Unit)? = null

    override fun play(pcm: ShortArray, rateHz: Int, onDone: () -> Unit): Boolean {
        played += pcm
        done = onDone
        return true
    }

    override fun stop() {
        stops++
        done = null
    }

    fun finish() = done?.invoke()
}

class DevSoundRig(
    root: File,
    val clock: FakeClock = FakeClock(elapsed = 1_000_000, wall = 1_700_000_000_000),
    val engine: FakeSoundEngine = FakeSoundEngine(),
    val switches: SwitchStore = MemorySwitches(),
    engineAvailable: Boolean = true,
    val worker: Worker = InlineWorker,
    capBytes: Long = DevSoundStore.CAP_BYTES,
    val player: FakePcmPlayer = FakePcmPlayer(),
) {
    val storeDir = File(root, "devsound")
    val exportDir = File(root, "ext/sound-export")
    val cipher = AesGcmCipher { testKey }
    val store = DevSoundStore(storeDir, cipher, clock, capBytes)
    val dev =
        DevSound(
            store = store,
            exporter = DevSoundExport(exportDir, store, clock),
            switches = switches,
            engineProbe = { engineAvailable },
            loadEngine = { if (engineAvailable) engine else null },
            worker = worker,
            clock = clock,
            device = DeviceInfo("TestPhone", "14", "0.0.1-test"),
            scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined),
            player = player,
        )

    private var sampleIndex = 0L

    /** The instant the rig started; scripted periods are placed in seconds from here. */
    private val origin = clock.now

    init {
        dev.onNoiseSettings(GateParams(threshold = 0.1, holdMs = 5_000L))
    }

    fun classify(on: Boolean = true) {
        dev.settings.setClassify(on)
        settle()
    }

    fun keepAudio(on: Boolean = true) {
        dev.settings.setKeepAudio(on)
        settle()
    }

    fun settle() = runBlocking { dev.awaitSettled() }

    /** [seconds] of audio in 100 ms steps; sample values encode the sample index. */
    fun feed(seconds: Double, loud: Boolean, rate: Int = 32_000) {
        repeat((seconds * 10).toInt()) {
            val n = rate / 10
            val buf = ByteBuffer.allocateDirect(n * 2).order(ByteOrder.LITTLE_ENDIAN)
            repeat(n) { buf.putShort((sampleIndex++ % 30_000 + 1).toShort()) }
            buf.flip()
            dev.pcmSink.onPcm(buf, 1, rate)
            // The core polls the level at the end of the window it measured.
            clock.advance(100)
            dev.onMicLevel(if (loud) 0.5 else 0.01, clock.now)
        }
    }

    private fun at(seconds: Double) = origin + (seconds * 1000).roundToLong()

    /**
     * The collector reports a period [fromS]..[toS] (seconds from the start) once [toS] is reached.
     */
    fun period(fromS: Double, toS: Double, segmentIndex: Int = 0) =
        engine.script(
            at(toS),
            SoundPeriod(at(fromS), at(toS), peakRms = 0.5, segmentIndex = segmentIndex),
        )

    /** 10 s quiet, 15 s loud, 6 s quiet; the collector reports 8.1 s..27 s. */
    fun nightWithOneCry() {
        period(8.1, 27.0)
        feed(10.0, loud = false)
        feed(15.0, loud = true)
        feed(6.0, loud = false)
    }

    /** Value of the first sample [secondsFromStart] after the first fed sample. */
    fun valueAt(secondsFromStart: Double, rate: Int = 32_000): Int =
        (Math.round(secondsFromStart * rate) % 30_000 + 1).toInt()

    fun counts() = store.counts()
}

/** Reads sample [i] (little endian) of a stored WAV, skipping the 44 byte header. */
fun wavSample(wav: ByteArray, i: Int): Int =
    (wav[44 + 2 * i].toInt() and 0xff) or (wav[45 + 2 * i].toInt() shl 8)
