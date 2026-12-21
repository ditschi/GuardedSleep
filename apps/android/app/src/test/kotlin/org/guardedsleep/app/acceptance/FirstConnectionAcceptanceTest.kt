package org.guardedsleep.app.acceptance

import kotlin.time.Duration
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The tone chain before the first connection (`connection-status`), at the parent device. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class FirstConnectionAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        world = pairedAndConnectedWithMicrophone(tmp.newFolder("phones"))
    }

    @After fun tearDown() = world.close()

    /** Dad starts the parent device while the baby device is not running. */
    private fun dadStartsWithoutTheBabyDevice() {
        world.parent.stops()
        world.passes(5.seconds)
        world.baby.isKilled()
        world.parent.starts()
    }

    private val softOffsets: List<Duration> =
        (15..120 step 15).map { it.seconds } + (150..270 step 30).map { it.seconds }

    // spec: connection-status/dad-forgot-the-baby-device
    @Test
    fun softTonesAndTheNotificationWhileTheBabyDeviceIsNotRunning() {
        dadStartsWithoutTheBabyDevice()
        world.passes(290.seconds)
        world.parent.hasHeardSoftTonesAt(softOffsets)
        world.parent.seesNotConnectedNotification()
        world.parent.seesLevel(1)
        world.parent.hasNoAlarm()
    }

    // spec: connection-status/urgent-tone-and-prompt-at-5-minutes
    @Test
    fun theUrgentToneAndThePromptComeAtFiveMinutes() {
        dadStartsWithoutTheBabyDevice()
        world.passes(310.seconds)
        world.parent.hasHeardUrgentTonesAt(listOf(300.seconds))
        world.parent.hasRaisedThePrompt(1)
    }

    // spec: connection-status/prompt-as-heads-up-and-card
    @Test
    fun thePromptIsAHeadsUpAndACardOnTheMonitorScreen() {
        dadStartsWithoutTheBabyDevice()
        world.passes(290.seconds)
        world.parent.seesNoPrompt()
        world.passes(20.seconds)
        world.parent.hasRaisedThePrompt(1)
        world.parent.seesPrompt()
    }

    // spec: connection-status/hint-with-the-prompt
    // spec: connection-status/no-hint-before-the-prompt
    @Test
    fun theHintToTheBabyDeviceRidesWithThePromptAtFiveMinutes() {
        dadStartsWithoutTheBabyDevice()
        world.passes(4.minutes)
        world.parent.seesNoPrompt()
        world.passes(1.minutes)
        world.parent.seesPrompt()
    }

    // spec: connection-status/urgent-tone-repeats-until-an-action
    @Test
    fun theUrgentToneRepeatsEveryHalfMinuteUntilAnAction() {
        dadStartsWithoutTheBabyDevice()
        world.passes(400.seconds)
        world.parent.hasHeardUrgentTonesAt(
            listOf(300.seconds, 330.seconds, 360.seconds, 390.seconds)
        )
    }

    // spec: connection-status/keep-trying-restarts-the-chain
    @Test
    fun keepTryingStartsTheChainAgain() {
        dadStartsWithoutTheBabyDevice()
        world.passes(320.seconds)
        world.parent.keepsTrying()
        world.passes(40.seconds)
        world.parent.hasHeardSoftTonesAt(listOf(15.seconds, 30.seconds))
        world.parent.seesNoPrompt()
        world.passes(270.seconds)
        world.parent.hasRaisedThePrompt(2)
    }

    // spec: connection-status/keep-trying-keeps-the-orange-state
    @Test
    fun keepTryingKeepsTheOrangeStateAndTheOutageClock() {
        dadStartsWithoutTheBabyDevice()
        world.passes(320.seconds)
        world.parent.keepsTrying()
        world.passes(5.seconds)
        world.parent.seesLevel(1)
        world.parent.seesOutageSinceStart()
        world.parent.seesNotConnectedNotification()
    }

    // spec: connection-status/stop-monitoring-from-the-prompt
    @Test
    fun stopMonitoringFromThePromptEndsTheChain() {
        dadStartsWithoutTheBabyDevice()
        world.passes(310.seconds)
        world.parent.tapsStopOnThePrompt()
        world.passes(60.seconds)
        world.parent.seesNoNotConnectedNotification()
        world.parent.seesNoPrompt()
    }

    // spec: connection-status/chain-ends-on-stop
    @Test
    fun noToneSoundsAfterTheParentStops() {
        dadStartsWithoutTheBabyDevice()
        world.passes(540.seconds)
        world.parent.stops()
        val heard = world.parent.chainTonesHeard()
        world.passes(300.seconds)
        check(world.parent.chainTonesHeard() == heard) { "a chain tone sounded after the stop" }
        world.parent.seesNoNotConnectedNotification()
    }

    // spec: connection-status/help-before-the-first-connection
    @Test
    fun theTroubleshooterOpensWithThePeerAbsentCause() {
        dadStartsWithoutTheBabyDevice()
        world.passes(120.seconds)
        world.parent.seesCause(CauseHint.PEER_ABSENT)
    }

    // spec: connection-status/baby-device-started-later
    @Test
    fun theBabyDeviceStartedLaterEndsTheChainWithTheChime() {
        dadStartsWithoutTheBabyDevice()
        world.passes(420.seconds)
        world.parent.seesPrompt()
        world.baby.restarts()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 120.seconds)
        world.parent.hasHeardTheConnectedChime(1)
        world.parent.seesNoNotConnectedNotification()
        world.parent.seesNoPrompt()
    }

    // spec: connection-status/chain-ends-on-connect
    @Test
    fun noToneSoundsAfterTheConnection() {
        dadStartsWithoutTheBabyDevice()
        world.passes(420.seconds)
        world.baby.restarts()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 120.seconds)
        val heard = world.parent.chainTonesHeard()
        world.passes(400.seconds)
        check(world.parent.chainTonesHeard() == heard) {
            "a chain tone sounded after the connection"
        }
        world.parent.hasRaisedThePrompt(1)
        world.parent.hasHeardTheConnectedChime(1)
    }

    // spec: connection-status/calm-start
    @Test
    fun aStartWithARunningBabyDeviceGivesTheChimeAndNoTonesBefore() {
        world.parent.stops()
        world.passes(5.seconds)
        world.parent.starts()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 60.seconds)
        world.parent.hasHeardTheConnectedChime(1)
        world.parent.hasHeardSoftTonesAt(emptyList())
    }

    // spec: connection-status/all-clear-after-a-loss
    @Test
    fun theChimeAnnouncesTheEndOfAnOutage() {
        world.baby.losesNetwork(40.seconds)
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 60.seconds)
        world.parent.hasHeardTheConnectedChime(1)
    }

    // spec: connection-status/baby-device-never-plays-it
    @Test
    fun theBabyDeviceNeverPlaysAChainTone() {
        dadStartsWithoutTheBabyDevice()
        world.passes(100.seconds)
        world.baby.restarts()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 120.seconds)
        world.baby.hasHeardNothing()
    }
}
