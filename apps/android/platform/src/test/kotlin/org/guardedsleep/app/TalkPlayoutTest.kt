package org.guardedsleep.app

import java.io.File
import kotlin.time.Duration.Companion.milliseconds
import org.guardedsleep.app.config.TalkPolicy
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.media.AlarmVolume
import org.guardedsleep.app.media.AttemptId
import org.guardedsleep.app.media.ChimeSynth
import org.guardedsleep.app.media.TalkLease
import org.guardedsleep.app.media.TalkPlayout
import org.guardedsleep.app.media.TalkSpeaker
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.TalkLevel

private fun lvl(pct: Int) = TalkLevel(pct.toUByte())

private fun talkLease(attempt: Int, level: TalkLevel, fadeInMs: Long, untilMs: Long) =
    TalkLease(AttemptId(attempt.toUInt()), level, fadeInMs.milliseconds, ElapsedMs(untilMs))

/** A speaker that logs what it was told; the properties read the state that log adds up to. */
private class FakeSpeaker : TalkSpeaker {
    private sealed interface Call {
        data class Receiver(val attempt: AttemptId, val enabled: Boolean) : Call

        data class Gain(val gain: Double) : Call

        data class Muted(val muted: Boolean) : Call

        data class Chime(val onDone: () -> Unit) : Call

        data object ChimeStopped : Call
    }

    private val log = mutableListOf<Call>()

    val enabled: Set<AttemptId>
        get() =
            log.filterIsInstance<Call.Receiver>().fold(setOf()) { on, c ->
                if (c.enabled) on + c.attempt else on - c.attempt
            }

    val muted: Boolean
        get() = log.filterIsInstance<Call.Muted>().lastOrNull()?.muted ?: true

    val gain: Double
        get() = log.filterIsInstance<Call.Gain>().lastOrNull()?.gain ?: 0.0

    val chimes: Int
        get() = log.count { it is Call.Chime }

    val chimeDone: (() -> Unit)?
        get() =
            log.lastOrNull { it is Call.Chime || it is Call.ChimeStopped }
                .let { (it as? Call.Chime)?.onDone }

    override fun setReceiverEnabled(attempt: AttemptId, enabled: Boolean) {
        log += Call.Receiver(attempt, enabled)
    }

    override fun setReceiverGain(attempt: AttemptId, gain: Double) {
        log += Call.Gain(gain)
    }

    override fun setSpeakerMuted(muted: Boolean) {
        log += Call.Muted(muted)
    }

    override fun playChime(gain: Double, onDone: () -> Unit) {
        log += Call.Chime(onDone)
    }

    override fun stopChime() {
        log += Call.ChimeStopped
    }
}

class TalkPlayoutTest {
    private val stream = FakeStream()
    private val memory = FakeMemory()
    private val speaker = FakeSpeaker()
    private val chimeDone = mutableListOf<AttemptId>()
    private val muted = mutableListOf<Boolean>()
    private val outside = mutableListOf<AttemptId>()
    private val volume = AlarmVolume(stream, memory)
    private val playout =
        TalkPlayout(speaker, volume, { chimeDone += it }, { muted += it }, { outside += it })

    @Test
    fun playbackExistsOnlyInsideTheLeaseAndTheDeadlineMutesWithoutAStop() {
        playout.start()
        assertTrue(speaker.muted)
        playout.open(talkLease(1, lvl(10), 800, 10_000), ElapsedMs(1_000))
        assertFalse(speaker.muted)
        assertEquals(setOf(AttemptId(1u)), speaker.enabled)
        playout.tick(ElapsedMs(9_999))
        assertFalse(speaker.muted)
        playout.tick(ElapsedMs(10_000))
        assertTrue(speaker.muted)
        assertTrue(speaker.enabled.isEmpty())
        assertEquals(3, stream.value) // restored: the user's value, unchanged meanwhile
    }

