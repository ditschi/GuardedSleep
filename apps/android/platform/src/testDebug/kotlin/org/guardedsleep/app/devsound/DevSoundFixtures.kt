package org.guardedsleep.app.devsound

import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import javax.crypto.spec.SecretKeySpec
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.FakeClock

/** The core's gate rule in Kotlin (the real [SoundEngine] gets it from the Rust `GateObserver`). */
class FakeSoundEngine(
    private val result: SoundResult = RESULT,
    private val onScore: () -> Unit = {},
) : SoundEngine {
    override val modelId = "fake-model"
    override val modelVersion = "1"
    var closed = false
    var scored = 0
    var threshold = 0.1
    var hold = 5_000L
    private var stretchStart: Long? = null
    private var lastLoud = Long.MIN_VALUE
    private var loud = false
    private val loudSamples = ArrayDeque<Pair<Long, Long>>()
    private var prev: Long? = null

    override fun gateSetParams(threshold: Double, holdMs: Long) {
        this.threshold = threshold
        this.hold = holdMs
    }

    override fun gateRestartHold(nowMs: Long) {
        loudSamples.clear()
        stretchStart = null
        lastLoud = nowMs
        prev = null
    }

    override fun gateSample(nowMs: Long, rms: Double): GateEdge {
        val cover = prev?.let { minOf(nowMs - it, 1_000L) } ?: 100L
        prev = nowMs
        if (rms >= threshold) {
            if (stretchStart == null || nowMs - lastLoud >= 2_000) {
                stretchStart = nowMs
                loudSamples.clear()
            }
            lastLoud = nowMs
            loudSamples.addLast(nowMs to cover)
            while (loudSamples.first().first <= nowMs - hold) loudSamples.removeFirst()
            val start = stretchStart ?: nowMs
            val coverSum = loudSamples.sumOf { it.second }
            if (!loud && nowMs - start >= hold && 2 * coverSum >= hold) {
                loud = true
                return GateEdge.Loud(rms, start)
            }
            return GateEdge.None
        }
        if (loud && nowMs - lastLoud >= 2_000) {
            loud = false
            stretchStart = null
            return GateEdge.Quiet
        }
        if (!loud && stretchStart != null && nowMs - lastLoud >= 2_000) stretchStart = null
        return GateEdge.None
    }

    override fun score(pcm: ShortArray, len: Int): SoundResult {
        scored++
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
                        "door_knocks" to 0.05,
                        "other" to 0.05,
                    ),
                headGroupScores = null,
                inferenceMs = 42,
                memoryKb = 1234,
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
class DevSoundRig(
    root: File,
    val clock: FakeClock = FakeClock(elapsed = 1_000_000, wall = 1_700_000_000_000),
    val engine: FakeSoundEngine = FakeSoundEngine(),
    val switches: SwitchStore = MemorySwitches(),
    engineAvailable: Boolean = true,
    val worker: Worker = InlineWorker,
    capBytes: Long = DevSoundStore.CAP_BYTES,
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
        )

    private var sampleIndex = 0L

    init {
        dev.onNoiseSettings(0.1, 5_000)
        dev.onLinkVerified(true)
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
            dev.onMicLevel(if (loud) 0.5 else 0.01, clock.elapsed)
        }
    }

    /** Value of the first sample [secondsFromStart] after the first fed sample. */
    fun valueAt(secondsFromStart: Double, rate: Int = 32_000): Int =
        (Math.round(secondsFromStart * rate) % 30_000 + 1).toInt()

    fun counts() = store.counts()
}

/** Reads sample [i] (little endian) of a stored WAV, skipping the 44 byte header. */
fun wavSample(wav: ByteArray, i: Int): Int =
    (wav[44 + 2 * i].toInt() and 0xff) or (wav[45 + 2 * i].toInt() shl 8)
