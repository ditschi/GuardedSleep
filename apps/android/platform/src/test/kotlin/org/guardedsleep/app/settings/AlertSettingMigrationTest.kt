package org.guardedsleep.app.settings

import androidx.datastore.core.DataStore
import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.Preferences
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * The stored alert style and escalation delay of the old model become a preset once
 * (`rework-noise-alerting` design D7, example map Q12): nothing is silently changed, and the old
 * keys are gone afterwards.
 */
class AlertSettingMigrationTest {
    @get:Rule val tmp = TemporaryFolder()

    private val scope = CoroutineScope(Dispatchers.Unconfined)
    private val oldStyle = stringPreferencesKey("alert_style")
    private val oldEscalation = stringPreferencesKey("discreet_escalation")
    private val newSetting = stringPreferencesKey("default_alert_setting")
    private val soundAndVibration = AlertSettingUi.SOUND_AND_VIBRATION
    private val vibrateOnly = AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(false, 0))

    private fun storeWith(style: String?, escalation: String?): DataStore<Preferences> {
        val ds =
            PreferenceDataStoreFactory.create(scope = scope) { File(tmp.root, "s.preferences_pb") }
        runBlocking {
            ds.edit {
                style?.let { s -> it[oldStyle] = s }
                escalation?.let { e -> it[oldEscalation] = e }
            }
        }
        return ds
    }

    private fun DataStore<Preferences>.stored(): Preferences = runBlocking { data.first() }

    @Test
    fun aStoredSoundStyleBecomesSoundAndVibrationAndTheOldKeyIsGone() {
        val ds = storeWith("SOUND", null)
        val repo = SettingsRepository(ds, scope)
        assertEquals(soundAndVibration, repo.current.settings.defaultAlertSetting)
        // Written at once, so a later start reads the new key and never migrates again.
        assertEquals(AlertSettingCodec.encode(soundAndVibration), ds.stored()[newSetting])
        assertNull(ds.stored()[oldStyle])
    }

    @Test
    fun aStoredVibrateOnlyStyleStaysTheDefaultAndItsWarningIsStillPending() {
        val ds = storeWith("DISCREET", "TWO_MINUTES")
        val repo = SettingsRepository(ds, scope)
        assertEquals(vibrateOnly, repo.current.settings.defaultAlertSetting)
        assertEquals(AlertSettingCodec.encode(vibrateOnly), ds.stored()[newSetting])
        // Not seen yet: the risky warning appears once, as a warning and not as the confirmation
        // dialog.
        assertFalse(repo.current.settings.acknowledgedRiskyWarnings.contains(vibrateOnly))
        assertNull(ds.stored()[oldStyle])
    }

    @Test
    fun theOldEscalationDelayIsDroppedWithoutBecomingAnything() {
        val ds = storeWith("DISCREET", "FIVE_MINUTES")
        val repo = SettingsRepository(ds, scope)
        assertNull(ds.stored()[oldEscalation])
        // The delay maps to no sound delay: the preset has none (the sound channel is off).
        assertEquals(vibrateOnly, repo.current.settings.defaultAlertSetting)
    }

    @Test
    fun theMigrationRunsOnceAndALaterChoiceSurvivesTheNextStart() {
        val ds = storeWith("DISCREET", null)
        val first = SettingsRepository(ds, scope)
        first.update {
            it.copy(settings = it.settings.copy(defaultAlertSetting = soundAndVibration))
        }
        runBlocking { ds.edit {} }
        val again = SettingsRepository(ds, scope)
        assertEquals(soundAndVibration, again.current.settings.defaultAlertSetting)
    }
}
