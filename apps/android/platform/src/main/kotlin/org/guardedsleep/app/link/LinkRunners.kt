package org.guardedsleep.app.link

import java.security.SecureRandom
import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.ScheduledExecutorService
import org.guardedsleep.app.config.DebugOptions
import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.outputs.OutputSink
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import uniffi.guardedsleep_core.LinkConfig
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkResume
import uniffi.guardedsleep_core.NetworkType

/** What every runner of a run shares with the controller. */
internal class RunnerDeps(
    /** A baby also joins its own listener, a parent only reaches the network. */
    val signaling: (Role) -> SignalingFactory,
    val clock: Clock,
    val random: SecureRandom,
    val inputTap: (LinkInput) -> Unit,
    val newExecutor: () -> ScheduledExecutorService,
    val adapt: AdaptStartVolume,
    /** Parent: the user's own outputs; null for a baby and in tests. */
    val outputs: OutputSink? = null,
    /** The default network's kind for the ICE statistics; unknown by default. */
    val network: () -> NetworkType? = { null },
    /** Sees every event of every runner's core; tests only. */
    val eventTap: (LinkEvent) -> Unit = {},
)

/** What the configs of a run are built from: the pairings, the engine and the TURN entry. */
internal class RunSetup(
    val pairings: RolePairings,
    val mediaFactory: (Role, IceConfig) -> MediaEngine,
    val turn: TurnSettings,
    val nextRunId: () -> Int,
    val newSeed: () -> ByteArray,
    /** Builds the pending link of a parent-invites-parent invite and holds its LAN admission. */
    val invites: InviteMaker = InviteMaker.NONE,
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
    private val setup: RunSetup,
) {
    /** The runner of [r], and for a baby with several parent pairings one per other pairing. */
    fun assemble(r: Run, spec: RunSpec, config: LinkConfig, s: SettingsState) {
        val ice = buildIceConfig(spec.pending.turn, setup.turn.credentials, DebugOptions.relayOnly)
        assemble(
            AssemblyPlan(
                primary = r,
                config = config,
                engineFactory = { setup.mediaFactory(spec.role, ice) },
                others =
                    hubPeerRuns(setup.pairings, spec, deps.clock, setup.nextRunId).map { (run, peer)
                        ->
                        run to buildLinkConfig(peer, s, "", setup.newSeed())
                    },
                // A baby with a stored pairing always runs a hub, also with one parent: a manager
                // can then invite another parent device while it runs (`parent-invites-parent`).
                withHub = spec.role == Role.BABY,
            )
        )
    }

    private fun keepTombstone(r: Run, removedAtS: Long) {
        val stored = r.store.load() ?: return
        r.tombstoneSlot = setup.pairings.tombstones.keep(stored, removedAtS)
    }

    /** Delivered, expired or dropped: the record goes; a seat that only served it ends. */
    private fun endTombstone(primary: Run, r: Run) {
        r.tombstoneSlot?.let(setup.pairings.tombstones::purge)
        if (r !== primary && host.isCurrent(primary)) {
            primary.extras = primary.extras - r
            r.runner.abort()
        }
        r.tombstoneSlot = null
    }

    /**
     * Gives the plan's primary its runner and, when the core accepts the hub, the other runs
     * theirs. A refused hub leaves the primary alone, as one link.
     */
    private fun assemble(plan: AssemblyPlan) {
        val primary = plan.primary
        val shared =
            SharedParts(
                primary,
                lazy(plan.engineFactory),
                deps.newExecutor(),
                AlertFlight { deps.clock.elapsedMs() },
            )
        val runs = listOf(primary) + plan.others.map { it.first }
        // The run of each hub seat by link id; grows with an invite's pending link.
        val seatRuns = ConcurrentHashMap<Int, Run>()
        runs.forEachIndexed { i, run -> seatRuns[i] = run }
        // Set below; the invite hooks run later, on the runners' thread.
        var hubRef: BabyHubHost? = null
        lateinit var runnerFor: (Run, LinkConfig, HubSeat?) -> LinkRunner
        val hub =
            if (!plan.withHub) null
            else
                babyHubOrNull(
                    listOf(plan.config) + plan.others.map { it.second },
                    hubCallbacks(primary, seatRuns),
                    InviteRuns(primary, setup.invites, recorder, host, seatRuns, { hubRef }) {
                        run,
                        cfg,
                        seat ->
                        runnerFor(run, cfg, seat)
                    },
                )
        hubRef = hub
        hub?.setResume(runs.map { it.resume ?: LinkResume(false, false) })
        runnerFor = { run, cfg, seat ->
            newRunner(shared, run, cfg, seat).also { hub?.attach(run.seatIndex, it::deliver) }
        }

        runs.forEachIndexed { i, run ->
            run.hub = hub
            run.seatIndex = i
        }
        primary.runner = runnerFor(primary, plan.config, hub?.seat(0))
        if (hub != null) {
            primary.extras =
                plan.others.mapIndexed { i, (run, cfg) ->
                    run.also { it.runner = runnerFor(it, cfg, hub.seat(i + 1)) }
                }
        }
    }

    /**
     * What the hub tells the platform: persist, show, and keep or end a removed parent's record.
     */
    private fun hubCallbacks(primary: Run, seatRuns: Map<Int, Run>) =
        HubCallbacks(
            onResume = { bits ->
                // Bits are per core link id (a run's seat index); ids can skip.
                val owned = primary.allLinks.filter { bits.getOrNull(it.seatIndex) != null }
                connectedFlag.persistResume(owned, owned.map { bits[it.seatIndex] })
                if (host.isCurrent(primary)) host.connectionsChanged()
            },
            onStatus = { s ->
                if (host.isCurrent(primary)) {
                    applyRowStatuses(s, seatRuns)
                    host.babyModel.onParentDevices(s) { seatRuns[it]?.slot }
                    host.connectionsChanged()
                }
            },
            onParentRemoved = { seat ->
                val run = seatRuns[seat.link]
                if (run != null && host.isCurrent(primary)) host.parentRemoved(run)
            },
            // Before the pairing goes (the hub emits this first): keep the key material.
            onTombstoneKept = { seat, removedAtS ->
                seatRuns[seat.link]?.let { keepTombstone(it, removedAtS) }
            },
            onTombstoneEnded = { seat -> seatRuns[seat.link]?.let { endTombstone(primary, it) } },
            onLocalInvite = { i -> if (host.isCurrent(primary)) host.babyModel.onLocalInvite(i) },
        )

    private fun newRunner(
        shared: SharedParts,
        run: Run,
        cfg: LinkConfig,
        seat: HubSeat?,
    ): LinkRunner {
        val primary = shared.primary
        val role = primary.role
        return LinkRunner(
            config = cfg,
            signaling = deps.signaling(role),
            mediaFactory = { shared.engine.value },
            clock = deps.clock,
            executor = shared.executor,
            listener =
                if (run === primary || run.pending == null) RunListener(run, host, recorder)
                else InviteListener(primary, run, host, recorder),
            deviceStatus = if (role == Role.BABY) babySilence::deviceStatus else null,
            applyQuiet = if (role == Role.BABY) babySilence::applyQuietNow else null,
            entropy = deps.random.nextLong(),
            connectedFlag = connectedFlag.writerFor(run),
            inputTap = deps.inputTap,
            eventTap = deps.eventTap,
            ambient = deps.adapt.measurer(role == Role.PARENT, shared.flight),
            flight = shared.flight,
            ambientExecutor = deps.adapt.executor,
            outputs = deps.outputs.takeIf { role == Role.PARENT },
            seat = seat,
            network = deps.network,
        )
    }
}

/** What [RunnerAssembly.assemble] builds from: the primary run, its config and the hub's others. */
private class AssemblyPlan(
    val primary: Run,
    val config: LinkConfig,
    val engineFactory: () -> MediaEngine,
    val others: List<Pair<Run, LinkConfig>>,
    val withHub: Boolean,
)

/** What every runner of one run shares: the thread, the media engine, the alert flight. */
private class SharedParts(
    val primary: Run,
    val engine: Lazy<MediaEngine>,
    val executor: ScheduledExecutorService,
    val flight: AlertFlight,
)