    @Test
    fun onlyTheLeasedAttemptsReceiverIsEnabledAndALaterLeaseReplacesIt() {
        playout.open(talkLease(1, lvl(10), 800, 10_000), ElapsedMs(0))
        playout.open(talkLease(2, lvl(10), 800, 10_000), ElapsedMs(100))
        assertEquals(setOf(AttemptId(2u)), speaker.enabled)
        playout.close(ElapsedMs(200))
        assertTrue(speaker.enabled.isEmpty())
    }

    @Test
    fun theVoiceFadesInOverTheFadeTime() {
        playout.open(talkLease(1, lvl(70), 800, 60_000), ElapsedMs(0))
        playout.tick(ElapsedMs(0))
        assertEquals(0.0, speaker.gain, 1e-9)
        playout.tick(ElapsedMs(400))
        assertTrue(speaker.gain in 0.4..0.6)
        playout.tick(ElapsedMs(800))
        // Full voice minus the residual gain of the 70 % step (0.7 of the 11/15 stream step).
        assertEquals(0.7 / (11.0 / 15.0), speaker.gain, 1e-9)
    }

    @Test
    fun aFullScaleStepIsCappedAtTheCeilingOnTheNextSample() {
        playout.open(talkLease(1, lvl(70), 1, 60_000), ElapsedMs(0))
        playout.tick(ElapsedMs(100))
        playout.onTalkLevel(1.0, ElapsedMs(200))
        assertTrue(speaker.gain * 1.0 <= TalkPolicy.CEILING_RMS + 1e-9)
        // It gives the gain back slowly, never above the target.
        repeat(100) { playout.onTalkLevel(0.01, ElapsedMs(300L + it * 100)) }
        assertTrue(speaker.gain <= 1.0)
    }

    /** A playout on its own fakes, with the level judged as [postGain] or as pre-gain. */
    private class Rig(postGain: Boolean) {
        val speaker = FakeSpeaker()
        val volume = AlarmVolume(FakeStream(), FakeMemory())
        val playout =
            TalkPlayout(speaker, volume, {}, {}, {}, levelIsPostGain = postGain).also {
                it.open(talkLease(1, lvl(50), 1, 600_000), ElapsedMs(0))
                it.tick(ElapsedMs(100))
            }

        /** The level the stats would report for a voice at [pre] under the gain applied now. */
        fun report(pre: Double, postGain: Boolean, nowMs: Long): Double? {
            val reported = if (postGain) pre * speaker.gain else pre
            return playout.onTalkLevel(reported, ElapsedMs(nowMs))
        }
    }

    @Test
    fun aFullScaleJumpLowersTheGainWithinTwoHundredMsInBothSwitchPositions() {
        for (postGain in listOf(true, false)) {
            val rig = Rig(postGain)
            val before = rig.speaker.gain
            rig.report(1.0, postGain, 200)
            rig.report(1.0, postGain, 300)
            assertTrue("$postGain: gain ${rig.speaker.gain}", rig.speaker.gain < before * 0.5)
            // What the voice would play at: the pre-gain level times the new gain.
            assertTrue(1.0 * rig.speaker.gain <= TalkPolicy.CEILING_RMS + 1e-9)
        }
    }

    @Test
    fun speechAtMinusTwentyDbfsKeepsTheSetVolumeInBothSwitchPositions() {
        for (postGain in listOf(true, false)) {
            val rig = Rig(postGain)
            val before = rig.speaker.gain
            repeat(50) { rig.report(0.1, postGain, 200L + it * 100) }
            assertEquals("$postGain", before, rig.speaker.gain, 1e-9)
        }
    }

