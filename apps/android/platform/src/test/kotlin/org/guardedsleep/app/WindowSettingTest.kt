package org.guardedsleep.app

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import java.io.File
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.effectiveWindowSeconds
import org.guardedsleep.app.ui.model.windowChoicesFor
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/**
 * The window of the baby's noise gate (`alarm-on-intermittent-crying`, slice 5): the platform
 * stores it per pairing like the hold time, loads 20 s when nothing is stored, raises it to twice
 * the hold, and tells the core at every change (`SetNoiseGate.windowMs`). The core decides the
 * rest.
 */
class WindowSettingTest : LinkHarness() {
    private val sent = CopyOnWriteArrayList<LinkInput>()

    private fun repository(
        name: String,
        edit: (androidx.datastore.preferences.core.MutablePreferences) -> Unit,
    ): SettingsRepository {
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val store =
            PreferenceDataStoreFactory.create(scope = scope) {
                File(tmp.root, "$name.preferences_pb")
            }
        runBlocking {
            store.edit { edit(it) }
            store.data.first()
        }
        return SettingsRepository(store, scope)
    }

    // spec: device-setup/window-setting-default
    @Test
    fun aStoredSettingWithoutAWindowLoadsTwentySeconds() {
        val repo = repository("none") { it[intPreferencesKey("hold_seconds")] = 5 }
        assertEquals(20, repo.current.settings.windowSeconds)
    }

    // spec: device-setup/window-setting-default
    @Test
    fun aStoredWindowIsLoaded() {
        val repo = repository("stored") { it[intPreferencesKey("window_seconds")] = 45 }
        assertEquals(45, repo.current.settings.windowSeconds)
    }

    @Test
    fun theWindowFollowsTheHoldRule() {
        assertEquals(20, effectiveWindowSeconds(SettingsState()))
        assertEquals(30, effectiveWindowSeconds(SettingsState(holdSeconds = 15)))
        assertEquals(listOf(30, 45, 60), windowChoicesFor(15))
    }

    // spec: device-setup/window-setting-sent
    @Test
    fun aChangeReachesTheRunningCoreInMilliseconds() {
        val (baby, _) = pair(babyTap = { sent += it })
        baby.controller.updateSettings { it.copy(windowSeconds = 30) }
        scheduler.runUntilIdle()
        val last = sent.filterIsInstance<LinkInput.SetNoiseGate>().lastOrNull()
        assertEquals(30_000UL, last?.windowMs)
    }

    // spec: device-setup/window-setting-sent
    @Test
    fun aHoldOnlyChangeRaisesTheSentWindowToTwiceTheHold() {
        val (baby, _) = pair(babyTap = { sent += it })
        baby.controller.updateSettings { it.copy(holdSeconds = 15) }
        scheduler.runUntilIdle()
        val last = sent.filterIsInstance<LinkInput.SetNoiseGate>().lastOrNull()
        assertEquals(30_000UL, last?.windowMs)
    }
}
