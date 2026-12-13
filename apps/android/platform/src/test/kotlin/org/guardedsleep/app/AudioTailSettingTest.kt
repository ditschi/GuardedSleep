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
import org.guardedsleep.app.link.audioTailMsOf
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.SettingsState
import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/**
 * The audio tail setting of the baby device (`noise-hold-and-audio-tail` slice 3, spec
 * `audio-monitoring` "Audio tail"): the platform stores it, raises a stored value below 2 s, and
 * tells the core at the run start (config) and at every change (`SetAudioTail`). The core decides
 * everything else.
 */
class AudioTailSettingTest : LinkHarness() {
    private val sent = CopyOnWriteArrayList<LinkInput>()

    @Test
    fun theConfigCarriesTheChosenTailInMilliseconds() {
        assertEquals(15_000UL, audioTailMsOf(SettingsState()))
        assertEquals(30_000UL, audioTailMsOf(SettingsState(audioTailSeconds = 30)))
        // The core ignores values outside 2..=60 s, so none is sent.
        assertEquals(2_000UL, audioTailMsOf(SettingsState(audioTailSeconds = 1)))
        assertEquals(60_000UL, audioTailMsOf(SettingsState(audioTailSeconds = 120)))
    }

    // spec: audio-monitoring/audio-tail-below-the-minimum-is-raised
    @Test
    fun aStoredTailOfOneSecondIsLoadedAsTwo() {
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val store =
            PreferenceDataStoreFactory.create(scope = scope) {
                File(tmp.root, "tail.preferences_pb")
            }
        runBlocking {
            store.edit { it[intPreferencesKey("audio_tail_seconds")] = 1 }
            store.data.first()
        }
        assertEquals(2, SettingsRepository(store, scope).current.settings.audioTailSeconds)
    }

    @Test
    fun aChangeReachesTheRunningCoreAtOnce() {
        val (baby, _) = pair(babyTap = { sent += it })
        baby.controller.updateSettings { it.copy(audioTailSeconds = 30) }
        scheduler.runUntilIdle()
        val last = sent.filterIsInstance<LinkInput.SetAudioTail>().lastOrNull()
        assertEquals(30_000UL, last?.tailMs)
    }
}
