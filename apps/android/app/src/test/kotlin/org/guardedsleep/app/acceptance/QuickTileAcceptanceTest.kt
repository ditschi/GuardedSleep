package org.guardedsleep.app.acceptance

import java.io.File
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

/** The Quick Settings tap on a real parent core (`parent-alerts` "Pause from the tile"). */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class QuickTileAcceptanceTest {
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
    }

    @After fun tearDown() = world.close()

    // spec: parent-alerts/tap-pauses-for-10-minutes
    @Test
    fun aTapPausesForTenMinutesWithAnEightSecondUndo() {
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesPauseFor(10.minutes)
        world.parent.seesUndoFor(8.seconds)
    }

    // spec: parent-alerts/tap-pauses-for-10-minutes
    @Test
    fun withAScreenReaderTheUndoStaysThirtySeconds() {
        world.parent.tapsQuickSettingsTile(screenReader = true)
        world.passes(0.seconds)
        world.parent.seesUndoFor(30.seconds)
    }

    // spec: parent-alerts/tap-during-a-pause
    @Test
    fun aTapDuringAPauseOpensTheAppAndKeepsThePause() {
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesPauseFor(10.minutes)
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesAppOpened()
        world.parent.seesPauseFor(10.minutes)
    }

    // spec: parent-alerts/tap-on-the-lock-screen
    @Test
    fun aTapOnTheLockScreenPausesOnlyAfterTheUnlock() {
        world.parent.locksScreen()
        world.parent.tapsQuickSettingsTile()
        world.passes(0.seconds)
        world.parent.seesNoPause()
        world.parent.unlocks()
        world.passes(0.seconds)
        world.parent.seesPauseFor(10.minutes)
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

    // spec: parent-alerts/tap-without-a-parent-session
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
