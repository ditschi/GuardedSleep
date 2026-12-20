package org.guardedsleep.app

import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.PauseEndReason
import uniffi.guardedsleep_core.TalkEndReason
import uniffi.guardedsleep_core.TalkState

class ParentModelTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val effects = RecordingEffects()
    private val model = ParentModel(clock, sink, effects) { 0.12 }

    private fun alert(
        eventId: ULong = 1UL,
        continued: Boolean = false,
        probe: Boolean = false,
        started: Boolean = true,
    ) {
        // The core announces every alert event with a start before its first report.
        if (needsStart(eventId, continued, probe || !started)) {
            startedIds += eventId
            model.onEvent(LinkEvent.NoiseAlertStarted(eventId, false, false), clock.now)
        }
        model.onEvent(LinkEvent.NoiseAlert(0.4, probe, eventId, continued), clock.now)
    }

    private val startedIds = mutableSetOf<ULong>()

    /** A real report opens its event with a start unless it continues one already announced. */
    private fun needsStart(eventId: ULong, continued: Boolean, skip: Boolean): Boolean {
        if (skip) return false
        return !continued || eventId !in startedIds
    }

    private fun st(s: LinkState, level: Int = 0, cause: String? = null, ack: Long? = null) {
        model.onStatus(status(s, level, cause = cause, ack = ack), clock.now)
    }

    private fun connected(): Long {
        st(LinkState.CONNECTING)
        clock.advance(500)
        st(LinkState.CONNECTED)
        return clock.wall
    }

    private fun outage(seconds: Int) {
        st(LinkState.RECONNECTING)
        clock.advance(seconds * 1000L)
        st(LinkState.CONNECTED)
    }

    private fun heartbeat(active: Boolean) =
        model.onEvent(LinkEvent.PeerHeartbeat(1u, 0.01, active), clock.now)

    private fun beat(rms: Double?) =
        model.onEvent(LinkEvent.PeerHeartbeat(1u, rms, false), clock.now)

    // spec: audio-monitoring/heartbeat-without-a-level
    @Test
    fun aHeartbeatWithoutALevelMakesTheLevelUnknownNotZero() {
        connected()
        beat(0.0312)
        model.onTick(clock.now)
        assertTrue(model.state.value.levelKnown)
        assertTrue(model.state.value.level > 0f)
        clock.advance(10_000)
        beat(null)
        model.onTick(clock.now)
        assertFalse(model.state.value.levelKnown)
    }

    // spec: audio-monitoring/before-the-first-heartbeat
    @Test
    fun beforeTheFirstHeartbeatTheLevelIsUnknown() {
        connected()
        model.onTick(clock.now)
        assertFalse(model.state.value.levelKnown)
    }

    // spec: audio-monitoring/level-comes-back
    @Test
    fun aHeartbeatWithALevelEndsTheUnknownLevelAtTheNextTick() {
        connected()
        beat(null)
        model.onTick(clock.now)
        assertFalse(model.state.value.levelKnown)
        clock.advance(10_000)
        beat(0.02)
        model.onTick(clock.now)
        assertTrue(model.state.value.levelKnown)
        assertEquals(0.02f, model.state.value.level, 0.001f)
    }

    // spec: audio-monitoring/heartbeat-missing-for-12-s
    @Test
    fun theLevelHoldsUntilTwelveSecondsWithoutAHeartbeatThenItIsUnknown() {
        connected()
        beat(0.4)
        clock.advance(11_999)
        model.onTick(clock.now)
        assertTrue(model.state.value.levelKnown)
        assertTrue(model.state.value.level > 0f)
        clock.advance(1)
        model.onTick(clock.now)
        assertFalse(model.state.value.levelKnown)
    }

    // spec: audio-monitoring/heartbeat-missing-for-12-s
    @Test
    fun streamingAudioKeepsTheLevelKnownForFourHundredMillisecondsWithoutAHeartbeat() {
        connected()
        model.onRemoteLevel(0.3, clock.now)
        clock.advance(400)
        model.onTick(clock.now)
        assertTrue(model.state.value.levelKnown)
        clock.advance(1)
        model.onTick(clock.now)
        assertFalse(model.state.value.levelKnown)
    }

    // spec: audio-monitoring/own-talk-keeps-the-strip
    @Test
    fun heartbeatsWithoutALevelDuringOwnTalkKeepTheLevelKnown() {
        connected()
        beat(0.1)
        model.onEvent(
            LinkEvent.TalkChanged(TalkState.Talking(clock.elapsed.toULong() + 30_000u)),
            clock.now,
        )
        model.onEvent(LinkEvent.NoisePaused(true), clock.now)
        clock.advance(10_000)
        beat(null)
        model.onTick(clock.now)
        assertTrue(model.state.value.levelKnown)
    }

    // spec: audio-monitoring/parent-sees-room-activity
    @Test
    fun roomActivityStartsKeepsAndEndsWithTheHeartbeatFlag() {
        connected()
        assertNull(model.state.value.roomActiveSinceWallMs)
        heartbeat(true)
        val since = clock.wall
        assertEquals(since, model.state.value.roomActiveSinceWallMs)
        clock.advance(10_000)
        heartbeat(true)
        assertEquals(since, model.state.value.roomActiveSinceWallMs)
        heartbeat(false)
        assertNull(model.state.value.roomActiveSinceWallMs)
    }

    // spec: audio-monitoring/activity-ends-with-the-link
    @Test
    fun roomActivityEndsWithTheLinkAndTheFirstHeartbeatAfterRecoveryDecides() {
        connected()
        heartbeat(true)
        st(LinkState.RECONNECTING)
        assertNull(model.state.value.roomActiveSinceWallMs)
        st(LinkState.CONNECTED)
        assertNull(model.state.value.roomActiveSinceWallMs)
        heartbeat(true)
        assertNotNull(model.state.value.roomActiveSinceWallMs)
    }

    @Test
    fun calmHintsReachTheLinkStateAndAreNotAlarms() {
        connected()
        model.onEvent(LinkEvent.Hint("recovery_path_unavailable", true), clock.now)
        assertEquals(setOf(LinkHint.RECOVERY_PATH_UNAVAILABLE), model.state.value.link.hints)
        assertEquals(LinkPhase.CONNECTED, model.state.value.link.phase)
        assertTrue(sink.lost.isEmpty())
        model.onEvent(LinkEvent.Hint("recovery_path_unavailable", false), clock.now)
        assertTrue(model.state.value.link.hints.isEmpty())
        model.onEvent(LinkEvent.Hint("clock_skew", true), clock.now)
        model.reset()
        assertTrue(model.state.value.link.hints.isEmpty())
    }

    @Test
    fun theSecretAndTheMailboxEventsChangeNothingTheParentShows() {
        connected()
        val before = model.state.value
        model.onEvent(
            LinkEvent.ParentPinned(uniffi.guardedsleep_core.ParentSecret(ByteArray(32)), null),
            clock.now,
        )
        model.onEvent(LinkEvent.MailboxesUpdated(emptyList()), clock.now)
        assertEquals(before, model.state.value)
    }

    @Test
    fun neverQuietWhileDisconnected() {
        assertNull(model.state.value.quietSinceWallMs)
        st(LinkState.CONNECTING)
        assertNull(model.state.value.quietSinceWallMs)
        val since = connected()
        assertEquals(since, model.state.value.quietSinceWallMs)
        st(LinkState.RECONNECTING, level = 1)
        assertNull(model.state.value.quietSinceWallMs)
        assertEquals(1, model.state.value.link.level)
    }

    @Test
    fun quietRestartsWhenATalkEnds() {
        connected()
        clock.advance(2 * 60 * 60_000L)
        model.onEvent(LinkEvent.TalkChanged(TalkState.Ended(TalkEndReason.RELEASED)), clock.now)
        assertEquals(clock.wall, model.state.value.quietSinceWallMs)
    }

    @Test
    fun aTalkEndingDuringANoiseEventDoesNotMakeItQuiet() {
        connected()
        alert()
        assertNull(model.state.value.quietSinceWallMs)
        model.onEvent(LinkEvent.TalkChanged(TalkState.Ended(TalkEndReason.ALERT)), clock.now)
        assertTrue(model.state.value.noiseAlertActive)
        assertNull(model.state.value.quietSinceWallMs)
    }

    @Test
    fun aTalkEndingWhileTheMissedReportIsPendingDoesNotMakeTheOutageQuiet() {
        connected()
        outage(5)
        assertNull(model.state.value.quietSinceWallMs)
        model.onEvent(LinkEvent.TalkChanged(TalkState.Ended(TalkEndReason.RELEASED)), clock.now)
        assertNull(model.state.value.quietSinceWallMs)
        // Once the complete report arrives, quiet is earned again.
        model.onEvent(LinkEvent.MissedEvents(0u, 0.0, true, 5000u), clock.now)
        assertNotNull(model.state.value.quietSinceWallMs)
    }

    @Test
    fun theRunStartIsKeptUntilReset() {
        assertNull(model.state.value.monitoringSinceElapsedMs)
        clock.advance(1_000)
        val started = clock.elapsed
        model.runStarted(ElapsedMs(started))
        clock.advance(60_000)
        assertEquals(started, model.state.value.monitoringSinceElapsedMs)
        model.reset()
        assertNull(model.state.value.monitoringSinceElapsedMs)
    }

    @Test
    fun afterRecoveryQuietOnlyWithCompleteSummary() {
        val since = connected()
        outage(5)
        assertNull(model.state.value.quietSinceWallMs)
        model.onEvent(LinkEvent.MissedEvents(0u, 0.0, true, 5000u), clock.now)
        assertEquals(since, model.state.value.quietSinceWallMs)
        assertEquals(0, model.state.value.missed!!.count)
    }

    // spec: audio-monitoring/reconnected-after-the-baby-process-restarted
    @Test
    fun incompleteSummaryRestartsQuietAtReconnect() {
        connected()
        outage(5)
        val reconnect = clock.wall
        model.onEvent(LinkEvent.MissedEvents(0u, 0.0, false, 5000u), clock.now)
        assertEquals(reconnect, model.state.value.quietSinceWallMs)
        assertNull(model.state.value.missed!!.count)
    }

    @Test
    fun missingSummaryFallsBackAfterGrace() {
        connected()
        outage(5)
        val reconnect = clock.wall
        clock.advance(AlertPolicy.MISSED_EVENTS_GRACE_MS - 1)
        model.onTick(clock.now)
        assertNull(model.state.value.quietSinceWallMs)
        clock.advance(2)
        model.onTick(clock.now)
        assertEquals(reconnect, model.state.value.quietSinceWallMs)
    }

    /** A 90 s outage at level 2 that ended: the restored card shows its length. */
    private fun restoredAfterAnOutage() {
        connected()
        st(LinkState.RECONNECTING, 2)
        clock.advance(90_000)
        model.onEvent(LinkEvent.LinkRestored(90_000u), clock.now)
        st(LinkState.CONNECTED)
        assertEquals(90_000L, model.state.value.restoredAfterMs)
    }

    @Test
    fun restoredCardStaysUntilOkAndAnOutageReplacesIt() {
        restoredAfterAnOutage()
        assertTrue(sink.notices.any { it is Notice.LinkRestored })
        // The card never dismisses itself, however long the parent takes.
        clock.advance(10 * 60_000L)
        model.onTick(clock.now)
        assertEquals(90_000L, model.state.value.restoredAfterMs)
        model.dismissRestored()
        assertNull(model.state.value.restoredAfterMs)
    }

    @Test
    fun aNewDropWhileTheRestoredCardIsShownReplacesIt() {
        restoredAfterAnOutage()
        st(LinkState.RECONNECTING)
        assertNull(model.state.value.restoredAfterMs)
        assertNull(model.state.value.missed)
    }

    @Test
    fun linkLostAndStopNoticesReachTheSink() {
        connected()
        st(LinkState.RECONNECTING, 2, cause = "peer_absent")
        model.onEvent(LinkEvent.LinkLost(60_000u), clock.now)
        assertEquals(listOf(60_000L), sink.lost)
        assertEquals(2, sink.snapshots.last().level)
        st(LinkState.PEER_STOPPED)
        model.onEvent(LinkEvent.PeerStopped, clock.now)
        assertEquals(LinkPhase.PEER_STOPPED, model.state.value.link.phase)
        assertTrue(sink.notices.contains(Notice.PeerStopped))
        assertEquals(0, model.state.value.link.level)
    }

    @Test
    fun acknowledgeIsVisibleToTheSink() {
        connected()
        st(LinkState.RECONNECTING, 2)
        assertFalse(sink.snapshots.last().acknowledged)
        st(LinkState.RECONNECTING, 2, ack = clock.elapsed + 300_000)
        assertTrue(sink.snapshots.last().acknowledged)
    }

    @Test
    fun noiseEventsAndPause() {
        // spec: parent-alerts/baby-fusses-again-after-a-minute
        connected()
        alert()
        assertTrue(model.state.value.noiseAlertActive)
        assertNotNull(model.state.value.noiseSinceWallMs)
        val eventStart = model.state.value.noiseSinceWallMs
        assertEquals(NoiseKind.NEW, sink.noise.last().first)
        assertNull(model.state.value.quietSinceWallMs)
        clock.advance(60_000)
        alert(continued = true)
        assertEquals(NoiseKind.CONTINUE, sink.noise.last().first)
        assertEquals(eventStart, model.state.value.noiseSinceWallMs)

        model.onEvent(
            LinkEvent.PauseStarted(
                untilMs = (clock.now.value + 600_000L).toULong(),
                undoUntilMs = null,
            ),
            clock.now,
        )
        assertNotNull(model.state.value.pause)
        val raised = sink.noise.size
        alert(continued = true)
        assertEquals("a pause raises nothing", raised, sink.noise.size)
        assertEquals(true, effects.muted.last())
    }

    @Test
    fun aSoftAlertAfterAPauseEndRaisesTheAlertFromTheStartEventAlone() {
        // spec: noise-alerting (the core decides; a start without a following NoiseAlert is raised)
        connected()
        pauseFor600s()
        model.onEvent(LinkEvent.PauseEnded(PauseEndReason.DURATION), clock.now)
        val raised = sink.noise.size
        model.onEvent(LinkEvent.NoiseAlertStarted(2UL, true, false), clock.now)
        assertEquals("the start raises the alert", raised + 1, sink.noise.size)
    }

    @Test
    fun aNoiseReportDuringAPauseRaisesNothingBecauseNoAlertStarted() {
        connected()
        pauseFor600s()
        alert(eventId = 5UL, started = false)
        assertTrue("no start, no alert", sink.noise.isEmpty())
    }

    // spec: parent-alerts/gentle-alerts-banner
    @Test
    fun theOpenSoftWindowReachesTheContractAsAWallClockEnd() {
        connected()
        assertNull(model.state.value.softWindowUntilWallMs)
        model.onEvent(LinkEvent.SoftWindowOpened((clock.now.value + 300_000L).toULong()), clock.now)
        assertEquals(clock.wall + 300_000L, model.state.value.softWindowUntilWallMs)
    }

    // spec: parent-alerts/pause-during-the-gentle-window-shows-one-banner
    @Test
    fun aPauseInsideTheGentleWindowLeavesOnlyThePauseBanner() {
        // The core closes the window with its own event; the model follows, no platform rule.
        connected()
        model.onEvent(LinkEvent.SoftWindowOpened((clock.now.value + 300_000L).toULong()), clock.now)
        model.onEvent(LinkEvent.SoftWindowClosed, clock.now)
        pauseFor600s()
        assertNotNull(model.state.value.pause)
        assertNull(model.state.value.softWindowUntilWallMs)
        assertEquals("the stored end is cleared", 1, effects.softWindowsClosed)
    }

    private fun pauseFor600s() =
        model.onEvent(
            LinkEvent.PauseStarted(
                untilMs = (clock.now.value + 600_000L).toULong(),
                undoUntilMs = null,
            ),
            clock.now,
        )

    @Test
    fun noiseEndsWhenTheCoreSaysSo() {
        val since = connected()
        alert()
        assertTrue(model.state.value.noiseAlertActive)
        clock.advance(120_000)
        model.onTick(clock.now)
        assertTrue("the platform has no end rule of its own", model.state.value.noiseAlertActive)
        model.onEvent(LinkEvent.NoiseEnded(1UL, 1_000UL, 121_000UL, false), clock.now)
        assertFalse(model.state.value.noiseAlertActive)
        assertEquals(1, sink.ended)
        assertTrue(model.state.value.quietSinceWallMs!! >= since)
    }

    // spec: parent-alerts/noise-after-the-event-ended-failure
    @Test
    fun noiseAfterTheCoreEndedTheEventIsANewFullAlertEvenInsideTheOldJoinWindow() {
        connected()
        alert()
        clock.advance(120_000)
        model.onEvent(LinkEvent.NoiseEnded(1UL, 1_000UL, 121_000UL, false), clock.now)
        clock.advance(119_000) // inside the former 120 s Android join window
        alert(eventId = 2UL)
        assertEquals(NoiseKind.NEW, sink.noise.last().first)
        assertEquals("the alert alone starts no channel", 0, sink.vibrations)
    }

    // spec: parent-alerts/noise-just-before-the-event-ends
    @Test
    fun noiseJustBeforeTheEventEndsContinuesTheEventWithoutANewAlertOrVibration() {
        connected()
        alert()
        clock.advance(119_999)
        model.onTick(clock.now)
        alert(continued = true)
        assertEquals(NoiseKind.CONTINUE, sink.noise.last().first)
        assertEquals("a report starts no channel", 0, sink.vibrations)
    }

    @Test
    fun aRestartedModelTreatsTheFirstContinuedAlertAsARunningEvent() {
        connected()
        // Fresh model, the core's event already runs: the alert is flagged `continued`.
        // The model shows the running event; raising it is the core's call (a start), not the
        // model's.
        alert(eventId = 7UL, continued = true, started = false)
        assertTrue("no start seen, nothing raised", sink.noise.isEmpty())
        assertTrue("event active", model.state.value.noiseAlertActive)
        assertNotNull(model.state.value.noiseSinceWallMs)
    }

    @Test
    fun theQuietStartComesFromNoiseEndedNotFromThePlatformTimer() {
        connected()
        alert()
        clock.advance(121_000)
        // Last loud report 1 s into the event, ended 120 s later on the core's clock.
        model.onEvent(LinkEvent.NoiseEnded(1UL, 1_000UL, 121_000UL, false), clock.now)
        assertFalse(model.state.value.noiseAlertActive)
        assertEquals(clock.wall - 120_000L, model.state.value.quietSinceWallMs)
    }

    @Test
    fun theModelStartsNoNewEventByItsOwnTimerWhenTheCoreSaysContinued() {
        connected()
        alert()
        repeat(36) {
            clock.advance(10_000)
            model.onEvent(LinkEvent.PeerHeartbeat(1u, 0.9, true), clock.now)
            model.onTick(clock.now)
        }
        // 360 s later the core still runs the event (loud heartbeats): the model follows it.
        alert(continued = true)
        assertEquals(NoiseKind.CONTINUE, sink.noise.last().first)
        assertEquals(1, sink.noise.count { it.first == NoiseKind.NEW })
    }

    @Test
    fun aProbeLeavesTheSoundHistoryAndTheNoiseEventAlone() {
        connected()
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, true), clock.now)
        alert(probe = true)
        val s = model.state.value
        assertTrue(s.noiseIsTest)
        assertEquals(1, effects.tests)
        // Not a detected sound: no last sound, no running event, no event start time.
        assertEquals(null, s.lastSound)
        assertFalse(s.noiseAlertActive)
        assertEquals(null, s.noiseSinceWallMs)
        // It still runs the real alert chain, once, as a test.
        assertEquals(listOf(Pair(NoiseKind.NEW, true)), sink.noise)
        // The core ends the test by itself; the notification stops, no missed alert is left.
        clock.advance(18_000)
        model.onEvent(LinkEvent.NoiseEnded(1UL, 0UL, 18_000UL, false), clock.now)
        assertEquals(emptyList<Notice>(), sink.notices)
        assertFalse(model.state.value.noiseIsTest)
        assertEquals(1, sink.ended)
        assertEquals(null, model.state.value.lastSound)
    }

    @Test
    fun aRealAlertDuringATestRaisesAsUsual() {
        connected()
        alert(probe = true)
        alert()
        val s = model.state.value
        assertTrue(s.noiseAlertActive)
        assertFalse(s.noiseIsTest)
        assertTrue(s.lastSound != null)
        assertEquals(Pair(NoiseKind.NEW, false), sink.noise.last())
    }

    @Test
    fun listenRulesAndLimit() {
        assertFalse(model.setListen(ListenMode.ON, clock.now))
        connected()
        assertTrue(model.setListen(ListenMode.ON, clock.now))
        clock.advance(AlertPolicy.LISTEN_MAX_MS)
        model.onTick(clock.now)
        assertEquals(ListenMode.OFF, model.state.value.listen)
        assertEquals(1, effects.listenStopped)
    }

    @Test
    fun theListenLimitMutesTheRemoteAudioAtOnce() {
        connected()
        assertTrue(model.setListen(ListenMode.ON, clock.now))
        assertEquals(false, effects.muted.last())
        clock.advance(AlertPolicy.LISTEN_MAX_MS)
        model.onTick(clock.now)
        assertEquals(true, effects.muted.last())
    }

    @Test
    fun webBabyStatusIsUnknownNotAlarming() {
        connected()
        val web =
            uniffi.guardedsleep_core.DeviceStatus(
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                emptyList(),
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
            )
        model.onEvent(LinkEvent.PeerStatus(web), clock.now)
        assertTrue(model.state.value.peer.isWebClient)
    }

    @Test
    fun stalePairingHintAfterTenMinutesOfAbsence() {
        st(LinkState.CONNECTING)
        st(LinkState.CONNECTING, 2, cause = "peer_absent")
        clock.advance(9 * 60_000)
        model.onTick(clock.now)
        assertFalse(model.state.value.link.stalePairingHint)
        clock.advance(61_000)
        model.onTick(clock.now)
        assertTrue(model.state.value.link.stalePairingHint)
        st(LinkState.CONNECTING, 2, cause = "server_unreachable")
        assertFalse(model.state.value.link.stalePairingHint)
    }

    @Test
    fun failedAfterConnectedReachesSinkAsWasConnected() {
        connected()
        st(LinkState.FAILED_NEEDS_USER)
        assertTrue(sink.snapshots.last().wasConnected)
    }
}
