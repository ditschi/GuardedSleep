package org.guardedsleep.app.alerts

import android.app.Notification
import android.app.NotificationManager
import android.app.PendingIntent
import android.content.Context
import android.content.Intent
import android.os.Build
import android.os.Handler
import android.os.Looper
import androidx.core.app.NotificationCompat
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.locale.localizedContext
import org.guardedsleep.app.ui.model.AlarmToneId
import org.guardedsleep.app.ui.model.AlarmTonePlayback
import org.guardedsleep.app.ui.model.AlarmTones
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.durationStrings
import org.guardedsleep.app.ui.model.durationWords
import org.guardedsleep.app.wiring.AlertIntents
import org.guardedsleep.app.wiring.EntryPoints
import uniffi.guardedsleep_core.AlarmTone
import uniffi.guardedsleep_core.resolveAlarmTone

/**
 * Parent-side feedback: turns [AlertSink] calls into notifications, vibration and tones using the
 * plans from [FeedbackPlans]. Level 1 is visual only; level 2 adds a full-screen alert, repeating
 * haptics and a soft tone; level 3 a continuous alarm. "I'm checking" mutes sound and vibration
 * while the notification stays. The child's audio itself is played by WebRTC, not here.
 */
class AlertController(
    private val baseContext: Context,
    private val entryPoints: EntryPoints,
    /** The stored connection alarm tone id (`SettingsState.connectionAlarmTone`), read per tone. */
    private val toneId: () -> String = { AlarmTones.DEFAULT },
    private val tones: TonePlayer = TonePlayer(),
    /**
     * The role the device runs as (`SettingsState.role`), read when a notification is built to pick
     * its small icon ([NotificationIcons]).
     */
    private val role: () -> Role? = { null },
    /** The stored app language (`SettingsState.language`), read when a notification is built. */
    private val language: () -> String? = { null },
) : AlertSink {
    private var channelsLanguage: String? = language()

    /**
     * Resources in the stored app language for all notification text (also on Android 8 to 12, see
     * [localizedContext]); channel names are refreshed when the language changed.
     */
    private val context: Context
        get() {
            val tag = language()
            if (tag != channelsLanguage) {
                channelsLanguage = tag
                AlertChannels.ensure(baseContext, tag)
            }
            return localizedContext(baseContext, tag)
        }

    private val nm = baseContext.getSystemService(NotificationManager::class.java)
    private val handler = Handler(Looper.getMainLooper())
    private val haptics = Haptics(baseContext)

    /** The core resolves the stored id; an unknown value is the default tone, never silence. */
    private fun tone(): AlarmTone = resolveAlarmTone(toneId())

    override val alarmTonePlayback: StateFlow<AlarmTonePlayback>
        get() = tones.playback

    override fun alarmToneChanged() = onMain {
        if (linkPlan.continuousAlarm) tones.startAlarm(tone())
    }

    override fun previewAlarmTone(id: AlarmToneId) = onMain { tones.preview(id.value) }

    override fun testAlarmTone(id: AlarmToneId) = onMain { tones.test(id.value) }

    override fun stopAlarmTone() = onMain { tones.stopDemo() }

    private var linkPlan = LinkFeedbackPlan()
    private var lastLink: LinkSnapshot? = null
    private var maxLevelInOutage = 0
    private var fgsLost = false
    private var noiseHapticLoop: Runnable? = null
    private var linkHapticLoop: Runnable? = null
    private var toneLoop: Runnable? = null

    init {
        AlertChannels.ensure(baseContext, channelsLanguage)
    }

    override fun linkState(snapshot: LinkSnapshot) = onMain {
        lastLink = snapshot
        applyLink()
    }

    /** Link plan, raised to level 2 while the foreground service is missing. */
    private fun applyLink() {
        val snapshot = lastLink
        val plan = currentLinkPlan(snapshot)
        if (isCalm(snapshot) && !fgsLost) {
            nm.cancel(ID_LINK_INFO)
            nm.cancel(ID_LINK_ALARM)
            stopLinkLoops()
            linkPlan = plan
            return
        }
        if (snapshot != null && isOutage(snapshot)) {
            maxLevelInOutage = maxOf(maxLevelInOutage, snapshot.level)
        }
        if (plan.notify == NotifyLevel.LOW && linkPlan.notify != NotifyLevel.LOW)
            notifyTrouble(plan)
        if (plan.notify == NotifyLevel.HIGH) notifyFailure(snapshot)
        applyLinkLoops(plan)
        linkPlan = plan
    }

    private fun currentLinkPlan(snapshot: LinkSnapshot?): LinkFeedbackPlan {
        val plan =
            if (snapshot == null) LinkFeedbackPlan()
            else
                FeedbackPlans.forLink(
                    snapshot.phase,
                    snapshot.level,
                    snapshot.acknowledged,
                    snapshot.wasConnected,
                )
        if (fgsLost && plan.silent) return FeedbackPlans.forLink(LinkPhase.RECONNECTING, 2, false)
        return plan
    }

    private fun isCalm(snapshot: LinkSnapshot?): Boolean =
        snapshot == null || snapshot.phase in CALM_PHASES

    private fun isOutage(snapshot: LinkSnapshot): Boolean =
        snapshot.phase == LinkPhase.RECONNECTING || snapshot.phase == LinkPhase.CONNECTING

    private fun notifyTrouble(plan: LinkFeedbackPlan) {
        nm.notify(
            ID_LINK_INFO,
            linkNotification(
                AlertChannels.INFO,
                R.string.native_notif_status_trouble,
                high = false,
            ),
        )
        if (plan.oneShotHaptic) haptics.play(HapticPattern.SHORT)
    }

    private fun notifyFailure(snapshot: LinkSnapshot?) {
        nm.cancel(ID_LINK_INFO)
        // Terminal failure of a link that worked: no LinkLost event comes, so raise the alarm
        // here.
        if (snapshot?.phase != LinkPhase.FAILED_NEEDS_USER) return
        if (linkPlan.notify == NotifyLevel.HIGH) return
        nm.notify(
            ID_LINK_ALARM,
            linkNotification(
                AlertChannels.ALARM_LINK,
                R.string.native_notif_status_failed,
                high = true,
                title = R.string.native_notif_link_lost_title,
            ),
        )
    }

    override fun backgroundProtection(lost: Boolean) = onMain {
        if (fgsLost == lost) return@onMain
        fgsLost = lost
        if (lost) {
            PocLog.event("alert_shown", "kind" to "fgs_missing")
            nm.notify(
                ID_FGS,
                linkNotification(
                    AlertChannels.ALARM_LINK,
                    R.string.native_notif_fgs_missing_text,
                    high = true,
                    title = R.string.native_notif_fgs_missing_title,
                ),
            )
        } else {
            nm.cancel(ID_FGS)
        }
        applyLink()
    }

    override fun linkLost(downMs: Long) = onMain {
        PocLog.event("alert_shown", "kind" to "link_lost")
        nm.notify(
            ID_LINK_ALARM,
            linkNotification(
                AlertChannels.ALARM_LINK,
                R.string.native_notif_link_lost_text,
                high = true,
                title = R.string.native_notif_link_lost_title,
                withAck = true,
            ),
        )
    }

    override fun noiseAlert(kind: NoiseKind, probe: Boolean, snoozed: Boolean, discreet: Boolean) =
        onMain {
            val plan = FeedbackPlans.forNoise(kind, snoozed, discreet)
            if (!plan.notify) return@onMain
            // The child's audio is the alert; a preview must not run over it.
            tones.stopDemo()
            val title =
                if (probe) R.string.native_notif_noise_test_title
                else R.string.native_notif_noise_title
            val text =
                if (probe) R.string.native_notif_noise_test_text
                else R.string.native_notif_noise_text
            nm.notify(ID_NOISE, noiseNotification(title, text, plan.fullScreen, discreet))
            if (plan.repeatingHaptic) startNoiseHaptics()
            else if (plan.shortHaptic) haptics.play(HapticPattern.SHORT)
        }

    override fun noiseEnded() = onMain {
        stopNoiseHaptics()
        nm.cancel(ID_NOISE)
    }

    override fun stopNoiseSound() = onMain {
        stopNoiseHaptics()
        haptics.cancel()
    }

    override fun notice(notice: Notice) = onMain {
        when (notice) {
            Notice.PeerStopped -> peerStopped()
            is Notice.LinkRestored -> linkRestored(notice)
            is Notice.LowBattery -> lowBattery(notice)
            Notice.ChargerUnplugged ->
                notifySimple(
                    ID_CHARGER,
                    AlertChannels.NOTICE,
                    R.string.native_notif_charger_title,
                    R.string.native_notif_charger_text,
                )
            Notice.SecurityWarning ->
                notifySimple(
                    ID_SECURITY,
                    AlertChannels.NOTICE,
                    R.string.native_notif_security_title,
                    R.string.core_wrong_key_attempt,
                )
            is Notice.MissedEvents -> missedEvents(notice)
        }
    }

    private fun notifySimple(id: Int, channel: String, title: Int, text: Int) {
        nm.notify(id, simple(channel, context.getString(title), context.getString(text)))
    }

    private fun peerStopped() {
        // One connection haptic and one soft tone, no loop (alpha-ux-flows §3.4).
        haptics.play(HapticPattern.CONNECTION)
        tones.playSoft(tone())
        nm.notify(
            ID_PEER_STOPPED,
            linkNotification(
                AlertChannels.ALARM_LINK,
                R.string.native_notif_peer_stopped_text,
                high = true,
                title = R.string.native_notif_peer_stopped_title,
            ),
        )
    }

    private fun linkRestored(notice: Notice.LinkRestored) {
        if (maxLevelInOutage >= 2) haptics.play(HapticPattern.SHORT)
        maxLevelInOutage = 0
        nm.cancel(ID_LINK_ALARM)
        nm.notify(
            ID_RESTORED,
            simple(
                AlertChannels.INFO,
                context.getString(R.string.native_notif_restored_title),
                context.getString(
                    R.string.native_notif_restored_text,
                    durationWords(notice.downMs, context.resources.durationStrings()),
                ),
                timeoutMs = AlertPolicy.RESTORED_NOTICE_MS,
            ),
        )
    }

    private fun lowBattery(notice: Notice.LowBattery) {
        val pct = notice.pct.toString()
        if (!notice.critical) {
            nm.notify(
                ID_BATTERY,
                simple(
                    AlertChannels.NOTICE,
                    context.getString(R.string.native_notif_battery_low_title),
                    context.getString(R.string.native_notif_battery_low_text, pct),
                ),
            )
            return
        }
        haptics.play(HapticPattern.CONNECTION)
        tones.playSoft(tone())
        nm.notify(
            ID_BATTERY,
            simple(
                AlertChannels.ALARM_LINK,
                context.getString(R.string.native_notif_battery_critical_title),
                context.getString(R.string.native_notif_battery_critical_text, pct),
            ),
        )
    }

    private fun missedEvents(notice: Notice.MissedEvents) {
        val d = durationWords(notice.downMs, context.resources.durationStrings())
        val text =
            when (notice.count) {
                null -> context.getString(R.string.native_notif_missed_unknown, d)
                0 -> context.getString(R.string.native_notif_missed_none, d)
                else ->
                    context.getString(
                        R.string.native_notif_missed_count,
                        notice.count.toString(),
                        d,
                    )
            }
        nm.notify(
            ID_MISSED,
            simple(AlertChannels.INFO, context.getString(R.string.native_notif_missed_title), text),
        )
    }

    override fun clear() = onMain {
        stopLinkLoops()
        stopNoiseHaptics()
        tones.stop()
        haptics.cancel()
        listOf(
                ID_LINK_INFO,
                ID_LINK_ALARM,
                ID_NOISE,
                ID_PEER_STOPPED,
                ID_RESTORED,
                ID_BATTERY,
                ID_CHARGER,
                ID_SECURITY,
                ID_MISSED,
                ID_FGS,
            )
            .forEach(nm::cancel)
        linkPlan = LinkFeedbackPlan()
        lastLink = null
        fgsLost = false
        maxLevelInOutage = 0
    }

    // ---- loops -------------------------------------------------------------------------------

    private fun applyLinkLoops(plan: LinkFeedbackPlan) {
        if (loopStale(plan.hapticEveryMs, linkPlan.hapticEveryMs, linkHapticLoop)) {
            linkHapticLoop?.let(handler::removeCallbacks)
            linkHapticLoop = null
            plan.hapticEveryMs?.let { every ->
                linkHapticLoop = repeat(every) { haptics.play(HapticPattern.CONNECTION) }
            }
        }
        if (loopStale(plan.toneEveryMs, linkPlan.toneEveryMs, toneLoop)) {
            toneLoop?.let(handler::removeCallbacks)
            toneLoop = null
            plan.toneEveryMs?.let { every -> toneLoop = repeat(every) { tones.playSoft(tone()) } }
        }
        if (plan.continuousAlarm) tones.startAlarm(tone())
        else if (linkPlan.continuousAlarm) tones.stop()
        if (plan.silent) haptics.cancel()
    }

    /** A loop restarts when its interval changed or it should run but does not. */
    private fun loopStale(newEveryMs: Long?, oldEveryMs: Long?, loop: Runnable?): Boolean {
        if (newEveryMs != oldEveryMs) return true
        return loop == null && newEveryMs != null
    }

    private fun stopLinkLoops() {
        linkHapticLoop?.let(handler::removeCallbacks)
        toneLoop?.let(handler::removeCallbacks)
        linkHapticLoop = null
        toneLoop = null
        tones.stop()
        haptics.cancel()
    }

    private fun startNoiseHaptics() {
        stopNoiseHaptics()
        noiseHapticLoop =
            repeat(AlertPolicy.NOISE_HAPTIC_INTERVAL_MS) { haptics.play(HapticPattern.NOISE) }
    }

    private fun stopNoiseHaptics() {
        noiseHapticLoop?.let(handler::removeCallbacks)
        noiseHapticLoop = null
    }

    /** Runs [action] now and every [everyMs] until its callbacks are removed. */
    private fun repeat(everyMs: Long, action: () -> Unit): Runnable {
        val r =
            object : Runnable {
                override fun run() {
                    action()
                    handler.postDelayed(this, everyMs)
                }
            }
        r.run()
        return r
    }

    private fun onMain(block: () -> Unit) {
        if (Looper.myLooper() == Looper.getMainLooper()) block() else handler.post(block)
    }

    // ---- notifications ------------------------------------------------------------------------

    private fun canFullScreen(): Boolean =
        Build.VERSION.SDK_INT < Build.VERSION_CODES.UPSIDE_DOWN_CAKE || nm.canUseFullScreenIntent()

    private fun noiseNotification(
        title: Int,
        text: Int,
        fullScreen: Boolean,
        discreet: Boolean,
    ): Notification {
        val builder =
            NotificationCompat.Builder(context, AlertChannels.ALARM_NOISE)
                .setSmallIcon(NotificationIcons.forRole(role()))
                .setContentTitle(context.getString(title))
                .setContentText(context.getString(text))
                .setCategory(NotificationCompat.CATEGORY_ALARM)
                .setPriority(NotificationCompat.PRIORITY_MAX)
                .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
                .setOnlyAlertOnce(true)
                .setPublicVersion(publicVersion(AlertChannels.ALARM_NOISE))
                .setContentIntent(activity(AlertIntents.KIND_NOISE, ID_NOISE))
                .addAction(
                    0,
                    context.getString(R.string.native_notif_action_stop_sound),
                    receiver(AlertIntents.ACTION_STOP_SOUND),
                )
                .addAction(
                    0,
                    context.getString(R.string.native_notif_action_snooze10),
                    receiver(AlertIntents.ACTION_SNOOZE_10),
                )
        // Discreet: the child's audio is off, so the notification offers to listen (Android shows
        // at most three actions).
        if (discreet)
            builder.addAction(
                0,
                context.getString(R.string.native_notif_action_listen),
                receiver(AlertIntents.ACTION_LISTEN),
            )
        // Without the permission (Android 14+) the notification still appears as a heads-up.
        if (fullScreen && canFullScreen())
            builder.setFullScreenIntent(activity(AlertIntents.KIND_NOISE, ID_NOISE), true)
        return builder.build()
    }

    private fun linkNotification(
        channel: String,
        text: Int,
        high: Boolean,
        title: Int = R.string.native_notif_app_title,
        withAck: Boolean = false,
    ): Notification {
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
                .setContentIntent(
                    if (high) activity(AlertIntents.KIND_LINK, ID_LINK_ALARM) else mainIntent()
                )
        if (high) {
            b.setCategory(NotificationCompat.CATEGORY_ALARM)
                .setPriority(NotificationCompat.PRIORITY_MAX)
            if (canFullScreen())
                b.setFullScreenIntent(activity(AlertIntents.KIND_LINK, ID_LINK_ALARM), true)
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

    private fun simple(
        channel: String,
        title: String,
        text: String,
        timeoutMs: Long? = null,
    ): Notification =
        NotificationCompat.Builder(context, channel)
            .setSmallIcon(NotificationIcons.forRole(role()))
            .setContentTitle(title)
            .setContentText(text)
            .setAutoCancel(true)
            .setVisibility(NotificationCompat.VISIBILITY_PRIVATE)
            .setPublicVersion(publicVersion(channel))
            .setContentIntent(mainIntent())
            .apply {
                if (channel == AlertChannels.ALARM_LINK)
                    setCategory(NotificationCompat.CATEGORY_ALARM)
                timeoutMs?.let(::setTimeoutAfter)
            }
            .build()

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

    private fun activity(kind: String, requestCode: Int): PendingIntent =
        PendingIntent.getActivity(
            context,
            requestCode,
            Intent(context, entryPoints.alertActivity)
                .putExtra(AlertIntents.EXTRA_KIND, kind)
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

    private companion object {
        val CALM_PHASES = setOf(LinkPhase.CONNECTED, LinkPhase.IDLE, LinkPhase.STOPPED)

        const val ID_LINK_INFO = 2001
        const val ID_LINK_ALARM = 2002
        const val ID_FGS = 2010
        const val ID_NOISE = 2003
        const val ID_PEER_STOPPED = 2004
        const val ID_RESTORED = 2005
        const val ID_BATTERY = 2006
        const val ID_CHARGER = 2007
        const val ID_SECURITY = 2008
        const val ID_MISSED = 2009
    }
}
