package org.guardedsleep.app.devsound

import android.Manifest
import android.app.Application
import android.content.Context
import androidx.test.core.app.ApplicationProvider
import java.io.File
import java.nio.ByteBuffer
import java.nio.ByteOrder
import java.util.concurrent.CountDownLatch
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.fixtures.TestPhones
import org.guardedsleep.app.fixtures.TestPhonesDriver
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.media.PcmSink
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.ui.model.Role
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The dev classifier is a pure observer: the same noise script gives the parent the same alert at
 * the same virtual time with no collector, with one whose scorer calls the cry music, with one that
 * throws from every method and with one whose scorer never returns.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class DevSoundNeverDelaysAlertTest {
    @get:Rule val tmp = TemporaryFolder()
    private val release = CountDownLatch(1)
    private val toClose = mutableListOf<AutoCloseable>()

    @After
    fun tearDown() {
        release.countDown()
        toClose.forEach { runCatching { it.close() } }
    }

    // spec: sound-classification/misclassified-cry-still-alerts-on-time
    @Test
    fun theAlertTimeIsTheSameWhateverTheClassifierDoes() {
        val baseline = alertAtMs(hook = null)
        assertTrue("the parent got an alert at all", baseline != null)
        val music = alertAtMs(scorerHook(MUSIC_RESULT))
        val throwing = alertAtMs(ThrowingHook())
        val blocked = alertAtMs(scorerHook(MUSIC_RESULT, block = true))
        assertEquals("a scorer that says music", baseline, music)
        assertEquals("a hook that throws", baseline, throwing)
        assertEquals("a scorer that never returns", baseline, blocked)
    }

    // spec: sound-classification/switches-off-run-no-model
    @Test
    fun withTheSwitchOffNoEngineIsLoadedAndTheAlertIsUnchanged() {
        var loads = 0
        val dev = devSound(MUSIC_RESULT, block = false, onLoad = { loads++ }, classify = false)
        assertEquals(alertAtMs(null), alertAtMs(dev))
        assertEquals(0, loads)
    }

    /** Virtual time at which the parent first shows a noise alert for a fixed noise script. */
    private fun alertAtMs(hook: DevSoundHook?): Long? {
        shadowOf(ApplicationProvider.getApplicationContext<Application>())
            .grantPermissions(Manifest.permission.RECORD_AUDIO)
        val driver =
            TestPhonesDriver(TestPhones.create(tmp.newFolder(), babyDevSound = hook)).also {
                it.pairAndConnect()
                toClose += AutoCloseable { it.close() }
            }
        val parent = driver.controller(Role.PARENT)
        driver.noise(NOISE_RMS)
        var at: Long? = null
        var t = 0L
        while (t < SCRIPT_MS) {
            hook?.let { feed(it) }
            driver.advance(STEP_MS)
            t += STEP_MS
            if (at == null && parent.parent.value.noiseAlertActive) at = t
            if (t == QUIET_AT_MS) driver.noise(null)
        }
        return at
    }

    private fun feed(hook: DevSoundHook) {
        val n = 32_000 * STEP_MS.toInt() / 1000
        val buf = ByteBuffer.allocateDirect(n * 2).order(ByteOrder.LITTLE_ENDIAN)
        repeat(n) { buf.putShort(1000) }
        buf.flip()
        runCatching { hook.pcmSink.onPcm(buf, 1, 32_000) }
    }

    private fun scorerHook(result: SoundResult, block: Boolean = false) =
        devSound(result, block, onLoad = {}, classify = true)

    private fun devSound(
        result: SoundResult,
        block: Boolean,
        onLoad: () -> Unit,
        classify: Boolean,
    ): DevSound {
        val root = tmp.newFolder()
        val clock =
            object : Clock {
                override fun elapsedMs() = System.nanoTime() / 1_000_000

                override fun wallMs() = System.currentTimeMillis()
            }
        val store = DevSoundStore(File(root, "store"), PlainCipher, clock)
        val worker = QueueWorker("test-devsound")
        toClose += AutoCloseable { worker.close() }
        val dev =
            DevSound(
                store = store,
                exporter = DevSoundExport(File(root, "export"), store, clock),
                switches = Switches(classify),
                engineProbe = { true },
                loadEngine = {
                    onLoad()
                    LoudEngine(result) { if (block) release.await() }
                },
                worker = worker,
                clock = clock,
                device = DeviceInfo("TestPhone", "14", "0"),
                scope = CoroutineScope(SupervisorJob() + Dispatchers.Unconfined),
                player =
                    object : PcmPlayer {
                        override fun play(pcm: ShortArray, rateHz: Int, onDone: () -> Unit) = false

                        override fun stop() = Unit
                    },
            )
        runBlocking { dev.awaitSettled() }
        return dev
    }

    private class Switches(classify: Boolean) : SwitchStore {
        private val saved = PersistedSwitches(classify = classify)

        override suspend fun load() = saved

        override suspend fun save(value: PersistedSwitches) = Unit
    }

    /** Reports a period once the level has been quiet for two seconds after a loud stretch. */
    private class LoudEngine(private val result: SoundResult, private val onScore: () -> Unit) :
        SoundEngine {
        private var stretchStart: ElapsedMs? = null
        private var lastLoud = ElapsedMs.ZERO

        override fun setParams(gate: GateParams) = Unit

        override fun pause(paused: Boolean, at: ElapsedMs) = Unit

        override fun sample(at: ElapsedMs, rms: Double): SoundPeriod? {
            if (rms >= 0.1) {
                lastLoud = at
                if (stretchStart == null) stretchStart = at
                return null
            }
            val start = stretchStart ?: return null
            if (at - lastLoud < 2_000) return null
            stretchStart = null
            return SoundPeriod(start + -SoundPeriod.LEAD_IN_MS, lastLoud, 0.3, segmentIndex = 0)
        }

        override fun toSnippetRate(pcm: ShortArray, fromHz: Int) = pcm

        override fun score(pcm: ShortArray, len: Int): SoundResult {
            onScore()
            return result
        }

        override fun close() = Unit
    }

    /** Every method and property fails. */
    private class ThrowingHook : DevSoundHook {
        override val pcmSink: PcmSink
            get() = PcmSink { _, _, _ -> error("pcm") }

        override val settings
            get() = error("settings")

        override val reminder: StateFlow<Boolean> = MutableStateFlow(false)

        override fun reminderLine(context: Context): String? = error("line")

        override fun onMicLevel(rms: Double, at: ElapsedMs) = error("level")

        override fun onNoiseSettings(gate: GateParams) = error("settings")

        override fun onNoisePaused(paused: Boolean, at: ElapsedMs) = error("paused")

        override fun onNoiseEventSent(at: ElapsedMs) = error("sent")

        override fun onMonitoringStart() = error("start")

        override fun onMonitoringStop() = error("stop")

        override fun sweep() = error("sweep")
    }

    private companion object {
        const val NOISE_RMS = 0.3
        const val STEP_MS = 250L
        const val QUIET_AT_MS = 40_000L
        const val SCRIPT_MS = 60_000L
        // Card 7 is about timing, not sealing; the AES-GCM store is covered in :platform.
        val PlainCipher =
            object : PairingCipher {
                override fun encrypt(plain: ByteArray) = plain

                override fun decrypt(sealed: ByteArray) = sealed

                override fun deleteKey() = true
            }
        val MUSIC_RESULT =
            SoundResult(
                topClasses = listOf(ScoredClass("Music", 0.99), ScoredClass("Baby cry", 0.02)),
                groupScores = mapOf("music_tv" to 0.99, "baby_child" to 0.02),
                headGroupScores = null,
                inferenceMs = 1,
                memoryKb = 1,
                modelId = "fake",
                modelVersion = "1",
            )
    }
}
