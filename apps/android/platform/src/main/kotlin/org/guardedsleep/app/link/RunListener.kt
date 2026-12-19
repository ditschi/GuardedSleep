package org.guardedsleep.app.link

import org.guardedsleep.app.config.DebugOptions
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.pairing.StoredOwnGate
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.GateSource
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus

/** What a [RunListener] needs from the [LinkController] that owns its run. */
internal interface RunHost {
    val parentModel: ParentModel
    val babyModel: BabyModel

    /** True while [r] is the controller's current run; callbacks of an old run are dropped. */
    fun isCurrent(r: Run): Boolean

    /** True while [r] is the current run or one of its hub's further links. */
    fun isLinkOfCurrent(r: Run): Boolean

    /** Records the day of a verified session in the pairing record. */
    val lastUsed: LastUsedKeeper

    /** Baby: the per-pairing gate values a parent set, written after a pause. */
    val ownGates: OwnGateKeeper

    /** Ends a pairing run that failed or expired, if [r] is still the current run. */
    fun endPendingRun(r: Run)

    fun stopMonitoring()

    /**
     * The core ended the session without a user stop (`places_full`): monitoring is off and no
     * resume state is left, but the run stays until its notice is acknowledged.
     */
    fun clearResume()

    fun publishPairing(state: PairingState)

    /** The pairing link became the monitoring run of [slot]. */
    fun pairingCompleted(slot: ConnectionId)

    fun refreshReadiness()

    /** A parent link of the baby hub became (or stopped being) verified: the lists show it. */
    fun connectionsChanged()

    /**
     * A manager removed the parent device of [r] (`parent-manager-role`): the hub forgot its link,
     * so its record and key go, and a seat that only served it ends.
     */
    fun parentRemoved(r: Run)

    /** Re-checks the parent's readiness when the last check is old enough. */
    fun recheckReadinessIfDue(at: ElapsedMs)

    fun ownBattery(): OwnBattery?

    /** The dev-only sound collector's door; does nothing in release builds. */
    val devSound: DevSoundRelay
        get() = DevSoundRelay.NONE
}

