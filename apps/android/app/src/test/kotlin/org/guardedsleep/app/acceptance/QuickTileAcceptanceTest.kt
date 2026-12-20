package org.guardedsleep.app.acceptance

import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The Quick Settings tap on a real parent core (`parent-alerts` "Quiet from the tile"). */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class QuickTileAcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        world = pairedAndConnectedWithMicrophone(tmp.root.resolve("phones"))
    }

    @After fun tearDown() = world.close()

    // spec: parent-alerts/tap-starts-quiet-for-10-minutes
    @Test
    fun aTapStartsQuietForTenMinutesWithNoUndo() {
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesQuietUntil(10.minutes)
        world.parent.seesNoUndo()
    }

    // spec: parent-alerts/tap-starts-quiet-for-10-minutes
    @Test
    fun withAScreenReaderThereIsStillNoUndo() {
        world.parent.tapsQuickSettingsTile(screenReader = true)
        world.passes(0.seconds)
        world.parent.seesQuietUntil(10.minutes)
        world.parent.seesNoUndo()
    }

    // spec: parent-alerts/tap-during-quiet
    @Test
    fun aTapDuringQuietOpensTheAppAndKeepsQuiet() {
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesQuietUntil(10.minutes)
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesAppOpened()
        world.parent.seesQuietUntil(10.minutes)
    }

    // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
    @Test
    fun theQuietChipEndsAQuietThatTheTileStartedAndNothingFollows() {
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.endsQuiet()
        world.passes(0.seconds)
        world.parent.seesNoQuiet()
    }

    // spec: parent-alerts/tap-on-the-lock-screen-starts-nothing
    @Test
    fun aTapOnTheLockScreenStartsQuietOnlyAfterTheUnlock() {
        world.parent.locksScreen()
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesNoQuiet()
        world.parent.unlocks()
        world.passes(0.seconds)
        world.parent.seesQuietUntil(10.minutes)
        world.parent.seesNoUndo()
    }

    // spec: lock-screen-status/tile-still-asks-for-the-unlock
    @Test
    fun overTheLockScreenTheTileStillWaitsForTheUnlock() {
        world.parent.locksThePhone()
        world.parent.showsMonitorOverKeyguard()
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesNoPause()
        world.parent.cancelsTheUnlock()
        world.passes(0.seconds)
        world.parent.seesNoPause()
    }

    // spec: parent-alerts/tap-without-a-parent-session-starts-nothing
    @Test
    fun aTapWithoutAParentSessionStartsNothingAndOpensTheApp() {
        world.parent.stops()
        world.passes(0.seconds)
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesNoPause()
        world.parent.seesAppOpened()
    }
}
