package org.guardedsleep.app.devsound

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.longPreferencesKey
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.flow.first

/** What survives a restart: the two switches and the time of the last export. */
data class PersistedSwitches(
    val classify: Boolean = false,
    val keepAudio: Boolean = false,
    val exportedAtMs: Long? = null,
)

interface SwitchStore {
    suspend fun load(): PersistedSwitches

    suspend fun save(value: PersistedSwitches)
}

/** Its own DataStore file, so the developer switches never mix with the app settings. */
class DataStoreSwitchStore(file: File, scope: CoroutineScope) : SwitchStore {
    private val store = PreferenceDataStoreFactory.create(scope = scope) { file }

    override suspend fun load(): PersistedSwitches {
        val p = store.data.first()
        return PersistedSwitches(
            classify = p[CLASSIFY] ?: false,
            keepAudio = p[KEEP_AUDIO] ?: false,
            exportedAtMs = p[EXPORTED_AT],
        )
    }

    override suspend fun save(value: PersistedSwitches) {
        store.edit {
            it[CLASSIFY] = value.classify
            it[KEEP_AUDIO] = value.keepAudio
            val at = value.exportedAtMs
            if (at == null) it.remove(EXPORTED_AT) else it[EXPORTED_AT] = at
        }
    }

    private companion object {
        val CLASSIFY = booleanPreferencesKey("classify")
        val KEEP_AUDIO = booleanPreferencesKey("keep_audio")
        val EXPORTED_AT = longPreferencesKey("exported_at_ms")
    }
}
