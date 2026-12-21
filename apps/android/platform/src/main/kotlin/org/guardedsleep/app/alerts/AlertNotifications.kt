package org.guardedsleep.app.alerts

import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import androidx.annotation.StringRes
import androidx.core.app.NotificationCompat
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.wiring.AlertIntents
import org.guardedsleep.app.wiring.EntryPoints

/** The notification ids of the parent's alerts; one id per kind replaces the previous one. */
internal object NotificationIds {
    const val LINK_INFO = 2001
    const val LINK_ALARM = 2002
    const val FGS = 2010
    const val NOISE = 2003
    const val PEER_STOPPED = 2004
    const val RESTORED = 2005
    const val BATTERY = 2006
    const val CHARGER = 2007
    const val SECURITY = 2008
    const val MISSED = 2009
    const val MISSED_ALERT = 2011
    const val NOT_CONNECTED = 2012
    const val CHAIN_PROMPT = 2013
    const val PLACES_FULL = 2014
    const val REMOVED = 2015
    const val REMOVAL_NOTICE = 2016
    const val OTHER_CHILD = 2017
}

/** A noise alert: its texts and whether it may take the screen. */
internal data class NoiseNotice(
    @StringRes val title: Int,
    @StringRes val text: Int,
    val fullScreen: Boolean,
    /** Offers "I'm going to the child" (`one-quiet-rule` D9), also on the lock screen. */
    val goToChild: Boolean = false,
)

/** The string resources of a plain notice's title and body. */
internal data class NoticeText(@StringRes val title: Int, @StringRes val body: Int)

/** A link or service notice on one of the alarm or info channels. */
internal data class LinkNotice(
    val channel: String,
    @StringRes val text: Int,
    val high: Boolean,
    @StringRes val title: Int = R.string.native_notif_app_title,
    val withAck: Boolean = false,
)

/** A notice whose texts are already resolved; [timeoutMs] makes it go away by itself. */
internal data class PlainNotice(
    val channel: String,
    val title: String,
    val text: String,
    val timeoutMs: Long? = null,
)

