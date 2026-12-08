package org.guardedsleep.app.readiness

import android.app.NotificationManager
import android.content.Context
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.os.Build
import androidx.core.app.NotificationManagerCompat
import org.guardedsleep.app.alerts.AlertChannels
import org.guardedsleep.app.media.OutputRoutes

/** The real parent phone behind the readiness check, one part per thing it asks about. */
class AndroidReadinessEnv(context: Context) :
    AlarmNotifications by AndroidAlarmNotifications(context),
    AlarmAudio by AndroidAlarmAudio(context),
    ParentPower by AndroidParentPower(context),
    ReadinessEnv

private class AndroidAlarmNotifications(private val context: Context) : AlarmNotifications {
    private val nm = context.getSystemService(NotificationManager::class.java)

    override fun notificationsEnabled(): Boolean {
        if (!NotificationManagerCompat.from(context).areNotificationsEnabled()) return false
        return listOf(AlertChannels.ALARM_NOISE, AlertChannels.ALARM_LINK).all {
            (nm.getNotificationChannel(it)?.importance ?: NotificationManager.IMPORTANCE_HIGH) !=
                NotificationManager.IMPORTANCE_NONE
        }
    }

    override fun fullScreenAllowed(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE || nm.canUseFullScreenIntent()

    override fun dndBypassAllowed(): Boolean =
        nm.isNotificationPolicyAccessGranted &&
            listOf(AlertChannels.ALARM_NOISE, AlertChannels.ALARM_LINK).all {
                nm.getNotificationChannel(it)?.canBypassDnd() == true
            }
}

private class AndroidAlarmAudio(private val context: Context) : AlarmAudio {
    private val audio = context.getSystemService(AudioManager::class.java)

    override fun alarmVolume(): Int = audio?.getStreamVolume(AudioManager.STREAM_ALARM) ?: 0

    override fun alarmVolumeMax(): Int = audio?.getStreamMaxVolume(AudioManager.STREAM_ALARM) ?: 0

    override fun headphonesConnected(): Boolean = outputs().any { it.type in HEADPHONE_TYPES }

    override fun bluetoothConnected(): Boolean =
        outputs().any { it.type in OutputRoutes.BLUETOOTH_TYPES }

    override fun bluetoothOutputAddress(): String? =
        outputs()
            .firstOrNull { it.type in OutputRoutes.BLUETOOTH_TYPES }
            ?.let {
                // An output that reports no address is told apart by type and name.
                // getAddress needs API 28; minSdk is 26, so older phones use the fallback.
                val address = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) it.address else ""
                address.ifBlank { "${it.type}/${it.productName}" }
            }

    override fun silentMode(): Boolean = audio?.ringerMode == AudioManager.RINGER_MODE_SILENT

    override fun doNotDisturbOn(): Boolean =
        context.getSystemService(NotificationManager::class.java)?.currentInterruptionFilter.let {
            it != null &&
                it != NotificationManager.INTERRUPTION_FILTER_ALL &&
                it != NotificationManager.INTERRUPTION_FILTER_UNKNOWN
        }

    private fun outputs(): List<AudioDeviceInfo> =
        audio?.getDevices(AudioManager.GET_DEVICES_OUTPUTS)?.toList().orEmpty()

    private companion object {
        // Wired headset and headphones only: a USB headset is USB audio and Bluetooth is never
        // called headphones (`parent-alerts` "Alert output follows the system route").
        val HEADPHONE_TYPES =
            setOf(AudioDeviceInfo.TYPE_WIRED_HEADSET, AudioDeviceInfo.TYPE_WIRED_HEADPHONES)
    }
}

private class AndroidParentPower(context: Context) : ParentPower {
    private val battery = BatteryReader(context)

    override fun batteryOptimizationIgnored(): Boolean = battery.optimizationIgnored()

    override fun ownBatteryPct(): Int? = battery.pct()

    override fun ownCharging(): Boolean = battery.charging()

    override fun ownBattery(): BatterySnapshot = battery.snapshot()
}
