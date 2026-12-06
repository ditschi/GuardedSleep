package org.guardedsleep.app

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.longPreferencesKey
import androidx.datastore.preferences.core.stringPreferencesKey
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * A pause that survives an app restart is handed to the core as `RestorePause { until_ms,
 * noise_seen }` (`rework-noise-alerting` 6.2), never as a new `StartPause`: no Undo is offered and
 * "noise heard" is kept. The platform stores the wall-clock end and the flag; the core decides.
 */
class PauseRestoreTest : LinkHarness() {
    private val scope = CoroutineScope(Dispatchers.Unconfined)

    /** The parent app after a restart: its stored pause is [untilWallMs] with [noiseSeen]. */
    private fun restartedParent(untilWallMs: Long, noiseSeen: Boolean): Unit2 {
        val (_, parent) = pair()
        parent.controller.stopMonitoring()
        scheduler.runUntilIdle()
        val ds =
            PreferenceDataStoreFactory.create(scope = scope) {
                File(tmp.root, "restarted.preferences_pb")
            }
        runBlocking {
            ds.edit {
                it[stringPreferencesKey("role")] = "PARENT"
                it[stringPreferencesKey("default_role")] = "PARENT"
                it[longPreferencesKey("snooze_until_wall_parent")] = untilWallMs
                // The flag is stored per role, next to the end (design D7 "Core API sketch").
                it[booleanPreferencesKey("snooze_noise_seen_parent")] = noiseSeen
            }
        }
        val settings = SettingsRepository(ds, scope)
        return unit(
            "restarted",
            Role.PARENT,
            UnitOptions(settings = settings, pairings = parent.pairings),
        )
    }

    // spec: parent-alerts/pause-survives-a-restart
    @Test
    fun aStoredPauseInTheFutureIsRestoredWithItsNoiseSeenFlagAndNoUndo() {
        val until = scheduler.wallMs() + 600_000
        val restarted = restartedParent(until, noiseSeen = true)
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
        assertNull("a restore offers no Undo (that would be StartPause)", pause.undoUntilWallMs)
        assertEquals("noise heard before the restart is kept", true, pause.noiseSeen)
    }

    // spec: parent-alerts/expired-pause-after-a-restart-failure
    @Test
    fun anExpiredStoredPauseSendsNothingAndShowsNoPause() {
        val restarted = restartedParent(scheduler.wallMs() - 1_000, noiseSeen = true)
        restarted.controller.startMonitoring()
        scheduler.advanceBy(5_000)
        assertNull(restarted.controller.parent.value.pause)
    }
}
