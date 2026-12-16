package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.BabyModel
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.NoisePause
import org.guardedsleep.app.ui.model.TalkDeny
import org.guardedsleep.app.ui.model.TalkEnd
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.AlertChannel
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.PlaybackResult
import uniffi.guardedsleep_core.TalkAudible
import uniffi.guardedsleep_core.TalkDenyReason
import uniffi.guardedsleep_core.TalkEndReason
import uniffi.guardedsleep_core.TalkState
import uniffi.guardedsleep_core.TalkStatus
import uniffi.guardedsleep_core.Talker

class TalkModelTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val effects = RecordingEffects()
    private val model = ParentModel(clock, sink, effects) { 0.12 }
    private val ui
        get() = model.state.value

    private fun connected() {
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
    }

    private fun peer(
        talk: TalkStatus? = TalkStatus.ON,
        talker: Talker? = Talker.NONE,
        retry: ULong? = null,
        audible: TalkAudible? = null,
    ) =
        LinkEvent.PeerStatus(
            DeviceStatus(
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
                talk,
                talker,
                null,
                retry,
                audible,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
            )
        )

    private fun talk(s: TalkState) = model.onEvent(LinkEvent.TalkChanged(s), clock.now)

    @Test
    fun theCoresTalkStatesReachTheButton() {
        connected()
        assertEquals(TalkUi.Idle, ui.talk)
        talk(TalkState.Requesting)
        assertEquals(TalkUi.Requesting, ui.talk)
        assertTrue(model.talkActive())
        talk(TalkState.Talking(clock.elapsed.toULong() + 30_000u))
        assertEquals(TalkUi.Talking(clock.elapsed + 30_000), ui.talk)
        talk(TalkState.Ended(TalkEndReason.LIMIT))
        assertEquals(TalkUi.Idle, ui.talk)
        assertEquals(TalkEnd.LIMIT, ui.talkEnd)
        assertFalse(model.talkActive())
    }

    @Test
    fun anOwnMicrophoneThatStaysSilentForTwoSecondsRaisesTheHintUntilSoundOrTheEnd() {
        connected()
        model.onTalkMicLevel(0.0, clock.now)
        assertFalse(ui.talkMicSilent)
        talk(TalkState.Talking(clock.elapsed.toULong() + 30_000u))
        model.onTalkMicLevel(0.0, clock.now)
        clock.advance(1_900)
        model.onTalkMicLevel(0.001, clock.now)
        assertFalse(ui.talkMicSilent)
        clock.advance(100)
        model.onTalkMicLevel(0.001, clock.now)
        assertTrue(ui.talkMicSilent)
        // Sound clears it and the count starts over.
        model.onTalkMicLevel(0.2, clock.now)
        assertFalse(ui.talkMicSilent)
        clock.advance(2_000)
        model.onTalkMicLevel(0.0, clock.now)
        assertFalse(ui.talkMicSilent)
        clock.advance(2_000)
        model.onTalkMicLevel(0.0, clock.now)
        assertTrue(ui.talkMicSilent)
        // The end of the talk drops the hint.
        talk(TalkState.Ended(TalkEndReason.RELEASED))
        assertFalse(ui.talkMicSilent)
    }

    @Test
    fun aDenialCarriesItsReasonAndRetryAndFadesAfterAWhile() {
        connected()
        talk(TalkState.Denied(TalkDenyReason.Cooldown(12_000u)))
        assertEquals(TalkUi.Denied(TalkDeny.BUDGET, clock.elapsed + 12_000), ui.talk)
        talk(TalkState.Denied(null))
        assertEquals(TalkUi.Denied(TalkDeny.UNKNOWN), ui.talk)
        clock.advance(9_000)
        model.onTick(clock.now)
        assertEquals(TalkUi.Idle, ui.talk)
    }

    // spec: talk-back/budget-used-up
    @Test
    fun aBudgetDenialAndAnOldBabysCooldownDenialAreOneWaitWithTheirRetryTime() {
        connected()
        talk(TalkState.Denied(TalkDenyReason.Budget(30_000u)))
        assertEquals(TalkUi.Denied(TalkDeny.BUDGET, clock.elapsed + 30_000), ui.talk)
        talk(TalkState.Denied(TalkDenyReason.Cooldown(12_000u)))
        assertEquals(TalkUi.Denied(TalkDeny.BUDGET, clock.elapsed + 12_000), ui.talk)
    }

    @Test
    fun anEndReasonAndADenialStayForEightSeconds() {
        connected()
        talk(TalkState.Ended(TalkEndReason.NO_ANSWER))
        clock.advance(7_999)
        model.onTick(clock.now)
        assertEquals(TalkEnd.NO_ANSWER, ui.talkEnd)
        clock.advance(1)
        model.onTick(clock.now)
        assertNull(ui.talkEnd)
        talk(TalkState.Denied(TalkDenyReason.Off))
        clock.advance(7_999)
        model.onTick(clock.now)
        assertEquals(TalkUi.Denied(TalkDeny.OFF), ui.talk)
        clock.advance(1)
        model.onTick(clock.now)
        assertEquals(TalkUi.Idle, ui.talk)
    }

    @Test
    fun aReleaseOrAStopStartsNoNoticeTimer() {
        connected()
        // The screen words neither reason; the value stays until the next press, as on the web.
        talk(TalkState.Ended(TalkEndReason.RELEASED))
        clock.advance(60_000)
        model.onTick(clock.now)
        assertEquals(TalkEnd.RELEASED, ui.talkEnd)
        talk(TalkState.Ended(TalkEndReason.STOPPED))
        clock.advance(60_000)
        model.onTick(clock.now)
        assertEquals(TalkEnd.STOPPED, ui.talkEnd)
    }

    @Test
    fun theUnconfirmedLineStaysUntilTheNextPress() {
        connected()
        model.onEvent(LinkEvent.TalkPlayback(PlaybackResult.UNCONFIRMED), clock.now)
        talk(TalkState.Ended(TalkEndReason.RELEASED))
        clock.advance(10 * 60_000)
        model.onTick(clock.now)
        assertTrue(ui.talkUnconfirmed)
        talk(TalkState.Requesting)
        assertFalse(ui.talkUnconfirmed)
    }

    @Test
    fun theButtonIsUnavailableBeforeThePressWithTheReason() {
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        assertEquals(TalkUi.Unavailable(TalkUnavailable.NOT_CONNECTED), ui.talk)
        connected()
        model.onEvent(peer(talk = TalkStatus.OFF), clock.now)
        assertEquals(TalkUi.Unavailable(TalkUnavailable.OFF), ui.talk)
        model.onEvent(peer(talk = TalkStatus.MUTED), clock.now)
        assertEquals(TalkUi.Unavailable(TalkUnavailable.MUTED), ui.talk)
        model.onEvent(peer(talk = TalkStatus.UNSUPPORTED), clock.now)
        assertEquals(TalkUi.Unavailable(TalkUnavailable.UNSUPPORTED), ui.talk)
        model.onEvent(peer(talker = Talker.OTHER), clock.now)
        assertEquals(TalkUi.Unavailable(TalkUnavailable.OTHER_TALKING), ui.talk)
        model.onEvent(peer(retry = 9_000u), clock.now)
        assertEquals(
            TalkUi.Unavailable(TalkUnavailable.COOLDOWN, clock.elapsed + 9_000),
            ui.talk,
        )
        model.onEvent(peer(), clock.now)
        assertEquals(TalkUi.Idle, ui.talk)
    }

    // spec: audio-monitoring/other-parent-during-a-talk
    @Test
    fun theNoisePauseNamesWhoTalks() {
        connected()
        model.onEvent(LinkEvent.NoisePaused(true), clock.now)
        assertEquals(NoisePause.OTHER, ui.noisePause)
        talk(TalkState.Requesting)
        assertEquals(NoisePause.YOU, ui.noisePause)
        talk(TalkState.Ended(TalkEndReason.RELEASED))
        model.onEvent(LinkEvent.NoisePaused(false), clock.now)
        assertNull(ui.noisePause)
    }

    @Test
    fun theUnconfirmedResultAndTheWarningStreakAreShownAndReset() {
        connected()
        model.onEvent(LinkEvent.TalkPlayback(PlaybackResult.UNCONFIRMED), clock.now)
        assertTrue(ui.talkUnconfirmed)
        model.talkPressed()
        assertFalse(ui.talkUnconfirmed)
        model.onEvent(peer(audible = TalkAudible.UNCERTAIN), clock.now)
        assertTrue(ui.talkAudibleUncertain)
    }

    @Test
    fun theListenAfterATalkStartsAndEndsWithTheCoresEvents() {
        connected()
        model.onEvent(LinkEvent.ListenChanged(true), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 90_000u), clock.now)
        // The end is the core's own clock; the platform adds nothing.
        assertEquals(90_000L, ui.afterTalkListenUntilElapsedMs)
        model.onEvent(LinkEvent.ListenChanged(false), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenEnded, clock.now)
        assertNull(ui.afterTalkListenUntilElapsedMs)
    }

    // spec: talk-back/parent-fell-asleep-after-talking-failure
    @Test
    fun theCoresAlertChainAtTheEndOfTheListenRaisesTheAlertAgainAndPlaysFromStepZero() {
        connected()
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, false), clock.now)
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, false), clock.now)
        model.onEvent(LinkEvent.ListenChanged(true), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 90_000u), clock.now)
        assertEquals(1, sink.fullNoiseAlerts)
        // The listen ends while the child still cries: the core starts the chain again.
        model.onEvent(LinkEvent.ListenChanged(false), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenEnded, clock.now)
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, false), clock.now)
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, true), clock.now)
        model.onEvent(LinkEvent.AlertChannelDue(1UL, AlertChannel.SOUND), clock.now)
        model.onEvent(LinkEvent.AlertToneDue(1UL, 0u), clock.now)
        model.onEvent(LinkEvent.AlertVolumeStep(1UL, 0u), clock.now)
        assertEquals("the alert screen comes up again", 2, sink.fullNoiseAlerts)
        assertEquals("tone:0", effects.alertPlayed.first())
        assertEquals(ListenMode.OFF, ui.listen)
    }

    // spec: talk-back/parent-fell-asleep-after-talking-failure
    @Test
    fun aRepeatedStartOfOneEventRaisesOneMoreAlertAndTheFollowingNoiseRaisesNone() {
        connected()
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, false), clock.now)
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, false), clock.now)
        model.onEvent(LinkEvent.NoiseAlertStarted(1UL, false, false), clock.now)
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, true), clock.now)
        model.onEvent(LinkEvent.NoiseAlert(0.4, false, 1UL, true), clock.now)
        // One alert per start of the chain; the noise that goes on adds none.
        assertEquals(2, sink.fullNoiseAlerts)
    }

    // spec: talk-back/talk-again-while-listening
    @Test
    fun theReleaseOfARePressRestartsTheSixtySeconds() {
        connected()
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 90_000u), clock.now)
        model.talkPressed()
        talk(TalkState.Talking(untilMs = 100_000u))
        assertNull(ui.afterTalkListenUntilElapsedMs)
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 170_000u), clock.now)
        assertEquals(170_000L, ui.afterTalkListenUntilElapsedMs)
    }

    // spec: talk-back/end-of-the-listen-is-felt
    @Test
    fun theCoresEndEventClosesTheWindowAndPulsesOnce() {
        connected()
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 90_000u), clock.now)
        model.onEvent(LinkEvent.ListenChanged(false), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenEnded, clock.now)
        assertNull(ui.afterTalkListenUntilElapsedMs)
        assertEquals(1, sink.pulses)
        assertEquals(0, sink.vibrations)
    }

    // spec: talk-back/locked-phone-keeps-listening
    // The platform has no screen-lock hook for the listen: the only lifecycle path (the screen's
    // interrupt effect) ends a talk in progress, never the listen, and the window is the core's.
    @Test
    fun aLockedPhoneKeepsTheAfterTalkListenUntilTheCoresEnd() {
        connected()
        model.onEvent(LinkEvent.ListenChanged(true), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 61_000u), clock.now)
        clock.advance(30_000)
        // The lock only stops a talk that is going on; none is.
        assertFalse(model.talkActive())
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        assertEquals(61_000L, ui.afterTalkListenUntilElapsedMs)
        assertEquals(0, effects.listenStopped)
        clock.advance(30_000)
        model.onEvent(LinkEvent.ListenChanged(false), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenEnded, clock.now)
        assertNull(ui.afterTalkListenUntilElapsedMs)
        assertEquals(1, sink.pulses)
    }

    // spec: talk-back/stop-the-after-talk-listen
    @Test
    fun stopClosesTheWindowAtOnceWithoutAPulse() {
        connected()
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 90_000u), clock.now)
        model.setListen(ListenMode.OFF, clock.now)
        assertNull(ui.afterTalkListenUntilElapsedMs)
        assertEquals(0, sink.pulses)
    }

    // spec: talk-back/parent-was-already-listening
    @Test
    fun noAfterTalkWindowOpensWhileTheParentIsAlreadyListening() {
        connected()
        model.setListen(ListenMode.ON, clock.now)
        model.onEvent(LinkEvent.ListenChanged(true), clock.now)
        assertNull(ui.afterTalkListenUntilElapsedMs)
    }

    // spec: talk-back/keep-listening
    @Test
    fun keepListeningClosesTheAfterTalkWindowAndTurnsListenOn() {
        connected()
        model.onEvent(LinkEvent.ListenChanged(true), clock.now)
        model.onEvent(LinkEvent.AfterTalkListenStarted(untilMs = 90_000u), clock.now)
        model.setListen(ListenMode.ON, clock.now)
        assertNull(ui.afterTalkListenUntilElapsedMs)
        assertEquals(ListenMode.ON, ui.listen)
    }

    @Test
    fun thePermissionStepIsTrackedAndAPressClearsTheLastResult() {
        connected()
        model.setTalkPermission(TalkPermission.NEEDED)
        assertEquals(TalkPermission.NEEDED, ui.talkPermission)
        talk(TalkState.Ended(TalkEndReason.NO_ANSWER))
        model.talkPressed()
        assertNull(ui.talkEnd)
    }

    @Test
    fun theBabyShowsTheIndicatorAndKeepsTheLastTalkLocally() {
        val baby = BabyModel(clock)
        baby.onEvent(LinkEvent.ParentConnected("Pixel 8"), clock.now)
        baby.onEvent(LinkEvent.TalkActive(true, 0u), clock.now)
        assertTrue(baby.state.value.parentTalking)
        clock.advance(12_000)
        val endWall = clock.wall
        baby.onEvent(LinkEvent.TalkActive(false, 12_000u), clock.now)
        assertFalse(baby.state.value.parentTalking)
        val last = baby.state.value.lastTalk!!
        assertEquals("Pixel 8", last.name)
        assertEquals(12_000, last.durationMs)
        // The time is the talk's start, not its end.
        assertEquals(endWall - 12_000, last.atWallMs)
    }
}
