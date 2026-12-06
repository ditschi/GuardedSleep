package org.guardedsleep.app.devsound

import java.nio.ByteBuffer
import java.nio.ByteOrder
import kotlinx.coroutines.cancel
import kotlinx.coroutines.cancelAndJoin
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class DevSoundCollectTest {
    @get:Rule val tmp = TemporaryFolder()

    private fun rig(engineAvailable: Boolean = true, worker: Worker = InlineWorker) =
        DevSoundRig(tmp.root, engineAvailable = engineAvailable, worker = worker)

    // spec: sound-classification/fresh-install-collects-nothing
    @Test
    fun freshInstallCollectsNothing() {
        val r = rig()
        repeat(3) {
            r.feed(10.0, loud = true)
            r.feed(10.0, loud = false)
        }
        assertEquals(StoreCounts(0, 0), r.counts())
        assertFalse(r.dev.ringAllocated)
        assertEquals(0, r.engine.scored)
    }

    // spec: sound-classification/classify-only-stores-a-report-entry
    @Test
    fun classifyOnlyStoresAnEntry() {
        val r = rig()
        r.classify()
        r.nightWithOneCry()
        assertEquals(StoreCounts(1, 0), r.counts())
        assertEquals(1, r.engine.scored)
    }

    // spec: sound-classification/classify-with-audio-stores-entry-and-snippet
    @Test
    fun classifyWithAudioStoresBoth() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.nightWithOneCry()
        assertEquals(StoreCounts(1, 1), r.counts())
    }

    // spec: sound-classification/switches-survive-a-restart
    @Test
    fun switchesSurviveARestart() {
        val persisted = MemorySwitches()
        val first = DevSoundRig(tmp.newFolder("a"), switches = persisted)
        first.classify()
        first.keepAudio()
        val second = DevSoundRig(tmp.newFolder("b"), switches = persisted)
        second.settle()
        assertTrue(second.dev.settings.state.value.classify)
        assertTrue(second.dev.settings.state.value.keepAudio)
    }

    // spec: sound-classification/switches-survive-a-restart
    @Test
    fun theDataStoreFileKeepsTheSwitchesAcrossAReopen() {
        val file = java.io.File(tmp.root, "datastore/devsound.preferences_pb")
        val scope1 = kotlinx.coroutines.CoroutineScope(kotlinx.coroutines.Job())
        val first = DevSoundRig(tmp.newFolder("c"), switches = DataStoreSwitchStore(file, scope1))
        first.classify()
        first.keepAudio()
        // Wait until the first store has let go of the file: a second DataStore on a file that is
        // still active fails its read, and the rig swallows that as "no switches saved".
        runBlocking { scope1.coroutineContext[kotlinx.coroutines.Job]?.cancelAndJoin() }
        val scope2 = kotlinx.coroutines.CoroutineScope(kotlinx.coroutines.Job())
        try {
            val second =
                DevSoundRig(tmp.newFolder("d"), switches = DataStoreSwitchStore(file, scope2))
            second.settle()
            assertTrue(second.dev.settings.state.value.classify)
            assertTrue(second.dev.settings.state.value.keepAudio)
        } finally {
            scope2.cancel()
        }
    }

    /** Quiet, then loud, then 6 s quiet; the Rust collector reports one 30 s segment. */
    private fun DevSoundRig.segmentCry(quietS: Double, loudS: Double, fromS: Double) = run {
        classify()
        keepAudio()
        period(fromS, fromS + 30.0)
        feed(quietS, loud = false)
        feed(loudS, loud = true)
        feed(6.0, loud = false)
        assertEquals(StoreCounts(1, 1), counts())
        store.readAll().single()
    }

    /** Quiet 10 s, loud 70 s, quiet 6 s; the collector reports segments 8.1-38.1, -68.1, -80.0. */
    private fun DevSoundRig.longCry(noticeAtS: Double? = null) = run {
        classify()
        keepAudio()
        period(8.1, 38.1)
        period(38.1, 68.1, segmentIndex = 1)
        period(68.1, 80.0, segmentIndex = 2)
        feed(10.0, loud = false)
        if (noticeAtS != null) {
            feed(noticeAtS - 10.0, loud = true)
            dev.onNoiseEventSent(clock.now)
            feed(70.0 - (noticeAtS - 10.0), loud = true)
        } else {
            feed(70.0, loud = true)
        }
        feed(6.0, loud = false)
        store.readAll().sortedBy { it.entry.getLong("startMs") }
    }

    // spec: sound-classification/long-crying-gives-consecutive-segments
    @Test
    fun aLongLoudPeriodGivesOneEntryPerSegment() {
        val r = rig()
        val items = r.longCry()
        assertEquals(StoreCounts(3, 3), r.counts())
        assertEquals(listOf(0, 1, 2), items.map { it.entry.optInt("segmentIndex", -1) })
        // The first segment covers the stretch without the 2 s lead-in; follow-ons start at the
        // cut.
        assertEquals(
            listOf(28_000L, 30_000L, 11_900L),
            items.map { it.entry.getLong("durationMs") },
        )
        val wav = items[1].wav!!
        // 30 s of 32 kHz mono 16-bit PCM plus the 44 byte WAV header.
        assertEquals(1_920_044, wav.size)
        // Contiguous: the second segment starts at the sample after the first one's last.
        assertEquals(r.valueAt(38.1), wavSample(wav, 0))
        assertEquals(r.valueAt(8.1), wavSample(items[0].wav!!, 0))
    }

    // spec: sound-classification/long-crying-gives-consecutive-segments
    @Test
    fun aTailUnderHalfASecondGivesAnEntryScoredPaddedAndDoesNotEndTheCollection() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.period(8.1, 38.1)
        r.period(38.1, 38.3, segmentIndex = 1)
        r.feed(10.0, loud = false)
        r.feed(28.5, loud = true)
        r.feed(6.0, loud = false)
        assertEquals(StoreCounts(2, 2), r.counts())
        assertTrue(r.dev.active)
        // The scorer got the 0.5 s minimum (zero padded); entry and snippet keep the real 200 ms.
        assertEquals(listOf(16_000), r.engine.scoredLens.filter { it < 100_000 })
        val tail = r.store.readAll().maxByOrNull { it.entry.getLong("startMs") }!!
        assertEquals(200L, tail.entry.getLong("durationMs"))
        assertEquals(6_400 * 2 + 44, tail.wav!!.size)
    }

    // spec: sound-classification/long-crying-gives-consecutive-segments
    @Test
    fun aNoticeInsideTheFirstSegmentMakesOnlyThatSegmentSent() {
        val items = rig().longCry(noticeAtS = 20.0)
        assertEquals(
            listOf(true, false, false),
            items.map { it.entry.getBoolean("noiseEventSent") },
        )
    }

    // spec: sound-classification/long-crying-gives-consecutive-segments
    @Test
    fun aNoticeInsideAFollowOnSegmentMakesOnlyThatSegmentSent() {
        val items = rig().longCry(noticeAtS = 50.0)
        assertEquals(
            listOf(false, true, false),
            items.map { it.entry.getBoolean("noiseEventSent") },
        )
    }

    // spec: sound-classification/door-slam-stores-nothing (no period reported, nothing stored)
    @Test
    fun doorSlamStoresNothing() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.feed(5.0, loud = false)
        r.feed(0.5, loud = true)
        r.feed(10.0, loud = false)
        assertEquals(StoreCounts(0, 0), r.counts())
        assertEquals(0, r.engine.scored)
    }

    // spec: sound-classification/hallway-talk-gives-a-short-snippet
    @Test
    fun hallwayTalkGivesAShortSnippet() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.period(8.1, 24.1)
        r.feed(10.0, loud = false)
        r.feed(12.0, loud = true)
        r.feed(6.0, loud = false)
        val wav = r.store.readAll().single().wav!!
        // Snippet runs from 2 s before the stretch to the quiet edge: 16 s.
        val seconds = (wav.size - 44) / 2 / 32_000.0
        assertEquals(16.0, seconds, 0.2)
        assertEquals(r.valueAt(8.1), wavSample(wav, 0))
    }

    // spec: sound-classification/two-loud-periods-give-two-entries
    @Test
    fun twoLoudPeriodsGiveTwoEntries() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.period(8.1, 27.0)
        r.period(33.0, 52.0)
        r.feed(10.0, loud = false)
        r.feed(15.0, loud = true)
        r.feed(10.0, loud = false)
        r.feed(15.0, loud = true)
        r.feed(10.0, loud = false)
        assertEquals(StoreCounts(2, 2), r.counts())
    }

    // spec: sound-classification/snippet-format
    @Test
    fun snippetIsMono16BitAt32kHz() {
        val wav = rig().segmentCry(quietS = 10.0, loudS = 40.0, fromS = 8.1).wav!!
        val b = ByteBuffer.wrap(wav).order(ByteOrder.LITTLE_ENDIAN)
        assertEquals("RIFF", String(wav, 0, 4))
        assertEquals(1, b.getShort(22).toInt())
        assertEquals(32_000, b.getInt(24))
        assertEquals(16, b.getShort(34).toInt())
        assertEquals(1_920_000, b.getInt(40))
    }

    // spec: sound-classification/snippet-format
    @Test
    fun capturedAt48kHzIsStoredAt32kHz() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.period(8.1, 27.0)
        r.feed(10.0, loud = false, rate = 48_000)
        r.feed(15.0, loud = true, rate = 48_000)
        r.feed(6.0, loud = false, rate = 48_000)
        val wav = r.store.readAll().single().wav!!
        assertEquals(32_000, ByteBuffer.wrap(wav).order(ByteOrder.LITTLE_ENDIAN).getInt(24))
        assertEquals(18.9, (wav.size - 44) / 2 / 32_000.0, 0.2)
        // D47: the core's resampler does the rate change, not a sample picker in Kotlin.
        assertEquals(listOf(48_000), r.engine.resampled)
    }

    // spec: sound-classification/entry-holds-the-allowed-fields
    @Test
    fun entryHoldsExactlyTheAllowedFields() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.period(8.1, 27.0)
        r.feed(12.0, loud = false)
        r.dev.onNoiseEventSent(r.clock.now)
        r.feed(13.0, loud = true)
        r.feed(6.0, loud = false)
        val e = r.store.readAll().single().entry
        val keys = e.keys().asSequence().toSet()
        assertEquals(
            setOf(
                "startMs",
                "durationMs",
                "peakLevel",
                "noiseThreshold",
                "holdMs",
                "noiseEventSent",
                "segmentIndex",
                "modelId",
                "modelVersion",
                "topClasses",
                "groupScores",
                "inferenceMs",
                "memoryKb",
                "deviceModel",
                "androidVersion",
                "appVersion",
                "snippetFile",
            ),
            keys,
        )
        assertEquals(10, e.getJSONArray("topClasses").length())
        assertEquals(5, e.getJSONObject("groupScores").length())
        assertTrue(e.getBoolean("noiseEventSent"))
        assertTrue(e.getString("snippetFile").endsWith(".snd"))
    }

    // spec: sound-classification/entry-holds-the-allowed-fields
    @Test
    fun entryWithoutAudioHasNoSnippetFile() {
        val r = rig()
        r.classify()
        r.nightWithOneCry()
        assertFalse(r.store.readAll().single().entry.has("snippetFile"))
    }

    // spec: sound-classification/entry-never-holds-identifying-data
    @Test
    fun entryHoldsNoIdentifyingData() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.nightWithOneCry()
        val text = r.store.readAll().single().entry.toString()
        assertFalse(Regex("""\d{1,3}(\.\d{1,3}){3}""").containsMatchIn(text))
        for (word in listOf("room", "peer", "pairing", "fingerprint", "latitude", "http", "://")) {
            assertFalse(word, text.contains(word, ignoreCase = true))
        }
    }

    // spec: sound-classification/switches-off-run-no-model
    @Test
    fun switchesOffBufferNoAudioAndLoadNoModel() {
        val r = rig()
        r.feed(30.0, loud = true)
        assertFalse(r.dev.ringAllocated)
        assertEquals(0, r.engine.scored)
        assertFalse(r.dev.reminder.value)
    }

    // spec: sound-classification/switches-off-run-no-model
    @Test
    fun turningClassifyOffClearsTheRingAndClosesTheEngine() {
        val r = rig()
        r.classify()
        r.feed(10.0, loud = false)
        assertTrue(r.dev.ringAllocated)
        r.classify(false)
        assertFalse(r.dev.ringAllocated)
        assertTrue(r.engine.closed)
        // A period that was open is dropped, not written.
        r.period(2.1, 30.0)
        r.feed(30.0, loud = true)
        assertEquals(StoreCounts(0, 0), r.counts())
    }

    // spec: sound-classification/switches-survive-a-restart
    @Test
    fun keepAudioIsRefusedWhileClassifyIsOff() {
        val r = rig()
        r.keepAudio()
        assertFalse(r.dev.settings.state.value.keepAudio)
    }

    // spec: sound-classification/one-model-ships
    @Test
    fun withoutAnEngineClassifyStaysOff() {
        val r = rig(engineAvailable = false)
        r.classify()
        assertFalse(r.dev.settings.state.value.engineAvailable)
        assertFalse(r.dev.settings.state.value.classify)
        r.nightWithOneCry()
        assertEquals(StoreCounts(0, 0), r.counts())
    }

    // spec: sound-classification/switches-survive-a-restart
    @Test
    fun theReminderFollowsEitherSwitch() {
        val r = rig()
        assertFalse(r.dev.reminder.value)
        r.classify()
        assertTrue(r.dev.reminder.value)
        r.classify(false)
        assertFalse(r.dev.reminder.value)
    }

    // spec: sound-classification/misclassified-cry-still-alerts-on-time
    @Test
    fun aFailingEngineDisablesCollectionWithoutThrowing() {
        val r =
            DevSoundRig(tmp.root, engine = FakeSoundEngine(onScore = { error("model crashed") }))
        r.classify()
        r.keepAudio()
        r.nightWithOneCry()
        assertFalse(r.dev.active)
        // Later calls are ignored.
        r.feed(5.0, loud = true)
    }

    // spec: sound-classification/misclassified-cry-still-alerts-on-time
    @Test
    fun aBlockedScorerLosesPeriodsButNeverBlocksTheCaller() {
        val gate = java.util.concurrent.CountDownLatch(1)
        val engine = FakeSoundEngine(onScore = { gate.await() })
        val r = DevSoundRig(tmp.root, engine = engine, worker = QueueWorker("test-sound"))
        try {
            r.classify()
            val started = System.nanoTime()
            repeat(5) { r.period(8.1 + 25.0 * it, 20.0 + 25.0 * it) }
            repeat(5) {
                r.feed(10.0, loud = false)
                r.feed(10.0, loud = true)
                r.feed(5.0, loud = false)
            }
            assertTrue("feeding blocked", System.nanoTime() - started < 20_000_000_000L)
            assertTrue(r.dev.droppedPeriods >= 2)
        } finally {
            gate.countDown()
            r.dev.close()
        }
    }

    // spec: sound-classification/long-crying-gives-consecutive-segments
    @Test
    fun theGateAndItsPausesAreForwardedToTheCollector() {
        val r = rig()
        r.classify()
        r.dev.onNoiseSettings(GateParams(threshold = 0.2, holdMs = 7_000L))
        val before = r.clock.now
        r.dev.onNoisePaused(true, before)
        r.dev.onNoisePaused(false, before + 20_000L)
        assertEquals(
            listOf(GateParams(0.1, 5_000L), GateParams(0.2, 7_000L)),
            r.engine.params,
        )
        assertEquals(listOf(true to before, false to before + 20_000L), r.engine.pauses)
    }

    // spec: sound-classification/long-crying-gives-consecutive-segments
    @Test
    fun aPeriodAcrossAPauseIsStillStored() {
        val r = rig()
        r.classify()
        r.keepAudio()
        r.period(8.1, 27.0)
        r.feed(10.0, loud = false)
        r.dev.onNoisePaused(true, r.clock.now)
        r.feed(5.0, loud = true)
        r.dev.onNoisePaused(false, r.clock.now)
        r.feed(10.0, loud = true)
        r.feed(6.0, loud = false)
        assertEquals(StoreCounts(1, 1), r.counts())
    }

    // A period is cut from the ring on the worker; if the writer lapped it by then, it is dropped.
    @Test
    fun aPeriodTheRingHasOverwrittenIsDropped() {
        val held = mutableListOf<Runnable>()
        val worker =
            object : Worker {
                override fun submit(job: Runnable) = held.add(job)
            }
        val r = rig(worker = worker)
        r.classify()
        held.clear()
        r.period(2.0, 5.0)
        r.feed(5.0, loud = true)
        assertEquals(1, held.size)
        // 80 s at 32 kHz is more than the 50 s of 48 kHz the ring holds.
        r.feed(80.0, loud = false)
        held.forEach { it.run() }
        assertEquals(1, r.dev.droppedPeriods)
        assertEquals(0, r.engine.scored)
        assertEquals(StoreCounts(0, 0), r.counts())
    }
}
