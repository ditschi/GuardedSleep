package org.guardedsleep.app

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.settings.SettingsRepository
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The sealed TURN store: round trip, unreadable file, legacy URL migration. */
class TurnStoreTest {
    @get:Rule val tmp = TemporaryFolder()

    @Test
    fun storeRoundTripAndClear() {
        val cipher = FakeCipher()
        val file = File(tmp.root, "turn.bin")
        val store = TurnStore(file, cipher)
        assertNull(store.load())
        store.save(TurnCredentials("turn:h", "u", "pw"))
        val loaded = store.load()
        assertEquals("pw", loaded?.credential)
        assertFalse(String(file.readBytes(), Charsets.UTF_8).contains("pw"))
        store.clear()
        assertNull(store.load())
        assertFalse(file.exists())
        assertTrue(cipher.keyDeleted)
    }

    @Test
    fun unreadableFileIsClearedAndNull() {
        val file = File(tmp.root, "turn.bin")
        file.writeBytes(byteArrayOf(1, 2, 3))
        assertNull(TurnStore(file, FakeCipher()).load())
        assertFalse(file.exists())
    }

    @Test
    fun credentialsToStringHidesPassword() {
        assertFalse(TurnCredentials("turn:h", "u", "secretpw").toString().contains("secretpw"))
    }

    @Test
    fun legacyTurnUrlMovesIntoTheSealedStoreOnce() {
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val prefs =
            PreferenceDataStoreFactory.create(scope = scope) {
                File(tmp.root, "legacy.preferences_pb")
            }
        runBlocking { prefs.edit { it[stringPreferencesKey("turn_url")] = "turn:old:3478" } }
        val turn = TurnStore(File(tmp.root, "turn.bin"), FakeCipher())
        val repo = SettingsRepository(prefs, scope, turn)
        assertEquals(TurnCredentials("turn:old:3478", "", "").url, turn.load()?.url)
        assertEquals("", turn.load()?.username)
        assertNull(repo.current.settings.turnUrl)
        assertNull(runBlocking { prefs.data.first()[stringPreferencesKey("turn_url")] })

        // A second start must not overwrite an entry the user saved meanwhile.
        turn.save(TurnCredentials("turn:new", "u", "pw"))
        SettingsRepository(prefs, scope, turn)
        assertEquals("turn:new", turn.load()?.url)
    }
}