    @Test
    fun thePostGainJudgementReportsThePreGainLevelAndSkipsASilentGain() {
        val rig = Rig(true)
        // Pre-gain level back out of a post-gain reading.
        assertEquals(0.2, rig.report(0.2, true, 200)!!, 1e-9)
        // Before the fade-in has any gain there is nothing to divide by: no judgement, no level.
        val cold = Rig(true)
        cold.playout.close(ElapsedMs(0))
        cold.playout.open(talkLease(1, lvl(50), 10_000, 600_000), ElapsedMs(0))
        assertNull(cold.playout.onTalkLevel(0.5, ElapsedMs(10)))
        // Pre-gain stats are used as they are.
        assertEquals(0.5, Rig(false).playout.onTalkLevel(0.5, ElapsedMs(200))!!, 1e-9)
    }

    @Test
    fun theChimeReportsItsEndAndAChimeThatCannotPlayEndsAtOnce() {
        playout.playChime(AttemptId(4u), lvl(50))
        assertEquals(1, speaker.chimes)
        speaker.chimeDone!!.invoke()
        assertEquals(listOf(AttemptId(4u)), chimeDone)
        stream.fixed = true
        playout.close(ElapsedMs(0))
        playout.playChime(AttemptId(5u), lvl(50))
        assertEquals(listOf(AttemptId(4u), AttemptId(5u)), chimeDone)
        assertEquals(true, muted.last())
    }

    @Test
    fun anUnreachableLevelReportsMutedAndNeverOpens() {
        stream.refuse = true
        stream.value = 1
        playout.open(talkLease(1, lvl(70), 800, 10_000), ElapsedMs(0))
        assertTrue(speaker.enabled.isEmpty())
        assertEquals(true, muted.last())
    }

    @Test
    fun talkPacketsOutsideALeaseAreReportedOncePerAttempt() {
        playout.onTalkPackets(AttemptId(1u), 100, ElapsedMs(0))
        playout.onTalkPackets(AttemptId(1u), 103, ElapsedMs(2_000))
        assertTrue(outside.isEmpty())
        playout.onTalkPackets(AttemptId(1u), 200, ElapsedMs(3_000))
        playout.onTalkPackets(AttemptId(1u), 400, ElapsedMs(4_000))
        assertEquals(listOf(AttemptId(1u)), outside)
    }

    @Test
    fun packetsOfTheLeaseAndItsTailAreNotAViolation() {
        playout.onTalkPackets(AttemptId(1u), 0, ElapsedMs(0))
        playout.open(talkLease(1, lvl(10), 800, 10_000), ElapsedMs(100))
        playout.onTalkPackets(AttemptId(1u), 500, ElapsedMs(5_000))
        playout.close(ElapsedMs(6_000))
        playout.onTalkPackets(AttemptId(1u), 520, ElapsedMs(6_500))
        playout.onTalkPackets(AttemptId(1u), 520, ElapsedMs(9_000))
        assertTrue(outside.isEmpty())
    }

    @Test
    fun theStreamIsSetToTheStepNearestThePercentAndRestoredOnlyIfUnchanged() {
        val rig = VolumeRig(stream, memory, volume)
        // 10 % of 15 is 1.5, the nearest step is 2; the residual gain makes up the difference.
        assertEquals(0.1 / (2.0 / 15.0), rig.assertLoweredAndRestored(lvl(10), 1, 2), 1e-9)
        rig.assertRestoreSkippedWhenUserChanged(lvl(10), startAt = 1, step = 2)
    }

    @Test
    fun aLoudStreamIsLoweredToTheStepForTheTalkAndRestoredAfterwards() {
        stream.value = 12
        val g = volume.prepare(lvl(10))!!
        assertEquals(2, stream.value) // no more ratio attenuation of the track
        assertEquals(0.1 / (2.0 / 15.0), g, 1e-9)
        volume.restore()
        assertEquals(12, stream.value)
    }

    @Test
    fun seventyPercentIsTheTopWhateverTheStreamMaximum() {
        stream.value = 0
        volume.prepare(lvl(70))
        assertTrue(stream.value <= Math.round(0.7 * stream.max).toInt())
    }

