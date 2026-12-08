package org.guardedsleep.app.link

import java.security.SecureRandom
import kotlinx.coroutines.flow.MutableStateFlow
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.Role

/** What the pairing screens need from the controller: its runs and its state publication. */
internal interface PairingHost {
    fun stopMonitoring()

    fun stopRun(userStop: Boolean)

    fun startRun(spec: RunSpec)

    /** True while the current run is a pairing that is not stored yet. */
    fun pendingRun(): Boolean

    fun inviteUrls(): List<String>

    fun refreshApp()
}

/**
 * The pairing screens of both roles: the parent scans a code, the baby unit shows an invite. It
 * owns the [pairing] state and starts the run that carries the pairing handshake.
 */
internal class PairingFlow(
    private val settingsRepo: SettingsRepository,
    private val pairings: RolePairings,
    private val connections: ConnectionBook,
    private val talkGate: TalkGate,
    private val lanSession: LanSession,
    private val random: SecureRandom,
    private val clock: Clock,
    private val pairing: MutableStateFlow<PairingState?>,
    private val host: PairingHost,
) {
    fun start() {
        when (settingsRepo.current.role) {
            Role.PARENT -> startParentScan()
            Role.BABY -> startBabyInvite()
            null -> Unit
        }
    }

    private fun startParentScan() {
        // The parent only scans; no run starts until a code is submitted. At the cap nothing is
        // added (the screens hide the button).
        if (pairings.freeId(Role.PARENT) == null) return
        // "Pair again" from the monitor screen: stop first (user stop), so the scan screen shows
        // at once instead of waiting behind a running session.
        if (settingsRepo.current.monitoringActive) host.stopMonitoring()
        cancel()
        pairing.value = PairingState(PairingPhase.SCANNING)
    }

    private fun startBabyInvite() {
        // No microphone, no code and no connection: the screen says why and offers the permission;
        // it asks again once it is granted (`device-setup` "Baby unit permission gate").
        if (!talkGate.micPermission()) {
            cancel()
            pairing.value = PairingState(PairingPhase.NEEDS_MICROPHONE)
            host.refreshApp()
            return
        }
        // The baby unit replaces its active pairing; "Add parent device" waits for the baby hub.
        val slot = connections.newPairingId(Role.BABY) ?: return
        // "Pair again" from the monitor screen: the monitoring flag must go first, or the monitor
        // screen stays up over the invite (found by the UI journeys).
        if (settingsRepo.current.monitoringActive) host.stopMonitoring()
        cancel()
        host.stopRun(userStop = true)
        // The baby's own choice for a NEW invite: the settings list (Advanced or the build
        // default).
        val invite = BabyInvite.create(host.inviteUrls(), random, clock, lanSession.inviteUrl())
        if (invite == null) {
            lanSession.inviteEnded()
            pairing.value = PairingState(PairingPhase.FAILED, error = PairingError.UNREACHABLE)
            return
        }
        pairing.value =
            PairingState(
                PairingPhase.SHOWING_CODE,
                codePayload = invite.text,
                expiresAtElapsedMs = invite.pending.expiresAt?.value,
            )
        lanSession.registerInvite(slot, invite.pending.psk)
        host.startRun(RunSpec.pairing(Role.BABY, slot, invite.pending))
    }

    fun cancel() {
        if (host.pendingRun()) host.stopRun(userStop = true)
        lanSession.inviteEnded()
        pairing.value = null
    }

    fun submit(payload: String) {
        if (settingsRepo.current.role != Role.PARENT) return
        // At the cap nothing is added until one pairing is forgotten (the screens hide the button).
        val slot = connections.newPairingId(Role.PARENT) ?: return
        when (val parsed = PairingPayload.parse(payload, clock.wallMs())) {
            is PairingPayload.Companion.Result.Rejected ->
                pairing.value = PairingState(PairingPhase.FAILED, error = parsed.error)
            is PairingPayload.Companion.Result.Ok -> {
                host.stopRun(userStop = true)
                pairing.value = PairingState(PairingPhase.CONNECTING)
                // Persisted only after the first verification, so a wrong code never leaves a
                // pairing.
                val pending =
                    PendingPairing.forScannedCode(parsed.payload, ElapsedMs(clock.elapsedMs()))
                host.startRun(RunSpec.pairing(Role.PARENT, slot, pending))
            }
        }
    }
}
