package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.LinkSnapshot
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.alerts.Notice
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.LinkInput

/** What the parent model asks the platform to do: media mute, listen stop and persisted choices. */
internal class ParentRunEffects(
    private val settingsRepo: SettingsRepository,
    private val alerts: AlertSink,
    private val currentRun: () -> Run?,
) : ParentEffects {
    override fun muteRemote(muted: Boolean) {
        currentRun()?.runner?.media { it.setPlaybackMuted(muted) }
    }

    override fun listenStopped() {
        currentRun()?.runner?.input(LinkInput.SetListen(false))
    }

    override fun testAlertArrived(wallMs: Long) {
        settingsRepo.update { it.copy(lastTestWallMs = wallMs) }
    }

    override fun pauseChanged(untilWallMs: Long?, noiseSeen: Boolean) {
        settingsRepo.update {
            it.copy(
                pauseUntilWallMs = untilWallMs,
                pauseNoiseSeen = untilWallMs != null && noiseSeen,
            )
        }
    }

    override fun softWindowOpened(untilWallMs: Long) {
        settingsRepo.update { it.copy(softWindowUntilWallMs = untilWallMs) }
    }

    override fun softWindowClosed() {
        settingsRepo.update { it.copy(softWindowUntilWallMs = null) }
    }

    // The tone belongs to a run: a stopped link plays nothing.
    override fun alertTone(index: Int) {
        if (currentRun() != null) {
            // Gate evidence only: the event name, never the step (guardrail 6).
            PocLog.event("alert_tone")
            alerts.warningTone()
        }
    }

    // The user's gain scales the highest step; the lower steps are fixed fractions of it.
    override fun alertGain(pct: Int) {
        // Gate evidence only: the event name, never the level or the step (guardrail 6).
        PocLog.event("alert_audio")
        val gain = settingsRepo.flow.value.settings.alertGainPct * pct / 100
        currentRun()?.runner?.media { it.setPlaybackGainPct(gain) }
    }

    override fun alertEnded() {
        val gain = settingsRepo.flow.value.settings.alertGainPct
        currentRun()?.runner?.media { it.setPlaybackGainPct(gain) }
    }
}

/**
 * A parent alert sound ends a running talk first (`alert_preempts_talk`): the sink asks the core
 * before it sounds anything.
 */
internal class PreemptingAlertSink(
    private val alerts: AlertSink,
    private val currentRun: () -> Run?,
    private val talkActive: () -> Boolean,
) : AlertSink by alerts {
    private fun preempt() {
        val r = currentRun() ?: return
        if (r.role == Role.PARENT && talkActive()) r.runner.input(LinkInput.AlertPreemptsTalk)
    }

    override fun linkState(snapshot: LinkSnapshot) {
        if (snapshot.level >= 2) preempt()
        alerts.linkState(snapshot)
    }

    override fun linkLost(downMs: Long) {
        preempt()
        alerts.linkLost(downMs)
    }

    override fun noiseAlert(kind: NoiseKind, probe: Boolean) {
        preempt()
        alerts.noiseAlert(kind, probe)
    }

    // Only the notices that play a tone (`AlertController`: peerStopped, critical battery); a
    // silent one must not end a talk.
    override fun notice(notice: Notice) {
        when (notice) {
            Notice.PeerStopped -> preempt()
            is Notice.LowBattery -> if (notice.critical) preempt()
            else -> Unit
        }
        alerts.notice(notice)
    }
}