/** Builds the parent's notifications in the stored app language, with the role's small icon. */
internal class AlertNotifications(
    private val contextOf: () -> Context,
    private val entryPoints: EntryPoints,
    private val nm: NotificationManager,
    private val role: () -> Role?,
    /** The "Also alert on my watch and wearables" setting; off makes alarm posts local-only. */
    private val alertWearables: () -> Boolean = { true },
) {
    private val context: Context
        get() = contextOf()

    private fun canFullScreen(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE || nm.canUseFullScreenIntent()

    /**
     * Whether a post alerts again: only a re-alert does (`add-watch-and-assistive-alerts` D1),
     * every other update keeps alert-once. The alarm channels are silent, so the phone's own sound
     * and vibration, which the app drives itself, do not restart.
     */
    private fun NotificationCompat.Builder.alarmPost(realert: Boolean) =
        setOnlyAlertOnce(!realert).setLocalOnly(!alertWearables())

    fun noise(n: NoiseNotice, realert: Boolean = false): Notification {
        val (title, text, fullScreen, goToChild) = n
        val builder =
            NotificationCompat.Builder(context, AlertChannels.ALARM_NOISE)
                .setSmallIcon(NotificationIcons.forRole(role()))
                .setContentTitle(context.getString(title))
                .setContentText(context.getString(text))
                .setCategory(NotificationCompat.CATEGORY_ALARM)
                .setPriority(NotificationCompat.PRIORITY_MAX)
                .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
                .alarmPost(realert)
                .setPublicVersion(publicVersion(AlertChannels.ALARM_NOISE))
                .setContentIntent(activity(NOISE_TARGET))
                .addAction(
                    0,
                    context.getString(R.string.native_notif_action_pause),
                    receiver(AlertIntents.ACTION_PAUSE),
                )
        // The sound may not have started yet, so the notification always offers to listen.
        builder.addAction(
            0,
            context.getString(R.string.native_notif_action_listen),
            receiver(AlertIntents.ACTION_LISTEN),
        )
        if (goToChild) {
            builder.addAction(
                0,
                context.getString(R.string.native_notif_action_go_to_child),
                receiver(AlertIntents.ACTION_GO_TO_CHILD),
            )
        }
        // Without the permission (Android 14+) the notification still appears as a heads-up.
        if (fullScreen && canFullScreen()) builder.setFullScreenIntent(activity(NOISE_TARGET), true)
        return builder.build()
    }

    fun link(n: LinkNotice, realert: Boolean = false): Notification {
        val (channel, text, high, title, withAck) = n
        val b =
            NotificationCompat.Builder(context, channel)
                .setSmallIcon(NotificationIcons.forRole(role()))
                .setContentTitle(context.getString(title))
                .setContentText(context.getString(text))
                .setOngoing(high && withAck)
                .setAutoCancel(!high)
                .setOnlyAlertOnce(true)
                .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
                .setPublicVersion(publicVersion(channel))
                .setContentIntent(if (high) activity(LINK_TARGET) else mainIntent())
        if (high) {
            b.setCategory(NotificationCompat.CATEGORY_ALARM)
                .setPriority(NotificationCompat.PRIORITY_MAX)
                .alarmPost(realert)
            if (canFullScreen()) b.setFullScreenIntent(activity(LINK_TARGET), true)
        } else {
            b.setPriority(NotificationCompat.PRIORITY_LOW)
        }
        if (withAck) {
            b.addAction(
                0,
                context.getString(R.string.native_notif_action_checking),
                receiver(AlertIntents.ACTION_ACK),
            )
        }
        return b.build()
    }

    /** What the two not-connected chain notifications share. */
    private fun chainBuilder(channel: String) =
        NotificationCompat.Builder(context, channel)
            .setSmallIcon(NotificationIcons.forRole(role()))
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setPublicVersion(publicVersion(channel))
            .setOnlyAlertOnce(true)
            .setContentIntent(mainIntent())

    /** "Not monitoring": persistent from the first chain tone until the connection or the stop. */
    fun notConnected(): Notification =
        chainBuilder(AlertChannels.STATUS)
            .setContentTitle(context.getString(R.string.native_notif_not_connected_title))
            .setContentText(context.getString(R.string.native_notif_not_connected_text))
            .setOngoing(true)
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .build()

    /**
     * "Places full" (`baby-hub-five-parents`): one text that names no connection, on the normal
     * notice channel (no Do Not Disturb bypass), kept until OK.
     */
    fun placesFull(): Notification =
        chainBuilder(AlertChannels.NOTICE)
            .setContentTitle(context.getString(R.string.native_notif_public_title))
            .setContentText(context.getString(R.string.native_ui_parent_places_full_notification))
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(false)
            .build()

    /**
     * "Removed" (`parent-manager-role`): the core's own text, which names no device; private on the
     * lock screen (the public version of [chainBuilder] shows only the app), kept until OK.
     */
    fun removed(): Notification =
        chainBuilder(AlertChannels.NOTICE)
            .setContentTitle(context.getString(R.string.native_notif_public_title))
            .setContentText(context.getString(R.string.core_removed))
            .setPriority(NotificationCompat.PRIORITY_DEFAULT)
            .setAutoCancel(false)
            .build()

    /** "A parent device was removed" on another parent: no name, private on the lock screen. */
    fun removalNotice(): Notification =
        chainBuilder(AlertChannels.NOTICE)
            .setContentTitle(context.getString(R.string.native_notif_removal_notice_title))
            .setContentText(context.getString(R.string.native_notif_removal_notice_text))
            .setPriority(NotificationCompat.PRIORITY_LOW)
            .setAutoCancel(false)
            .build()

    /** The 5-minute question: a heads-up with two actions, no full-screen, no alarm category. */
    fun chainPrompt(): Notification =
        chainBuilder(AlertChannels.PROMPT)
            .setContentTitle(context.getString(R.string.native_notif_prompt_title))
            .setContentText(context.getString(R.string.native_notif_prompt_text))
            .setPriority(NotificationCompat.PRIORITY_HIGH)
            .addAction(
                0,
                context.getString(R.string.native_notif_action_keep_trying),
                receiver(AlertIntents.ACTION_KEEP_TRYING),
            )
            .addAction(
                0,
                context.getString(R.string.native_notif_action_stop_monitoring),
                receiver(AlertIntents.ACTION_STOP),
            )
            .build()

    fun plain(n: PlainNotice): Notification {
        val (channel, title, text, timeoutMs) = n
        return NotificationCompat.Builder(context, channel)
            .setSmallIcon(NotificationIcons.forRole(role()))
            .setContentTitle(title)
            .setContentText(text)
            .setAutoCancel(true)
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setPublicVersion(publicVersion(channel))
            .setContentIntent(mainIntent())
            .apply {
                if (channel == AlertChannels.ALARM_LINK) {
                    setCategory(NotificationCompat.CATEGORY_ALARM)
                    setLocalOnly(!alertWearables())
                }
                timeoutMs?.let(::setTimeoutAfter)
            }
            .build()
    }

    /**
     * The other parent device holds a child state (`one-quiet-rule` D5): the unlocked version may
     * name the parent, the lock screen never does. Silent, local only.
     */
    fun otherChild(name: String?): Notification {
        val public =
            NotificationCompat.Builder(context, AlertChannels.INFO)
                .setSmallIcon(NotificationIcons.forRole(role()))
                .setContentTitle(context.getString(R.string.native_notif_other_child_public))
                .build()
        val title =
            if (name == null) context.getString(R.string.native_notif_other_child_public)
            else context.getString(R.string.native_notif_other_child_named, name)
        return NotificationCompat.Builder(context, AlertChannels.INFO)
            .setSmallIcon(NotificationIcons.forRole(role()))
            .setContentTitle(title)
            .setOngoing(true)
            .setOnlyAlertOnce(true)
            .setSilent(true)
            .setLocalOnly(true)
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setPublicVersion(public)
            .setContentIntent(mainIntent())
            .build()
    }

    /** Lock screen shows no detail (a sound level, a battery value) of an alarm. */
    private fun publicVersion(channel: String): Notification =
        NotificationCompat.Builder(context, channel)
            .setSmallIcon(NotificationIcons.forRole(role()))
            .setContentTitle(context.getString(R.string.native_notif_public_title))
            .build()

    private fun mainIntent(): PendingIntent =
        PendingIntent.getActivity(
            context,
            0,
            Intent(context, entryPoints.mainActivity),
            PendingIntent.FLAG_IMMUTABLE,
        )

    private fun activity(target: AlertTarget): PendingIntent =
        PendingIntent.getActivity(
            context,
            target.requestCode,
            Intent(context, entryPoints.alertActivity)
                .putExtra(AlertIntents.EXTRA_KIND, target.kind)
                .addFlags(Intent.FLAG_ACTIVITY_NEW_TASK or Intent.FLAG_ACTIVITY_CLEAR_TOP),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

    private fun receiver(action: String): PendingIntent =
        PendingIntent.getBroadcast(
            context,
            action.hashCode(),
            Intent(context, entryPoints.alertActionReceiver).setAction(action),
            PendingIntent.FLAG_IMMUTABLE or PendingIntent.FLAG_UPDATE_CURRENT,
        )

    private class AlertTarget(val kind: String, val requestCode: Int)

    private companion object {
        val NOISE_TARGET = AlertTarget(AlertIntents.KIND_NOISE, NotificationIds.NOISE)
        val LINK_TARGET = AlertTarget(AlertIntents.KIND_LINK, NotificationIds.LINK_ALARM)
    }
}