/** Receives the core thread's callbacks of one run and routes them to the models and the record. */
internal class RunListener(
    private val r: Run,
    private val host: RunHost,
    private val recorder: PairingRecorder,
) : LinkListener {
    private val isParent
        get() = r.role == Role.PARENT

    // A tombstone seat answers `places_removed` only: it has no models, record or readings.
    private val quiet
        get() = r.tombstoneSlot != null

    override fun onStatus(status: LinkStatus, at: ElapsedMs) {
        if (!host.isCurrent(r) || quiet) return
        if (isParent) host.parentModel.onStatus(status, at) else host.babyModel.onStatus(status, at)
        onPairingStatus(status)
        val verified = status.state == LinkState.CONNECTED
        val changed = r.verified != verified
        r.verified = verified
        if (changed && r.role == Role.BABY) host.connectionsChanged()
        host.lastUsed.touch(r)
        if (r.ackStopPending) resolveAckStop(status)
        if (shouldAutoListen(status)) {
            r.autoListenDone = true
            host.parentModel.setListen(ListenMode.ON, at)
            r.runner.input(LinkInput.SetListen(true))
        }
    }

    private fun shouldAutoListen(status: LinkStatus): Boolean {
        if (status.state != LinkState.CONNECTED || r.autoListenDone) return false
        return isParent && DebugOptions.autoListen
    }

    private fun resolveAckStop(status: LinkStatus) {
        when (status.state) {
            LinkState.STOPPED -> {
                r.ackStopPending = false
                host.stopMonitoring()
            }
            // The core ignored the tap (the baby device started again): nothing to stop.
            LinkState.CONNECTING,
            LinkState.RECONNECTING,
            LinkState.CONNECTED -> r.ackStopPending = false
            else -> Unit
        }
    }

    override fun onEvent(event: LinkEvent, at: ElapsedMs) {
        // A hub's further links are not "current" runs; their own gate changes still count.
        if (ownGateEvent(event)) return
        if (!host.isCurrent(r) || quiet) return
        persist(event)
        if (isParent) joinerEvent(event)
        if (isParent && event is LinkEvent.PeerHeartbeat) {
            // Gate evidence: liveness by heartbeats while the quiet baby sends no audio.
            PocLog.event("heartbeat_rx", "n" to ++r.heartbeatsRx)
        }
        if (isParent) host.parentModel.onEvent(event, at) else host.babyModel.onEvent(event, at)
        if (!isParent) host.devSound.event(event, at)
    }

    private fun isParentRunInForce() = isParent && host.isCurrent(r) && !quiet

    override fun onBatchEnd(at: ElapsedMs) {
        if (isParentRunInForce()) host.parentModel.onBatchEnd(at)
    }

    /**
     * A parent's change of its own link's gate (`parent-adjusts-sensitivity`): this run's slot
     * names the parent, the board shows it and the keeper stores it. Other gate events go on.
     */
    private fun ownGateEvent(event: LinkEvent): Boolean {
        if (!isBabyHubSeat()) return false
        if (event !is LinkEvent.NoiseGateChanged || event.source != GateSource.PARENT) return false
        val gate = StoredOwnGate(event.threshold, event.holdMs.toLong(), event.windowMs.toLong())
        if (isRestoreEcho(gate)) {
            // The echo of our own restore after a start: the chip returns, no "changed" line.
            r.ownGateRestoring = false
            host.babyModel.onParentGateRestored(r.slot, gate)
            return true
        }
        r.ownGateRestoring = false
        host.babyModel.onParentGate(r.slot, gate)
        host.ownGates.changed(r, gate)
        return true
    }

    private fun isBabyHubSeat() = !isParent && !quiet && host.isLinkOfCurrent(r)

    private fun isRestoreEcho(gate: StoredOwnGate) = r.ownGateRestoring && gate == r.ownGateWanted

    /** The joining device's own screen: its check code and the "not accepted" answer. */
    private fun joinerEvent(event: LinkEvent) {
        val pending = r.pending ?: return
        when (event) {
            is LinkEvent.CheckCode -> {
                pending.checkCode = event.code
                val hint = if (pending.unreachableShown) PairingError.UNREACHABLE else null
                host.publishPairing(JoinerView.connecting(pending, hint))
            }
            is LinkEvent.InviteDeclined -> {
                host.publishPairing(JoinerView.declined())
                host.endPendingRun(r)
            }
            else -> Unit
        }
    }

    private fun persist(event: LinkEvent) {
        when (event) {
            is LinkEvent.ParentPinned ->
                try {
                    parentPinned(event.secret.bytes, event.windowUntilS?.toLong())
                } finally {
                    // Our copies are the base64 text in the record and the run; wipe the event's
                    // bytes.
                    event.secret.bytes.fill(0)
                }
            is LinkEvent.MailboxesUpdated -> recorder.persistMailboxes(r, event.mailboxes)
            is LinkEvent.ParentConnected -> recorder.nameFromPeer(r, event.name)
            is LinkEvent.BabyConnected -> recorder.nameFromPeer(r, event.name)
            else -> Unit
        }
    }

    private fun parentPinned(secret: ByteArray, untilS: Long?) {
        val saved = recorder.persistParentSecret(r, secret, untilS) ?: return
        if (r.role == Role.BABY) completePairing(saved)
    }

    override fun onTick(at: ElapsedMs) {
        if (!host.isCurrent(r) || quiet) return
        if (isParent) {
            host.parentModel.onTick(at)
            host.recheckReadinessIfDue(at)
        } else {
            readOwnBatteryIfDue(at)
        }
        checkPairingTimers(at)
        // The date can change during a session; a pairing saved after its first status is covered
        // here too. The hub's other pairings are touched by the primary run's tick.
        host.lastUsed.touch(r)
        r.extras.forEach(host.lastUsed::touch)
    }

    private fun readOwnBatteryIfDue(at: ElapsedMs) {
        val last = r.lastOwnBatteryAt
        if (last != null && at - last < OWN_BATTERY_MS) return
        // The kiosk shows the baby's own battery; the UI reads no device state itself.
        r.lastOwnBatteryAt = at
        host.ownBattery()?.let { host.babyModel.onOwnBattery(it) }
    }

    override fun onMicLevel(rms: Double, at: ElapsedMs) {
        if (!host.isCurrent(r)) return
        host.babyModel.onMicLevel(rms, at)
        host.devSound.micLevel(rms, at)
    }

    override fun onRemoteLevel(rms: Double, at: ElapsedMs) {
        if (host.isCurrent(r)) host.parentModel.onRemoteLevel(rms, at)
    }

    override fun onTalkMicLevel(rms: Double, at: ElapsedMs) {
        if (host.isCurrent(r)) host.parentModel.onTalkMicLevel(rms, at)
    }

    override fun onInboundStats(stats: InboundAudioStats, at: ElapsedMs) {
        // The runner hands the loss to the core, which rates the link; the model keeps the path.
        if (!host.isCurrent(r)) return
        PocLog.event("stats", "packets_received" to stats.packetsReceived)
        host.parentModel.onInboundStats(stats, at)
    }

    override fun onTornDown() {
        if (!isParent) host.ownGates.flush(r)
    }

    override fun onClearResume() {
        if (host.isCurrent(r)) host.clearResume()
    }

    private fun onPairingStatus(status: LinkStatus) {
        val pending = r.pending ?: return
        when (status.state) {
            // The baby counts the pairing as complete only when it pinned the parent
            // (`ParentPinned`), not when the link connects: an unpinned baby has no parent.
            LinkState.CONNECTED -> if (isParent) completePairing(pending)
            LinkState.FAILED_NEEDS_USER -> pairingFailed(status)
            else -> Unit
        }
    }

    private fun pairingFailed(status: LinkStatus) {
        val error =
            if (status.key == "pairing_key_mismatch") PairingError.KEY_MISMATCH
            else PairingError.UNREACHABLE
        host.publishPairing(PairingState(PairingPhase.FAILED, error = error))
        PocLog.event("failed", "reason" to (status.key ?: "failed_needs_user"))
        host.endPendingRun(r)
    }

    /** The record is saved and the pairing link becomes the monitoring run. */
    private fun completePairing(pending: PendingPairing) {
        recorder.savePending(r, pending)
        pending.pinnedSecret?.fill(0)
        pending.pinnedSecret = null
        r.pending = null
        PocLog.event("pairing_saved")
        // The pairing link becomes the monitoring run; the other phone never sees a gap.
        host.pairingCompleted(r.slot)
        // Last, so a UI that reacts to PAIRED already sees a consistent monitoring state.
        host.publishPairing(PairingState(PairingPhase.PAIRED))
    }

    private fun checkPairingTimers(now: ElapsedMs) {
        val pending = r.pending ?: return
        if (isParent) parentUnreachableCheck(pending, now) else babyExpiryCheck(pending, now)
    }

    private fun babyExpiryCheck(pending: PendingPairing, now: ElapsedMs) {
        val expiry = pending.expiresAt ?: return
        if (now < expiry) return
        // The code is dead: close the room so nobody can still use it.
        host.publishPairing(PairingState(PairingPhase.EXPIRED))
        host.endPendingRun(r)
    }

    private fun parentUnreachableCheck(pending: PendingPairing, now: ElapsedMs) {
        if (pending.unreachableShown) return
        if (now - pending.startedAt < UNREACHABLE_AFTER_MS) return
        pending.unreachableShown = true
        host.publishPairing(JoinerView.connecting(pending, PairingError.UNREACHABLE))
    }

    private companion object {
        const val UNREACHABLE_AFTER_MS = 20_000L

        /** How often the baby kiosk's own battery is read. */
        const val OWN_BATTERY_MS = 5_000L
    }
}
