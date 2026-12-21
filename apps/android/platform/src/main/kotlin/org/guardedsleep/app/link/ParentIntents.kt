package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.alerts.NoiseKind
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChildModeUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TalkPermission
import uniffi.guardedsleep_core.ChildStateMode
import uniffi.guardedsleep_core.ChildStateReason
import uniffi.guardedsleep_core.LinkInput

/** The parent's actions on the current run: each one asks the core or updates the parent model. */
internal class ParentIntents(
    private val settingsRepo: SettingsRepository,
    private val parentModel: ParentModel,
    private val alerts: AlertSink,
    private val clock: Clock,
    private val talkGate: TalkGate,
    private val inviteGate: InviteGate,
    private val currentRun: () -> Run?,
) {
    private fun parentRun(): Run? = currentRun()?.takeIf { it.role == Role.PARENT }

    /** Hands the alert setting of the session to the core and shows it; parent runs only. */
    fun sendAlertSetting(setting: AlertSettingUi, runner: LinkRunner? = parentRun()?.runner) {
        runner ?: return
        AlertSettingSync.send(runner, setting)
        parentModel.setAlertSetting(setting)
    }

    /** A parent run began: the stored session state goes to the media engine and the core. */
    fun onRunStarted(runner: LinkRunner, s: SettingsState) {
        runner.media {
            it.setPlaybackGainPct(s.alertGainPct)
            it.setSpeakerOnly(s.alertOutput == AlertOutput.SPEAKER_ONLY)
        }
        restorePause(runner)
        sendAlertSetting(s.defaultAlertSetting, runner)
        restoreGentleStart(runner)
    }

    fun manageInput(input: LinkInput) {
        parentRun()?.runner?.input(input)
    }

    fun requestManagePlaces() = manageInput(LinkInput.RequestManageList)

    fun removeParentDevice(id: Long) = manageInput(LinkInput.RemoveParentDevice(id.toUInt()))

    /**
     * The lock fact is asked now, not cached (`parent-invite` "Unlocked device only"): only an
     * unlocked device sends the request, a locked one asks the system to unlock and keeps nothing
     * waiting, any other answer does nothing.
     */
    fun requestInvite() {
        val r = parentRun() ?: return
        when (inviteGate.lock()) {
            InviteLock.UNLOCKED -> Unit
            InviteLock.KEYGUARD -> return inviteGate.requestUnlock()
            InviteLock.NO_SECURE_LOCK,
            InviteLock.UNKNOWN -> return
        }
        val s = parentModel.state.value
        if (s.manageEntry != ManageEntryUi.AVAILABLE || s.link.phase != LinkPhase.CONNECTED) return
        parentModel.inviteRequested()
        r.runner.input(LinkInput.RequestInvite)
    }

    /** Cancel, a lock or leaving the screen: the baby unit is told and the invite is cleared. */
    fun cancelInvite() {
        val r = parentRun() ?: return
        if (parentModel.state.value.invite == null) return
        r.runner.input(LinkInput.CancelInvite)
        parentModel.inviteEnded()
    }

    /** "Add" counts only while the device is unlocked; otherwise it is a cancel. */
    fun confirmInvite(accept: Boolean) {
        val r = parentRun() ?: return
        if (accept && inviteGate.lock() != InviteLock.UNLOCKED) return cancelInvite()
        if (parentModel.state.value.invite == null) return
        r.runner.input(LinkInput.ConfirmInvite(accept))
        parentModel.inviteEnded()
    }

    fun acknowledgeRemovalNotice() = parentModel.acknowledgeRemovalNotice()

    fun setListen(mode: ListenMode) {
        val r = currentRun() ?: return
        if (parentModel.setListen(mode, ElapsedMs(clock.elapsedMs()))) {
            r.runner.input(LinkInput.SetListen(mode != ListenMode.OFF))
        }
    }

    /** "+1 min": the core moves its own end; only while a Listen runs. */
    fun extendListen() {
        val r = currentRun() ?: return
        if (parentModel.state.value.listen == ListenMode.OFF) return
        r.runner.input(LinkInput.ExtendListen)
    }

    /** "I'm going to the child": a visit; the core asks the hub to silence the other device. */
    fun goToTheChild() = startChild(ChildModeUi.VISIT, ChildStateMode.VISIT)

    /** "Stay with the child": no end time, the core asks only once after 8 h. */
    fun stayWithTheChild() = startChild(ChildModeUi.STAY, ChildStateMode.STAY)

    private fun startChild(ui: ChildModeUi, mode: ChildStateMode) {
        val r = currentRun() ?: return
        if (parentModel.childStarted(ui, ElapsedMs(clock.elapsedMs())))
            r.runner.input(LinkInput.StartChildState(mode))
    }

    /** "Yes" to "Still with the child?" (and the loud-child question). */
    fun confirmStillWithTheChild() {
        val r = currentRun() ?: return
        if (parentModel.childConfirmed(ElapsedMs(clock.elapsedMs())))
            r.runner.input(LinkInput.ConfirmChildState)
    }

    /** "No longer with the child". */
    fun leaveTheChild() {
        val r = currentRun() ?: return
        if (parentModel.childLeft(ElapsedMs(clock.elapsedMs())))
            r.runner.input(LinkInput.EndChildState(ChildStateReason.ENDED))
    }

    /** "Alerts on" on the other device's line: the core ends the hub's lease. */
    fun alertsOn() {
        val r = currentRun() ?: return
        if (parentModel.otherChildEnded(ElapsedMs(clock.elapsedMs())))
            r.runner.input(LinkInput.AlertsOn)
    }

    fun requestTestAlert() {
        val r = currentRun()
        if (r != null && parentModel.state.value.link.phase == LinkPhase.CONNECTED) {
            r.runner.requestLocalTest()
        } else {
            // Tested this phone only: the chain runs locally with the baby phone not involved.
            alerts.noiseAlert(NoiseKind.NEW, probe = true)
            settingsRepo.update { it.copy(lastTestWallMs = clock.wallMs()) }
        }
    }

    /** The core owns the length (10 minutes), the cap and the breakthrough; this only asks. */
    fun startPause() {
        currentRun()?.runner?.input(LinkInput.StartPause)
    }

    fun extendPause() {
        currentRun()?.runner?.input(LinkInput.ExtendPause)
    }

    fun endPause() {
        currentRun()?.runner?.input(LinkInput.EndPause)
    }

    /**
     * A stored pause continues in a new link run: the wall-clock end is converted to the core's
     * clock (an expired one is not restored).
     */
    fun restorePause(runner: LinkRunner) {
        val untilWall = settingsRepo.current.pauseUntilWallMs ?: return
        val remainingMs = untilWall - clock.wallMs()
        if (remainingMs <= 0) return
        runner.input(LinkInput.RestorePause(clock.elapsedMs().toULong() + remainingMs.toULong()))
    }

    /** A new parent run: a stored open gentle start continues, if any. */
    private fun restoreGentleStart(runner: LinkRunner) {
        restoreSoftWindow(runner)
        parentModel.showStoredSoftWindow(settingsRepo.current.softWindowUntilWallMs)
    }

    /**
     * A stored open soft window continues in a new link run: the wall-clock end is converted to the
     * core's clock; an expired one is dropped, not restored.
     */
    private fun restoreSoftWindow(runner: LinkRunner) {
        val untilWall = settingsRepo.current.softWindowUntilWallMs ?: return
        val remainingMs = untilWall - clock.wallMs()
        if (remainingMs <= 0) {
            settingsRepo.update { it.copy(softWindowUntilWallMs = null) }
            return
        }
        runner.input(
            LinkInput.RestoreSoftWindow(clock.elapsedMs().toULong() + remainingMs.toULong())
        )
    }

    fun acknowledgeAlarm() {
        currentRun()?.runner?.input(LinkInput.AcknowledgeAlarm)
    }

    fun requestSilenceBaby() {
        val r = currentRun() ?: return
        parentModel.requestSilence(ElapsedMs(clock.elapsedMs()))
        r.runner.input(LinkInput.RequestQuiet)
    }

    fun tryReconnectNow() {
        currentRun()?.runner?.input(LinkInput.NetworkAvailable)
    }

    fun keepTrying() {
        parentModel.keepTrying()
        currentRun()?.runner?.input(LinkInput.KeepTrying)
    }

    /**
     * The baby's own hub opens the window; a parent asks only over a trusted live link. The hub
     * decides about limits and open windows.
     */
    fun letAnotherParentJoin() {
        val r = currentRun() ?: return
        if (r.role == Role.BABY) {
            r.runner.reopenJoin()
        } else if (parentModel.state.value.link.phase == LinkPhase.CONNECTED) {
            r.runner.input(LinkInput.RequestRejoin)
        }
    }

    fun acknowledgePeerStopped() {
        val r = parentRun() ?: return
        // The core decides: it stops only while the link is still `peer_stopped`. The run ends when
        // its status says stopped (`RunListener.onStatus`).
        r.ackStopPending = true
        r.runner.input(LinkInput.AcknowledgePeerStopped)
    }

    fun setTalk(pressed: Boolean) {
        val r = parentRun() ?: return
        if (!pressed) {
            r.runner.input(LinkInput.SetTalk(false))
            return
        }
        // No permission, no request: the sheet asks first (never during a hold).
        if (!talkGate.micPermission()) {
            parentModel.setTalkPermission(TalkPermission.NEEDED)
            return
        }
        // Over the keyguard nothing may talk to the child.
        if (!talkGate.talkAllowed()) return
        parentModel.talkPressed()
        r.runner.input(LinkInput.SetTalk(true))
    }

    fun interruptTalk() {
        val r = parentRun() ?: return
        if (parentModel.talkActive()) r.runner.input(LinkInput.SetTalk(false))
    }

    fun talkPermissionResult(granted: Boolean) =
        parentModel.setTalkPermission(
            if (granted) TalkPermission.JUST_GRANTED else TalkPermission.REFUSED
        )

    fun dismissTalkPermission() = parentModel.setTalkPermission(TalkPermission.NONE)
}
