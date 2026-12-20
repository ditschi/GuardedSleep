package org.guardedsleep.app

import androidx.datastore.preferences.core.longPreferencesKey
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * A pause that survives an app restart is handed to the core as `RestorePause`
 * (`one-quiet-rule`), never as a new `StartPause`. The platform stores the wall-clock end; the core
 * decides.
 */
class PauseRestoreTest : LinkHarness() {
    /** The parent app after a restart: its stored pause is [untilWallMs]. */
    private fun restartedParent(untilWallMs: Long): Unit2 =
        restartedParentWith(
            "restarted",
            { this[longPreferencesKey("snooze_until_wall_parent")] = untilWallMs },
        )

    // spec: parent-alerts/pause-survives-a-restart
    @Test
    fun aStoredQuietInTheFutureIsRestored() {
        val until = scheduler.wallMs() + 600_000
        val restarted = restartedParent(until)
        restarted.controller.startMonitoring()
        await("the restored pause shows") { restarted.controller.parent.value.pause != null }
        // Past the core's confirmation (`PauseStarted` after `RestorePause`).
        scheduler.advanceBy(5_000)
        val pause = restarted.controller.parent.value.pause
        assertNotNull("the pause is still shown", pause)
        assertTrue(
            "the end is the stored one",
            kotlin.math.abs(pause!!.untilWallMs - until) < 2_000,
        )
    }

    // spec: parent-alerts/expired-pause-after-a-restart-failure
    @Test
    fun anExpiredStoredPauseSendsNothingAndShowsNoPause() {
        val restarted = restartedParent(scheduler.wallMs() - 1_000)
        restarted.controller.startMonitoring()
        scheduler.advanceBy(5_000)
        assertNull(restarted.controller.parent.value.pause)
    }
}
