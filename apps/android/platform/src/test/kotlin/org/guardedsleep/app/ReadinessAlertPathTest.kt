package org.guardedsleep.app

import android.app.NotificationManager
import android.content.Context
import android.media.AudioManager
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.fixtures.testSettings
import org.guardedsleep.app.readiness.AndroidReadinessEnv
import org.guardedsleep.app.readiness.ReadinessChecker
import org.guardedsleep.app.readiness.ReadinessEnv
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config

/**
 * The readiness check covers the alert path (`parent-alerts` "Readiness covers the alert path").
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class ReadinessAlertPathTest {
    @get:Rule val tmp = TemporaryFolder()

    // One store per file: DataStore refuses a second one on the same path.
    private val settings by lazy { testSettings(tmp.root) }

    private val context: Context = ApplicationProvider.getApplicationContext()

    private class Env(
        var volume: Int = 5,
        var max: Int = 10,
        var silent: Boolean = false,
        var dnd: Boolean = false,
        var bluetooth: Boolean = false,
    ) : ReadinessEnv {
        override fun notificationsEnabled() = true

        override fun alarmVolume() = volume

        override fun alarmVolumeMax() = max

        override fun fullScreenAllowed() = true

        override fun dndBypassAllowed() = true

        override fun batteryOptimizationIgnored() = true

        override fun ownBatteryPct(): Int? = 80

        override fun ownCharging() = false

        override fun headphonesConnected() = false

        override fun bluetoothOutputAddress(): String? = null

        override fun bluetoothConnected() = bluetooth

        override fun silentMode() = silent

        override fun doNotDisturbOn() = dnd
    }

    private fun issues(env: Env): List<ReadinessIssue> =
        ReadinessChecker(env, settings, FakeClock()).check()

    @Test
    fun anAlarmVolumeAtOrBelow30PercentIsNamed() {
        // spec: parent-alerts/low-alarm-volume
        assertTrue(ReadinessIssue.ALARM_VOLUME_LOW in issues(Env(volume = 2)))
        assertTrue("30 percent counts", ReadinessIssue.ALARM_VOLUME_LOW in issues(Env(volume = 3)))
        assertFalse(
            "40 percent is loud enough",
            ReadinessIssue.ALARM_VOLUME_LOW in issues(Env(volume = 4)),
        )
    }

    @Test
    fun silentModeAndDoNotDisturbAreBothListed() {
        // spec: parent-alerts/silent-mode-and-do-not-disturb
        val found = issues(Env(silent = true, dnd = true))
        assertTrue("silent mode listed: $found", ReadinessIssue.SILENT_MODE in found)
        assertTrue("do not disturb listed: $found", ReadinessIssue.DND_ON in found)
        val quiet = issues(Env())
        assertFalse(ReadinessIssue.SILENT_MODE in quiet || ReadinessIssue.DND_ON in quiet)
    }

    @Test
    fun aBluetoothOutputIsNamedUnlessTheAlertIsPinnedToTheSpeaker() {
        // spec: parent-alerts/bluetooth-output-at-start
        val env = Env(bluetooth = true)
        assertTrue(ReadinessIssue.BLUETOOTH_OUTPUT in issues(env))
        assertFalse(ReadinessIssue.BLUETOOTH_OUTPUT in issues(Env()))
        settings.update {
            it.copy(settings = it.settings.copy(alertOutput = AlertOutput.SPEAKER_ONLY))
        }
        assertFalse(
            "pinned to the speaker, Bluetooth does not matter",
            ReadinessIssue.BLUETOOTH_OUTPUT in issues(env),
        )
    }

    @Test
    fun thePhoneFactsComeFromTheAudioManagerAndTheNotificationManager() {
        // spec: parent-alerts/silent-mode-and-do-not-disturb
        val audio = context.getSystemService(AudioManager::class.java)
        val nm = context.getSystemService(NotificationManager::class.java)
        shadowOf(nm).setNotificationPolicyAccessGranted(true)
        audio.ringerMode = AudioManager.RINGER_MODE_SILENT
        nm.setInterruptionFilter(NotificationManager.INTERRUPTION_FILTER_NONE)
        val env = AndroidReadinessEnv(context)
        assertTrue("silent", env.silentMode())
        assertTrue("dnd", env.doNotDisturbOn())
        audio.ringerMode = AudioManager.RINGER_MODE_NORMAL
        nm.setInterruptionFilter(NotificationManager.INTERRUPTION_FILTER_ALL)
        assertFalse(env.silentMode())
        assertFalse(env.doNotDisturbOn())
    }
}
