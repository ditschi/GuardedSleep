package org.guardedsleep.app.readiness

import android.annotation.SuppressLint
import android.app.NotificationManager
import android.content.Context
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.os.Build
import androidx.core.app.NotificationManagerCompat
import org.guardedsleep.app.alerts.AlertChannels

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

private class AndroidAlarmAudio(context: Context) : AlarmAudio {
    private val audio = context.getSystemService(AudioManager::class.java)

    override fun alarmVolume(): Int = audio?.getStreamVolume(AudioManager.STREAM_ALARM) ?: 0

    override fun alarmVolumeMax(): Int = audio?.getStreamMaxVolume(AudioManager.STREAM_ALARM) ?: 0

    override fun headphonesConnected(): Boolean =
        audio?.getDevices(AudioManager.GET_DEVICES_OUTPUTS)?.any { it.type in HEADPHONE_TYPES } ==
            true

    private companion object {
        // TYPE_BLE_HEADSET (API 31) is an inlined int: on older systems no device reports it.
        @SuppressLint("InlinedApi")
        val HEADPHONE_TYPES =
            setOf(
                AudioDeviceInfo.TYPE_WIRED_HEADSET,
                AudioDeviceInfo.TYPE_WIRED_HEADPHONES,
                AudioDeviceInfo.TYPE_BLUETOOTH_A2DP,
                AudioDeviceInfo.TYPE_USB_HEADSET,
                AudioDeviceInfo.TYPE_BLE_HEADSET,
            )
    }
}

private class AndroidParentPower(context: Context) : ParentPower {
    private val battery = BatteryReader(context)

    override fun batteryOptimizationIgnored(): Boolean = battery.optimizationIgnored()

    override fun ownBatteryPct(): Int? = battery.pct()

    override fun ownCharging(): Boolean = battery.charging()

    override fun ownBattery(): BatterySnapshot = battery.snapshot()
}
