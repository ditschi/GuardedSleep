package org.guardedsleep.app.link

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import org.guardedsleep.app.readiness.ReadinessChecker
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.PairingState

/** What the controller keeps for itself that a run's callbacks may call back into. */
internal interface HostCallbacks {
    fun stopMonitoring()

    fun clearResume()

    fun refreshApp()

    fun refreshReadiness()
}

/** The collaborators [ControllerRunHost] routes a run's callbacks to. */
internal class RunHostParts(
    val slot: RunSlot,
    val network: NetworkWatcher,
    val lanSession: LanSession,
    val parentModel: ParentModel,
    val babyModel: BabyModel,
    val devSound: DevSoundRelay,
    val lastUsed: LastUsedKeeper,
    val ownGates: OwnGateKeeper,
    val forgetter: ConnectionForgetter,
    val settingsRepo: SettingsRepository,
    val foreground: ForegroundGuard,
    val readiness: ReadinessProvider,
    val pairing: MutableStateFlow<PairingState?>,
    val clock: Clock,
)

/**
 * What a run's core-thread callbacks may do to the controller's state: end a pending run, publish
 * the pairing, forget a removed parent. Every callback of an old run is dropped by [isCurrent].
 */
internal class ControllerRunHost(
    private val parts: RunHostParts,
    private val callbacks: HostCallbacks,
) : RunHost {
    @Volatile private var lastReadinessAt = parts.clock.elapsedMs()

    override val parentModel: ParentModel
        get() = parts.parentModel

    override val babyModel: BabyModel
        get() = parts.babyModel

    override val devSound = parts.devSound

    override val lastUsed = parts.lastUsed

    override val ownGates = parts.ownGates

    override fun isCurrent(r: Run) = parts.slot.current === r

    override fun isLinkOfCurrent(r: Run) = parts.slot.current?.allLinks?.contains(r) == true

    override fun endPendingRun(r: Run) {
        if (!parts.slot.takeIfCurrent(r)) return
        parts.network.stop()
        parts.lanSession.inviteEnded()
        r.runner.stop()
        parts.parentModel.reset()
        parts.babyModel.reset()
    }

    override fun stopMonitoring() = callbacks.stopMonitoring()

    override fun clearResume() = callbacks.clearResume()

    override fun publishPairing(state: PairingState) = parts.pairing.update { state }

    override fun pairingCompleted(slot: ConnectionId) {
        parts.settingsRepo.update { it.copy(monitoringActive = true, pairingId = slot.value) }
        callbacks.refreshApp()
        parts.foreground.start()
    }

    override fun refreshReadiness() = callbacks.refreshReadiness()

    override fun connectionsChanged() = callbacks.refreshApp()

    override fun parentRemoved(r: Run) {
        parts.forgetter.removedByManager(r.slot)
        parts.babyModel.onManageChange()
        // A kept tombstone stays a seat until the core ends it.
        val current = parts.slot.current
        if (r !== current && r.tombstoneSlot == null) {
            current?.let { it.extras = it.extras - r }
            r.runner.abort()
        }
    }

    override fun recheckReadinessIfDue(at: ElapsedMs) {
        if (at.value - lastReadinessAt < ReadinessChecker.RECHECK_MS) return
        lastReadinessAt = at.value
        callbacks.refreshReadiness()
    }

    override fun ownBattery() = parts.readiness.ownBattery()
}
