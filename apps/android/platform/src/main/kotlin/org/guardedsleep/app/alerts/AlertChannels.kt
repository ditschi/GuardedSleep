package org.guardedsleep.app.alerts

import android.app.Notification
import android.app.NotificationChannel
import android.app.NotificationManager
import android.content.Context
import android.media.AudioAttributes
import androidx.annotation.StringRes
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.locale.localizedContext

/** One notification channel: its id, the string resources of name and description, importance. */
private data class ChannelSpec(
    val id: String,
    @StringRes val name: Int,
    @StringRes val desc: Int,
    val importance: Int,
)

/**
 * Notification channels. The two alarm channels carry no sound or vibration of their own: the app
 * plays the repeating patterns itself (distinct for noise and connection), so a channel only
 * decides visibility and Do Not Disturb. The baby channel is minimum importance and fully silent
 * (ADR-018 §3.1).
 */
object AlertChannels {
    const val ALARM_NOISE = "alarm_noise"
    const val ALARM_LINK = "alarm_link"
    const val STATUS = "status"
    const val NOTICE = "notice"
    const val INFO = "info"
    const val BABY_STATUS = "baby_status"

    /** The 5-minute question of the not-connected chain: a heads-up, never a bypass. */
    const val PROMPT = "connection_prompt"

    private val alarmAttributes =
        AudioAttributes.Builder()
            .setUsage(AudioAttributes.USAGE_ALARM)
            .setContentType(AudioAttributes.CONTENT_TYPE_SONIFICATION)
            .build()

    private fun ensureAlarmChannels(create: (ChannelSpec, NotificationChannel.() -> Unit) -> Unit) {
        create(
            ChannelSpec(
                ALARM_NOISE,
                R.string.native_notif_channel_noise,
                R.string.native_notif_channel_noise_desc,
                NotificationManager.IMPORTANCE_HIGH,
            )
        ) {
            setBypassDnd(true)
            setSound(null, alarmAttributes)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        }
        create(
            ChannelSpec(
                ALARM_LINK,
                R.string.native_notif_channel_link,
                R.string.native_notif_channel_link_desc,
                NotificationManager.IMPORTANCE_HIGH,
            )
        ) {
            setBypassDnd(true)
            setSound(null, alarmAttributes)
            lockscreenVisibility = Notification.VISIBILITY_PUBLIC
        }
    }

    private fun createChannel(
        nm: NotificationManager,
        context: Context,
        spec: ChannelSpec,
        block: NotificationChannel.() -> Unit,
    ) {
        nm.createNotificationChannel(
            NotificationChannel(spec.id, context.getString(spec.name), spec.importance).apply {
                description = context.getString(spec.desc)
                setSound(null, null)
                enableVibration(false)
                enableLights(false)
                setShowBadge(false)
                block()
            }
        )
    }

    /**
     * Creates the channels, or renames them when the language changed (an existing channel keeps
     * its other settings). Names follow the stored app language [storedTag] on every API level.
     */
    fun ensure(base: Context, storedTag: String?) {
        val context = localizedContext(base, storedTag)
        val nm = context.getSystemService(NotificationManager::class.java)
        fun create(spec: ChannelSpec, block: NotificationChannel.() -> Unit = {}) =
            createChannel(nm, context, spec, block)
        ensureAlarmChannels(::create)
        create(
            ChannelSpec(
                STATUS,
                R.string.native_notif_channel_status,
                R.string.native_notif_channel_status_desc,
                NotificationManager.IMPORTANCE_LOW,
            )
        )
        create(
            ChannelSpec(
                NOTICE,
                R.string.native_notif_channel_notice,
                R.string.native_notif_channel_notice_desc,
                NotificationManager.IMPORTANCE_DEFAULT,
            )
        ) {
            // One short haptic, never a sound.
            enableVibration(true)
            vibrationPattern = longArrayOf(0, 150)
        }
        create(
            ChannelSpec(
                INFO,
                R.string.native_notif_channel_info,
                R.string.native_notif_channel_info_desc,
                NotificationManager.IMPORTANCE_LOW,
            )
        )
        create(
            ChannelSpec(
                PROMPT,
                R.string.native_notif_channel_prompt,
                R.string.native_notif_channel_prompt_desc,
                NotificationManager.IMPORTANCE_HIGH,
            )
        )
        create(
            ChannelSpec(
                BABY_STATUS,
                R.string.native_notif_channel_baby,
                R.string.native_notif_channel_baby_desc,
                NotificationManager.IMPORTANCE_MIN,
            )
        ) {
            lockscreenVisibility = Notification.VISIBILITY_SECRET
        }
    }
}