    @Test
    fun aRaiseLeftByACrashIsUndoneAtTheNextStartUnderTheSameRule() {
        memory.saved = 2 to 6
        stream.value = 6
        playout.start()
        assertEquals(2, stream.value)
        memory.saved = 2 to 6
        stream.value = 8
        playout.start()
        assertEquals(8, stream.value)
        assertNull(memory.saved)
    }

    @Test
    fun theChimeIsSoftBoundedAndNeverBelowTheAudibleFloor() {
        val pcm = ChimeSynth.generate(1.0)
        assertEquals(ChimeSynth.RATE * TalkPolicy.CHIME_MS / 1000, pcm.size)
        val peak = pcm.maxOf { kotlin.math.abs(it.toInt()) } / 32767.0
        assertTrue(peak in 0.25..TalkPolicy.CHIME_PEAK + 0.01)
        assertEquals(0, pcm.first().toInt())
        assertTrue(kotlin.math.abs(pcm.last().toInt()) < 400)
        val quiet = ChimeSynth.generate(0.01)
        assertTrue(
            quiet.maxOf { kotlin.math.abs(it.toInt()) } / 32767.0 >= TalkPolicy.CHIME_FLOOR - 0.01
        )
    }

    @Test
    fun noTalkPathReadsOrRecordsAudio() {
        val dir = File("src/main/kotlin/org/guardedsleep/app/media")
        assertTrue(dir.isDirectory)
        val forbidden =
            Regex("""MediaRecorder|AudioRecord\(|startAecDump|RtcEventLog|AudioRecord\.""")
        // The one reader is the ambient capture of the start-volume measurement (about a second,
        // at an alert start); `AmbientMeasurerTest` guards what it may reach and keep. The other
        // is the baby-only gate recorder (`GateCaptureHandover`), which the engine creates only
        // for the baby role (checked below).
        val files =
            dir.walkTopDown()
                .filter {
                    it.extension == "kt" &&
                        it.name != "AudioRecordAmbientCapture.kt" &&
                        it.name != "AudioRecordGateRecorder.kt"
                }
                .toList()
        for (f in files) {
            val code =
                f.readText()
                    .lines()
                    .filterNot {
                        it.trimStart().startsWith("*") ||
                            it.trimStart().startsWith("//") ||
                            it.trimStart().startsWith("/*")
                    }
                    .joinToString("\n")
            assertFalse("${f.name} uses a recording API", forbidden.containsMatchIn(code))
        }
        val peer = File(dir, "libwebrtc/LibWebRtcAttemptPeer.kt").readText()
        assertFalse("the attempt peer attaches no sink", peer.contains("addSink"))
        val engine = File(dir, "libwebrtc/LibWebRtcMediaEngine.kt").readText()
        val playout = File(dir, "libwebrtc/RemotePlayout.kt").readText()
        val mic = File(dir, "libwebrtc/MicCapture.kt").readText()
        // The one sink measures the parent's monitoring audio in `RemotePlayout.onTrack`; the talk
        // line (a baby receiver, a parent sender) never reaches it.
        assertEquals(1, Regex("""\.addSink\(""").findAll(playout).count())
        assertFalse(engine.contains("addSink"))
        // Both record callbacks sit inside the baby branch of the builder, never in the `else`.
        val babyBranch =
            Regex(
                """if \(role == Role\.BABY\) \{\n\s+builder\.rawCapture\(.*?\n\s+builder\.setAudioBufferCallback\(mic\.recordCallback\)\n\s+builder\.setAudioRecordStateCallback\(mic\.recordStateCallback\(\)\)\n\s+\} else \{""",
                RegexOption.DOT_MATCHES_ALL,
            )
        assertTrue(babyBranch.containsMatchIn(engine))
        assertTrue(mic.contains("if (role == Role.BABY) {\n            GateCaptureHandover("))
        assertFalse(engine.contains("talkTrack?.addSink") || engine.contains("talkTrack.addSink"))
    }
}
