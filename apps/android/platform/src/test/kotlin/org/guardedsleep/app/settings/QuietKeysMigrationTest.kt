package org.guardedsleep.app.settings

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.intPreferencesKey
import androidx.datastore.preferences.core.longPreferencesKey
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * The keys of the removed gentle-window setting and of the quiet-so-far flag are deleted
 * (`one-quiet-rule`); the stored Quiet end and the stored gentle end stay.
 */
class QuietKeysMigrationTest {
    @get:Rule val tmp = TemporaryFolder()

    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val softEnabled = booleanPreferencesKey("soft_alert_enabled")
    private val softMinutes = intPreferencesKey("soft_alert_window_min")
    private val noiseSeen = booleanPreferencesKey("snooze_noise_seen_parent")
    private val quietEnd = longPreferencesKey("snooze_until_wall_parent")
    private val gentleEnd = longPreferencesKey("soft_window_until_wall_parent")

    private fun store(): DataStore<Preferences> =
        PreferenceDataStoreFactory.create(scope = scope) { File(tmp.root, "q.preferences_pb") }

    // No scenario: the setting is gone with `one-quiet-rule` design D2 (the gentle start is fixed).
    @Test
    fun theRemovedKeysAreDeletedAndTheStoredEndsStay() {
        val ds = store()
        runBlocking {
            ds.edit {
                it[softEnabled] = false
                it[softMinutes] = 30
                it[noiseSeen] = true
                it[quietEnd] = 1_800_000_600_000L
                it[gentleEnd] = 1_800_001_200_000L
            }
        }
        SettingsRepository(ds, scope)
        val stored = runBlocking { ds.data.first() }
        assertNull(stored[softEnabled])
        assertNull(stored[softMinutes])
        assertNull(stored[noiseSeen])
        assertEquals(1_800_000_600_000L, stored[quietEnd])
        assertEquals(1_800_001_200_000L, stored[gentleEnd])
    }
}
