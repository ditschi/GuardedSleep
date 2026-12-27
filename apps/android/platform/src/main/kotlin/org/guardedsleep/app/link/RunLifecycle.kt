package org.guardedsleep.app.link

import java.security.SecureRandom
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.outputs.OutputSink
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import uniffi.guardedsleep_core.LinkInput

/** What a run is built and wired from: the slot, the assembly, the network and the settings. */
internal class RunParts(
    val runSlot: RunSlot,
    val assembly: () -> RunnerAssembly,
    val network: NetworkWatcher,
    val lanSession: LanSession,
    val pairings: RolePairings,
    val clock: Clock,
    val settings: StateFlow<SettingsState>,
    val deviceName: () -> String,
    val random: SecureRandom,
)

/** What a run resets and tells at its start and end: models, outputs and the role's own wiring. */
internal class RunSurfaces(
    val parentModel: ParentModel,
    val babyModel: BabyModel,
    val babySilence: BabySilence,
    val alerts: AlertSink,
    val outputs: OutputSink?,
    val foreground: ForegroundGuard,
    val deviceCheck: DeviceCheckState,
    val autoStart: AutoStart,
    val devSound: DevSoundRelay,
    val parentIntents: ParentIntents,
    val adapt: AdaptStartVolume,
    val settingsSync: RunSettingsSync,
    val refreshReadiness: () -> Unit,
)

/**
 * Starts and stops the one run of the controller. The order of the steps matters: the models are
 * reset before the runners start, the other seats start before the primary (the hub's actions for
 * them arrive once the primary starts it) and the LAN session learns of the run after its start.
 */
internal class RunLifecycle(private val parts: RunParts, private val surfaces: RunSurfaces) {
    fun start(spec: RunSpec) {
        val role = spec.role
        // The baby unit ran or showed an invite in this app start: no automatic parent start.
        if (role == Role.BABY) surfaces.autoStart.pending = false
        stop(userStop = false)
        // The run takes the microphone: a running device check stops sampling and is dropped.
        surfaces.deviceCheck.invalidate()
        val s = parts.settings.value
        val config = buildLinkConfig(spec, s, parts.deviceName(), parts.random.newCoreSeed())
        surfaces.devSound.runStarting(role, config)
        val r = newRun(spec)
        parts.assembly().assemble(r, spec, config, s)
        parts.runSlot.set(r)
        resetModelsForStart(role)
        startRunners(r)
        parts.lanSession.runStarted(r, spec.monitoring)
        surfaces.foreground.publishAlert()
        if (role == Role.PARENT) afterParentStart(r.runner, s)
        else afterBabyStart(r.runner, s, spec.monitoring)
    }

    private fun newRun(spec: RunSpec): Run {
        val pending = if (spec.isPending) spec.pending else null
        val r =
            Run(
                parts.runSlot.nextId(),
                spec.role,
                spec.slot,
                pending,
                spec.monitoring,
                parts.pairings,
            )
        r.resume = spec.resume
        // A saved pairing's own gate values come back once the hub runs (restoreOwnGates).
        if (!spec.isPending) r.ownGateWanted = spec.pending.ownGate
        return r
    }

    private fun resetModelsForStart(role: Role) {
        surfaces.parentModel.reset()
        if (role == Role.PARENT) {
            surfaces.parentModel.runStarted(ElapsedMs(parts.clock.elapsedMs()))
        }
        surfaces.babyModel.reset()
        surfaces.babySilence.publishInactive()
    }

    private fun startRunners(r: Run) {
        val runner = r.runner
        parts.network.start(
            onAvailable = {
                runner.input(LinkInput.NetworkAvailable)
                parts.lanSession.networkChanged(r)
            },
            // An address is no new network: only the listener follows it.
            onAddressesChanged = { parts.lanSession.networkChanged(r) },
        )
        // The other seats first: the hub's actions for them arrive once the primary starts it.
        r.extras.forEach { it.runner.start() }
        runner.start()
        if (r.role == Role.BABY) restoreOwnGates(r)
    }

    /**
     * Each parent link gets its stored own gate values back once the hub runs (`parent-adjusts-
     * sensitivity` D7); the inputs queue behind the primary's start on the shared thread.
     */
    private fun restoreOwnGates(r: Run) {
        r.allLinks.forEach { link ->
            link.ownGateWanted?.normalized()?.let {
                // The echo of this restore is compared with these values (RunListener).
                link.ownGateWanted = it
                link.ownGateRestoring = true
                link.runner.input(
                    LinkInput.RestoreOwnGate(
                        it.threshold,
                        it.holdMs.toULong(),
                        it.windowMs.toULong(),
                    )
                )
            }
        }
    }

    private fun afterParentStart(runner: LinkRunner, s: SettingsState) {
        surfaces.parentIntents.onRunStarted(runner, s)
        surfaces.adapt.send(runner, s.adaptStartVolume)
        surfaces.refreshReadiness()
    }

    private fun afterBabyStart(runner: LinkRunner, s: SettingsState, monitoring: Boolean) {
        surfaces.settingsSync.sendTalkBack(runner, s)
        if (monitoring) surfaces.babySilence.apply(s.silenceWhileMonitoring)
    }

    fun stop(userStop: Boolean) {
        val r = parts.runSlot.swapOut() ?: return
        parts.network.stop()
        parts.lanSession.runStopped(r)
        // The primary ends the shared thread and engine, so it goes last.
        for (x in r.extras + r) if (userStop) x.runner.stop() else x.runner.abort()
        surfaces.parentModel.reset()
        surfaces.babyModel.reset()
        if (r.role == Role.BABY) surfaces.babySilence.deactivate()
        surfaces.devSound.runStopped(r.role)
        surfaces.alerts.clear()
        surfaces.outputs?.stop()
    }
}
