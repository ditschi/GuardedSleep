package org.guardedsleep.app.alerts

import android.app.NotificationManager
import android.content.Context
import android.os.Handler
import android.os.Looper
import java.text.DateFormat
import java.util.Date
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
import org.guardedsleep.app.wiring.EntryPoints
import uniffi.guardedsleep_core.AlarmTone
import uniffi.guardedsleep_core.connectedChime as coreConnectedChime
import uniffi.guardedsleep_core.resolveAlarmTone
import uniffi.guardedsleep_core.urgentTone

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
    private val toneId: () -> AlarmToneId = { AlarmTones.DEFAULT },
    private val tones: TonePlayer = TonePlayer(),
    /**
     * The role the device runs as (`SettingsState.role`), read when a notification is built to pick
     * its small icon ([NotificationIcons]).
     */
    private val role: () -> Role? = { null },
    /** The screen flash behind a seam; it accompanies alerts only while [flashEnabled]. */
    private val screenFlash: ScreenFlash = LitScreenFlash(),
    /** The stored screen-flash opt-in (`parent-alerts` "Screen flash option"); off by default. */
    private val flashEnabled: () -> Boolean = { false },
    /**
     * The stored "Also alert on my watch and wearables" setting (`SettingsState.alertWearables`);
     * off makes the alarm notifications local-only and stops their re-alerts.
     */
    private val alertWearables: () -> Boolean = { true },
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
    private val wakeLock = AlertWakeLock(baseContext)
    private val notifications =
        AlertNotifications({ context }, entryPoints, nm, role, alertWearables)
    private val flash = FlashDriver(screenFlash, flashEnabled, handler)

    // The running alert's notification and the claim state (`multi-parent-pairings` 7.3).
    private var noiseNotice: NoiseNotice? = null
    private var claimOffer = false
    private var claimSilenced = false

    // The connection alarm's notification, re-posted with alerting at level 3 (D1).
    private val linkLostNotice =
        LinkNotice(
            AlertChannels.ALARM_LINK,
            R.string.native_notif_link_lost_text,
            high = true,
            title = R.string.native_notif_link_lost_title,
            withAck = true,
        )
    private var linkAlarmStep = LinkAlarmStep.NONE

    override val flashLit: StateFlow<Boolean>
        get() = screenFlash.lit

    /** The core resolves the stored id; an unknown value is the default tone, never silence. */
    private fun tone(): AlarmTone = resolveAlarmTone(toneId().value)

    override val alarmTonePlayback: StateFlow<AlarmTonePlayback>
        get() = tones.playback

    override fun alarmToneChanged() = onMain {
        if (linkPlan.continuousAlarm) tones.startAlarm(tone())
    }

    override fun previewAlarmTone(id: AlarmToneId) = onMain { tones.preview(id) }

    override fun testAlarmTone(id: AlarmToneId) = onMain { tones.test(id) }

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
            nm.cancel(NotificationIds.LINK_INFO)
            nm.cancel(NotificationIds.LINK_ALARM)
            linkAlarmStep = LinkAlarmStep.NONE
            stopLinkLoops()
            linkPlan = plan
            flash.link = false
            flash.update()
            return
        }
        if (snapshot != null && isOutage(snapshot)) {
            maxLevelInOutage = maxOf(maxLevelInOutage, snapshot.level)
        }
        if (plan.notify == NotifyLevel.LOW && linkPlan.notify != NotifyLevel.LOW)
            notifyTrouble(plan)
        if (plan.notify == NotifyLevel.HIGH) notifyFailure(snapshot)
        realertAtLevel3(snapshot)
        applyLinkLoops(plan)
        linkPlan = plan
        flash.link = plan.continuousAlarm
        flash.update()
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

    /** Level 3 of an outage posts the connection alarm again with alerting, once. */
    private fun realertAtLevel3(snapshot: LinkSnapshot?) {
        if (linkAlarmStep != LinkAlarmStep.POSTED) return
        if (snapshot == null || snapshot.level < 3) return
        linkAlarmStep = LinkAlarmStep.REALERTED
        if (alertWearables())
            nm.notify(NotificationIds.LINK_ALARM, notifications.link(linkLostNotice, true))
    }

    private fun notifyTrouble(plan: LinkFeedbackPlan) {
        nm.notify(
            NotificationIds.LINK_INFO,
            notifications.link(
                LinkNotice(
                    AlertChannels.INFO,
                    R.string.native_notif_status_trouble,
                    high = false,
                )
            ),
        )
        if (plan.oneShotHaptic) haptics.play(HapticPattern.SHORT)
    }

    private fun notifyFailure(snapshot: LinkSnapshot?) {
        nm.cancel(NotificationIds.LINK_INFO)
        // Terminal failure of a link that worked: no LinkLost event comes, so raise the alarm
        // here.
        if (snapshot?.phase != LinkPhase.FAILED_NEEDS_USER) return
        if (linkPlan.notify == NotifyLevel.HIGH) return
        nm.notify(
            NotificationIds.LINK_ALARM,
            notifications.link(
                LinkNotice(
                    AlertChannels.ALARM_LINK,
                    R.string.native_notif_status_failed,
                    high = true,
                    title = R.string.native_notif_link_lost_title,
                )
            ),
        )
    }

    override fun backgroundProtection(lost: Boolean) = onMain {
        if (fgsLost == lost) return@onMain
        fgsLost = lost
        if (lost) {
            PocLog.event("alert_shown", "kind" to "fgs_missing")
            nm.notify(
                NotificationIds.FGS,
                notifications.link(
                    LinkNotice(
                        AlertChannels.ALARM_LINK,
                        R.string.native_notif_fgs_missing_text,
                        high = true,
                        title = R.string.native_notif_fgs_missing_title,
                    )
                ),
            )
        } else {
            nm.cancel(NotificationIds.FGS)
        }
        applyLink()
    }

    override fun linkLost(downMs: Long) = onMain {
        PocLog.event("alert_shown", "kind" to "link_lost")
        linkAlarmStep = LinkAlarmStep.POSTED
        // Level 2: the alarm alerts a watch, not only once.
        nm.notify(
            NotificationIds.LINK_ALARM,
            notifications.link(linkLostNotice, realert = alertWearables()),
        )
    }

    // The not-connected chain and the connection chime (`quiet-until-first-connection`): the core
    // decides every moment; here only the soft output, one vibration and the notifications.
    override fun chainTone(urgent: Boolean) = onMain {
        tones.playQuiet(if (urgent) urgentTone() else tone().soft)
        if (urgent) haptics.playQuiet(HapticPattern.SHORT)
    }

    override fun chainPrompt() = onMain {
        nm.notify(NotificationIds.CHAIN_PROMPT, notifications.chainPrompt())
    }

    override fun connectedChime() = onMain { tones.playQuiet(coreConnectedChime()) }

    override fun notConnectedNotification(shown: Boolean) = onMain {
        // Showing it again (keep trying) also takes the question away.
        nm.cancel(NotificationIds.CHAIN_PROMPT)
        if (shown) nm.notify(NotificationIds.NOT_CONNECTED, notifications.notConnected())
        else nm.cancel(NotificationIds.NOT_CONNECTED)
    }

    override fun placesFullNotification(shown: Boolean) = onMain {
        if (shown) {
            // The soft stage-1 tone, no vibration and no bypass: the parent was not listening.
            tones.playQuiet(tone().soft)
            nm.notify(NotificationIds.PLACES_FULL, notifications.placesFull())
        } else {
            nm.cancel(NotificationIds.PLACES_FULL)
        }
    }

    override fun removedNotification(shown: Boolean) = onMain {
        if (shown) {
            tones.playQuiet(tone().soft)
            nm.notify(NotificationIds.REMOVED, notifications.removed())
        } else {
            nm.cancel(NotificationIds.REMOVED)
        }
    }

    override fun removalNoticeNotification(shown: Boolean) = onMain {
        if (shown) nm.notify(NotificationIds.REMOVAL_NOTICE, notifications.removalNotice())
        else nm.cancel(NotificationIds.REMOVAL_NOTICE)
    }

    override fun noiseAlert(kind: NoiseKind, probe: Boolean) = onMain {
        wakeLock.acquire()
        // The child's audio is the alert; a preview must not run over it.
        tones.stopDemo()
        val title =
            if (probe) R.string.native_notif_noise_test_title else R.string.native_notif_noise_title
        val text =
            if (probe) R.string.native_notif_noise_test_text else R.string.native_notif_noise_text
        val notice =
            NoiseNotice(title, text, fullScreen = kind == NoiseKind.NEW, claim = claimOffer)
        noiseNotice = notice
        nm.notify(NotificationIds.NOISE, notifications.noise(notice))
        flash.noise = true
        flash.update()
    }

    /** The core's re-alert step: the running alert's notification alerts a watch again. */
    override fun notificationRealert() = onMain {
        if (!alertWearables()) return@onMain
        // No full-screen intent on a re-post: the alert already had its chance to take the screen.
        val notice = noiseNotice?.copy(fullScreen = false) ?: return@onMain
        nm.notify(NotificationIds.NOISE, notifications.noise(notice, realert = true))
    }

    /** The claim action shows on a running alert's notification while it is offered. */
    override fun claimOffered(offered: Boolean) = onMain {
        claimOffer = offered
        noiseNotice
            ?.takeIf { it.claim != offered }
            ?.let {
                val notice = it.copy(claim = offered, fullScreen = false)
                noiseNotice = notice
                nm.notify(NotificationIds.NOISE, notifications.noise(notice))
            }
    }

    /** Another parent device is going to the baby: this phone's own tone and haptics stop. */
    override fun claimedElsewhere(active: Boolean) = onMain {
        claimSilenced = active
        if (active) {
            stopNoiseHaptics()
            tones.stop()
        } else if (flash.noise) {
            startNoiseHaptics()
        }
    }

    override fun warningTone() = onMain { if (!claimSilenced) tones.playWarning(tone()) }

    override fun noiseEnded() = onMain {
        noiseNotice = null
        claimSilenced = false
        wakeLock.release()
        stopNoiseHaptics()
        flash.noise = false
        flash.update()
        nm.cancel(NotificationIds.NOISE)
    }

    override fun pulseOnce() = onMain { haptics.play(HapticPattern.SHORT) }

    override fun vibrate() = onMain { if (!claimSilenced) startNoiseHaptics() }

    override fun notice(notice: Notice) = onMain {
        when (notice) {
            Notice.PeerStopped -> peerStopped()
            is Notice.LinkRestored -> linkRestored(notice)
            is Notice.LowBattery -> lowBattery(notice)
            Notice.ChargerUnplugged ->
                notifySimple(
                    NotificationIds.CHARGER,
                    AlertChannels.NOTICE,
                    NoticeText(
                        R.string.native_notif_charger_title,
                        R.string.native_notif_charger_text,
                    ),
                )
            Notice.SecurityWarning ->
                notifySimple(
                    NotificationIds.SECURITY,
                    AlertChannels.NOTICE,
                    NoticeText(
                        R.string.native_notif_security_title,
                        R.string.core_wrong_key_attempt,
                    ),
                )
            is Notice.MissedEvents -> missedEvents(notice)
            is Notice.MissedAlert -> missedAlert(notice)
        }
    }

    private fun notifySimple(id: Int, channel: String, text: NoticeText) {
        val title = context.getString(text.title)
        nm.notify(
            id,
            notifications.plain(PlainNotice(channel, title, context.getString(text.body))),
        )
    }

    private fun peerStopped() {
        flash.faultOnce()
        // One connection haptic and one soft tone, no loop (alpha-ux-flows §3.4).
        haptics.play(HapticPattern.CONNECTION)
        tones.playSoft(tone())
        nm.notify(
            NotificationIds.PEER_STOPPED,
            notifications.link(
                LinkNotice(
                    AlertChannels.ALARM_LINK,
                    R.string.native_notif_peer_stopped_text,
                    high = true,
                    title = R.string.native_notif_peer_stopped_title,
                )
            ),
        )
    }

    private fun linkRestored(notice: Notice.LinkRestored) {
        if (maxLevelInOutage >= 2) haptics.play(HapticPattern.SHORT)
        maxLevelInOutage = 0
        nm.cancel(NotificationIds.LINK_ALARM)
        nm.notify(
            NotificationIds.RESTORED,
            notifications.plain(
                PlainNotice(
                    AlertChannels.INFO,
                    context.getString(R.string.native_notif_restored_title),
                    context.getString(
                        R.string.native_notif_restored_text,
                        durationWords(notice.downMs, context.resources.durationStrings()),
                    ),
                    timeoutMs = AlertPolicy.RESTORED_NOTICE_MS,
                )
            ),
        )
    }

    private fun lowBattery(notice: Notice.LowBattery) {
        val pct = notice.pct.toString()
        if (!notice.critical) {
            nm.notify(
                NotificationIds.BATTERY,
                notifications.plain(
                    PlainNotice(
                        AlertChannels.NOTICE,
                        context.getString(R.string.native_notif_battery_low_title),
                        context.getString(R.string.native_notif_battery_low_text, pct),
                    )
                ),
            )
            return
        }
        haptics.play(HapticPattern.CONNECTION)
        tones.playSoft(tone())
        flash.faultOnce()
        nm.notify(
            NotificationIds.BATTERY,
            notifications.plain(
                PlainNotice(
                    AlertChannels.ALARM_LINK,
                    context.getString(R.string.native_notif_battery_critical_title),
                    context.getString(R.string.native_notif_battery_critical_text, pct),
                )
            ),
        )
    }

    /** "Noise 03:02, no reaction": quiet, on the info channel, a tap opens the monitor. */
    private fun missedAlert(notice: Notice.MissedAlert) {
        val time = shortTime(notice.startedWallMs)
        nm.notify(
            MISSED_ALERT_TAG,
            NotificationIds.MISSED_ALERT,
            notifications.plain(
                PlainNotice(
                    AlertChannels.INFO,
                    context.getString(R.string.native_notif_missed_alert, time),
                    "",
                )
            ),
        )
    }

    private fun shortTime(wallMs: Long): String =
        DateFormat.getTimeInstance(DateFormat.SHORT, context.resources.configuration.locales[0])
            .format(Date(wallMs))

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
            NotificationIds.MISSED,
            notifications.plain(
                PlainNotice(
                    AlertChannels.INFO,
                    context.getString(R.string.native_notif_missed_title),
                    text,
                )
            ),
        )
    }

    override fun clear() = onMain {
        flash.clear()
        wakeLock.release()
        stopLinkLoops()
        stopNoiseHaptics()
        tones.stop()
        haptics.cancel()
        listOf(
                NotificationIds.LINK_INFO,
                NotificationIds.LINK_ALARM,
                NotificationIds.NOISE,
                NotificationIds.PEER_STOPPED,
                NotificationIds.RESTORED,
                NotificationIds.BATTERY,
                NotificationIds.CHARGER,
                NotificationIds.SECURITY,
                NotificationIds.MISSED,
                NotificationIds.FGS,
                NotificationIds.NOT_CONNECTED,
                NotificationIds.CHAIN_PROMPT,
            )
            .forEach(nm::cancel)
        nm.cancel(MISSED_ALERT_TAG, NotificationIds.MISSED_ALERT)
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

    private companion object {
        /** The tag that finds the missed alert notification (`missed_alert_notification`). */
        const val MISSED_ALERT_TAG = "missed_alert_notification"
        val CALM_PHASES = setOf(LinkPhase.CONNECTED, LinkPhase.IDLE, LinkPhase.STOPPED)
    }
}

/**
 * Where the connection alarm stands: not raised, raised (level 2) or re-posted with alerting (level
 * 3).
 */
private enum class LinkAlarmStep {
    NONE,
    POSTED,
    REALERTED,
}
