package org.guardedsleep.app.link

import java.security.SecureRandom
import java.util.concurrent.ScheduledExecutorService
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.outputs.OutputDelivery
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.ui.model.Role
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkResume

/** What every runner of a run shares with the controller. */
internal class RunnerDeps(
    val signaling: SignalingFactory,
    val clock: Clock,
    val random: SecureRandom,
    val inputTap: (LinkInput) -> Unit,
    val newExecutor: () -> ScheduledExecutorService,
    val adapt: AdaptStartVolume,
    /** Parent: the user's own outputs; null for a baby and in tests. */
    val outputs: OutputDelivery? = null,
)

/**
 * Builds the runners of a run: the primary one, and for a baby with several parent pairings one
 * more per other pairing, all on one thread, one media engine and one core hub (`BabyHubHost`).
 */
internal class RunnerAssembly(
    private val deps: RunnerDeps,
    private val connectedFlag: ConnectedFlagKeeper,
    private val host: RunHost,
    private val recorder: PairingRecorder,
    private val babySilence: BabySilence,
) {
    /**
     * Gives [primary] its runner (config [config]) and, when the core accepts the hub, [others]
     * theirs (each a run with its config). A refused hub leaves the primary alone, as one link.
     */
    fun assemble(
        primary: Run,
        config: LinkConfig,
        engineFactory: () -> MediaEngine,
        others: List<Pair<Run, LinkConfig>>,
    ) {
        val role = primary.role
        val flight = AlertFlight { deps.clock.elapsedMs() }
        val engine = lazy(engineFactory)
        val executor = deps.newExecutor()
        val runs = listOf(primary) + others.map { it.first }
        val hub =
            if (others.isEmpty()) null
            else
                babyHubOrNull(
                    listOf(config) + others.map { it.second },
                    onResume = { bits -> connectedFlag.persistResume(runs, bits) },
                    onStatus = { s ->
                        if (host.isCurrent(primary)) host.babyModel.onParentDevices(s)
                    },
                )
        hub?.setResume(runs.map { it.resume ?: LinkResume(false, false) })

        fun runnerFor(run: Run, cfg: LinkConfig, index: Int) =
            LinkRunner(
                    config = cfg,
                    signaling = deps.signaling,
                    mediaFactory = { engine.value },
                    clock = deps.clock,
                    executor = executor,
                    listener = RunListener(run, host, recorder),
                    deviceStatus = if (role == Role.BABY) babySilence::deviceStatus else null,
                    applyQuiet = if (role == Role.BABY) babySilence::applyQuietNow else null,
                    entropy = deps.random.nextLong(),
                    connectedFlag = connectedFlag.writerFor(run),
                    inputTap = deps.inputTap,
                    ambient = deps.adapt.measurer(role == Role.PARENT, flight),
                    flight = flight,
                    ambientExecutor = deps.adapt.executor,
                    outputs = deps.outputs.takeIf { role == Role.PARENT },
                    seat = hub?.seats?.get(index),
                )
                .also { hub?.attach(index, it::deliver) }

        primary.runner = runnerFor(primary, config, 0)
        if (hub != null) {
            primary.extras = others.mapIndexed { i, (run, cfg) ->
                run.also { it.runner = runnerFor(it, cfg, i + 1) }
            }
        }
    }
}
