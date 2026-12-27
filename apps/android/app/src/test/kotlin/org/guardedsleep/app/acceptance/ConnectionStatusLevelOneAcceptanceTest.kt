package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.ui.model.LinkPhase
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * What the parent monitor is fed while the level 1 tint shows (`connection-status` "Level 1 tints
 * the monitor"): the stage, the outage time, the controls that are off and what keeps running. The
 * colours themselves are proven by `LevelOneMonitorTests`.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ConnectionStatusLevelOneAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        world = pairedAndConnectedWithMicrophone(tmp.newFolder("phones"))
    }

    @After fun tearDown() = world.close()

    private fun theLinkDropsFor25Seconds() {
        world.baby.networkDown()
        world.passes(25.seconds)
    }

    // spec: connection-status/outage-reaches-level-1
    @Test
    fun after25SecondsTheMonitorIsAtLevel1WithoutASound() {
        theLinkDropsFor25Seconds()
        world.parent.seesTheWarningStage()
        world.parent.seesTheOutageFor(25.seconds)
        world.parent.cannotListenOrTalk()
        world.parent.hasNoAlarm()
    }

    // spec: connection-status/outage-reaches-level-2
    @Test
    fun after70SecondsTheFullScreenAlarmTakesOver() {
        theLinkDropsFor25Seconds()
        world.passes(45.seconds)
        world.parent.seesLevel(2)
    }

    // spec: connection-status/link-back-during-level-1
    @Test
    fun aLinkBackAfter40SecondsLeavesLevel1AndSaysSo() {
        theLinkDropsFor25Seconds()
        world.passes(15.seconds)
        world.baby.networkUp()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 30.seconds)
        world.parent.seesLevel(0)
        world.parent.seesLinkRestored()
        world.parent.hasNoAlarm()
    }

    // spec: connection-status/never-connected-in-this-run
    @Test
    fun aRunThatNeverConnectedReachesTheSameStage() {
        world.parent.stops()
        world.passes(1.minutes)
        world.baby.isKilled()
        world.parent.starts()
        world.passes(25.seconds)
        world.parent.sees(LinkPhase.CONNECTING)
        world.parent.seesTheWarningStage()
    }

    // spec: connection-status/quiet-runs-when-level-1-starts
    @Test
    fun aRunningQuietStaysOnWhenLevel1Starts() {
        world.parent.startsQuiet()
        world.passes(2.seconds)
        theLinkDropsFor25Seconds()
        world.parent.seesTheWarningStage()
        world.parent.seesQuietRunning()
    }
}
