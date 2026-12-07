package org.guardedsleep.app

import androidx.datastore.preferences.core.longPreferencesKey
import java.util.concurrent.CopyOnWriteArrayList
import kotlin.math.abs
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/**
 * The soft alert setting of the parent device (`rework-noise-alerting` 6.3, spec `parent-alerts`
 * "Soft alert setting" and "Soft alert window"): the platform tells the core at every link start
 * and whenever the setting changes (`SetSoftAlert`), and hands a stored open window back after a
 * restart (`RestoreSoftWindow`). The core decides everything else.
 */
class SoftAlertSettingTest : LinkHarness() {
    private val sent = CopyOnWriteArrayList<LinkInput>()

    private fun softAlerts() = sent.filterIsInstance<LinkInput.SetSoftAlert>()

    private fun restores() = sent.filterIsInstance<LinkInput.RestoreSoftWindow>()

    @Test
    fun theDefaultIsOnWithTenMinutesAtEveryLinkStart() {
        pair(parentTap = { sent += it })
        val first = softAlerts().firstOrNull()
        assertNotNull("SetSoftAlert reached the core at the run start", first)
        assertEquals(true, first!!.enabled)
        assertEquals(600_000UL, first.windowMs)
    }

    @Test
    fun aChangeReachesTheRunningCoreAtOnce() {
        val (_, parent) = pair(parentTap = { sent += it })
        parent.controller.updateSettings {
            it.copy(softAlertEnabled = false, softAlertWindowMin = 20)
        }
        scheduler.runUntilIdle()
        val last = softAlerts().lastOrNull()
        assertNotNull("SetSoftAlert after the change", last)
        assertEquals(false, last!!.enabled)
        assertEquals(1_200_000UL, last.windowMs)
    }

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

    // spec: parent-alerts/window-survives-a-restart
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
        assertTrue("the setting itself still reached the core", softAlerts().isNotEmpty())
    }
}
