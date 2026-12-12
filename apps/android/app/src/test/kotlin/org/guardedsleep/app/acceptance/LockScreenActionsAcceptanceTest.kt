package org.guardedsleep.app.acceptance

import java.io.File
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.TalkUi
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * What the parent phone does with the keyguard up (`lock-screen-status` "Pause and talk work
 * without an unlock", `talk-back` "Talk only while unlocked and in front"), on real cores. The
 * keyguard and the monitor-over-keyguard flag are the fixture's `TalkGate` stand-in for what
 * `AppGraph` reads from the system.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class LockScreenActionsAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        org.robolectric.Shadows.shadowOf(
                androidx.test.core.app.ApplicationProvider.getApplicationContext<
                    android.app.Application
                >()
            )
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
        world = Acceptance.pairedAndConnected(File(tmp.root, "phones").also { it.mkdirs() })
        // The talk button is unavailable (muted) while the parent does not listen.
        world.parent.listens()
        world.passes(0.milliseconds)
    }

    @After
    fun tearDown() {
        if (this::world.isInitialized) world.close()
    }

    private fun talkState() = world.parent.me.parent.value.talk

    private fun assertTalkRequested() {
        world.passes(0.milliseconds)
        val state = talkState()
        assertTrue(
            "the parent sent no talk request, talk is $state",
            state == TalkUi.Requesting || state is TalkUi.Talking,
        )
    }

    private fun assertNoTalkRequest() {
        world.passes(0.milliseconds)
        assertEquals(TalkUi.Idle, talkState())
    }

    // spec: lock-screen-status/pause-on-the-locked-phone
    @Test
    fun pauseOnTheLockedPhoneNeedsNoUnlockAndEndPauseNeitherUndo() {
        world.parent.locksThePhone()
        world.parent.showsMonitorOverKeyguard()
        world.parent.pauses(10.minutes)
        world.passes(0.milliseconds)
        world.parent.seesPauseFor(10.minutes)
        world.parent.me.endPause()
        world.passes(0.milliseconds)
        world.parent.seesNoPause()
        world.parent.pauses(10.minutes)
        world.parent.me.undoPause()
        world.passes(0.milliseconds)
        world.parent.seesNoPause()
    }

    // spec: lock-screen-status/talk-on-the-locked-phone
    @Test
    fun aHoldOnTheMonitorOverTheKeyguardStartsATalk() {
        world.parent.locksThePhone()
        world.parent.showsMonitorOverKeyguard()
        world.parent.talks()
        world.passes(500.milliseconds)
        assertTalkRequested()
    }

    // spec: talk-back/screen-reader-on-the-monitor-over-the-lock-screen
    // The screen-reader action "Start talking" calls the same `setTalk(true)` as the hold, so the
    // controller seam cannot tell the two paths apart; the node-level action is in
    // `TalkScreenReaderTests`.
    @Test
    fun startTalkingOnTheMonitorOverTheKeyguardStartsATalk() {
        world.parent.locksThePhone()
        world.parent.showsMonitorOverKeyguard()
        world.parent.talks()
        assertTalkRequested()
    }

    // spec: talk-back/locked-parent-device-failure
    @Test
    fun aHoldOnTheLockedPhoneWithoutTheMonitorSendsNoTalkRequest() {
        world.parent.locksThePhone()
        world.parent.talks()
        world.passes(500.milliseconds)
        assertNoTalkRequest()
    }

    // spec: talk-back/locked-device-with-a-screen-reader-failure
    @Test
    fun startTalkingOnTheLockedPhoneWithoutTheMonitorSendsNoTalkRequest() {
        world.parent.locksThePhone()
        world.parent.talks()
        assertNoTalkRequest()
    }

    // spec: lock-screen-status/locked-pause-does-not-hide-link-loss-failure
    @Test
    fun aPauseStartedOnTheLockedPhoneDoesNotSilenceTheConnectionAlarm() {
        world.parent.locksThePhone()
        world.parent.showsMonitorOverKeyguard()
        world.parent.pauses(10.minutes)
        world.baby.isKilled()
        world.passes(1.hours)
        world.parent.hasLinkLostAlarm()
    }
}
