package org.guardedsleep.app.media.libwebrtc

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioManager
import android.os.Build
import org.guardedsleep.app.diag.PocLog

/**
 * Logs where the alarm-stream playback is routed (diagnostics only). The output device of an active
 * playback is public API from 34 (UPSIDE_DOWN_CAKE); older releases only say that a playback
 * exists. Device type names, never ids or addresses.
 */
internal fun logAlarmPlaybackRoute(context: Context) {
    val audio = context.getSystemService(AudioManager::class.java) ?: return
    val configs = runCatching { audio.activePlaybackConfigurations }.getOrNull() ?: return
    val alarm = configs.filter { it.audioAttributes.usage == AudioAttributes.USAGE_ALARM }
    val types =
        if (Build.VERSION.SDK_INT >= 34) {
            alarm.mapNotNull { it.audioDeviceInfo?.type }.joinToString("|")
        } else {
            "api_lt_34"
        }
    PocLog.event("talk_route", "alarm_playbacks" to alarm.size, "device_types" to types)
}
