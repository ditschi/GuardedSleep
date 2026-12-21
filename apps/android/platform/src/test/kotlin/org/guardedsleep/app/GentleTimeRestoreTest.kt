package org.guardedsleep.app

import androidx.datastore.preferences.core.longPreferencesKey
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.math.abs
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/**
 * The gentle start survives a restart (`parent-alerts` "Gentle time survives a restart"): the
 * platform hands a stored end back to the core (`RestoreSoftWindow`); the core decides the rest.
 */
class GentleTimeRestoreTest : LinkHarness() {
    private val sent = CopyOnWriteArrayList<LinkInput>()

    private fun restores() = sent.filterIsInstance<LinkInput.RestoreSoftWindow>()

    /** The parent app after a restart with a stored soft window ending at [untilWallMs]. */
    private fun restartedParent(untilWallMs: Long): Unit2 =
        restartedParentWith(
            "restarted-soft",
            {
                // Per role, like the stored pause key (snooze_until_wall_<role>).
                this[longPreferencesKey("soft_window_until_wall_parent")] = untilWallMs
            },
            inputTap = { sent += it },
        )

    // spec: parent-alerts/gentle-time-survives-a-restart
    @Test
    fun aStoredOpenWindowIsRestoredOnTheCoresClock() {
        val remaining = 600_000L
        val restarted = restartedParent(scheduler.wallMs() + remaining)
        restarted.controller.startMonitoring()
        await("the window is restored") { restores().isNotEmpty() }
        val expected = scheduler.elapsedMs() + remaining
        assertTrue(
            "ends at the stored wall time on the core clock",
            abs(restores().first().untilMs.toLong() - expected) < 5_000,
        )
    }

    @Test
    fun anExpiredStoredWindowIsNotRestored() {
        val restarted = restartedParent(scheduler.wallMs() - 1_000)
        restarted.controller.startMonitoring()
        scheduler.advanceBy(5_000)
        assertTrue("nothing restored", restores().isEmpty())
    }
}
