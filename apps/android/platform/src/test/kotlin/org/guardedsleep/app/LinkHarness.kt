package org.guardedsleep.app

import androidx.datastore.preferences.core.edit
import java.security.SecureRandom
import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.CountDownLatch
import java.util.concurrent.Executors
import java.util.concurrent.atomic.AtomicInteger
import kotlin.time.Duration
import org.guardedsleep.app.config.PublicLists
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.fixtures.FakeMedia
import org.guardedsleep.app.fixtures.FakeNet
import org.guardedsleep.app.fixtures.FakeSilence
import org.guardedsleep.app.fixtures.FakeTransport
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.fixtures.PairingSlotsAt
import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.fixtures.rolePairings
import org.guardedsleep.app.fixtures.testSettings
import org.guardedsleep.app.lan.LanHost
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.link.MonitorHost
import org.guardedsleep.app.link.NetworkWatcher
import org.guardedsleep.app.link.ReadinessProvider
import org.guardedsleep.app.link.TalkGate
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredMailbox
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.readiness.BatterySnapshot
import org.guardedsleep.app.readiness.DeviceCheckEnv
import org.guardedsleep.app.readiness.DeviceChecker
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.After
import org.junit.Rule
import org.junit.rules.TemporaryFolder
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.ManageOutcome
import uniffi.guardedsleep_core.ManagedPlace

/** A healthy, charging phone with a microphone that hears something; tests change one fact. */
internal class FakeDeviceEnv : DeviceCheckEnv {
    var reachable = true
    var reachableByCall: List<Boolean>? = null
    var gate: CountDownLatch? = null
    val probed = CopyOnWriteArrayList<String>()
    val micSamples = AtomicInteger()

    override fun micGranted() = true

    override fun battery() = BatterySnapshot(80, charging = true, unhealthy = false)

    override fun batteryOptimizationIgnored() = true

    override fun dndAccessGranted() = true

    /** Blocks in the sample until cancelled when set, like a long AudioRecord read loop. */
    var micBlocks = false
    val micStarted = CountDownLatch(1)
    val micCancelled = CountDownLatch(1)

    override fun sampleMicRms(duration: Duration, cancelled: () -> Boolean): Double? {
        micSamples.incrementAndGet()
        micStarted.countDown()
        if (micBlocks) {
            val end = System.currentTimeMillis() + 10_000
            while (System.currentTimeMillis() < end) {
                if (cancelled()) {
                    micCancelled.countDown()
                    return null
                }
                Thread.sleep(10)
            }
        }
        return 0.002 // a quiet room, well below the default threshold
    }

    override fun probeMailbox(url: String, timeout: Duration): Boolean {
        val call = probed.size
        probed += url
        gate?.await()
        return reachableByCall?.getOrNull(call) ?: reachable
    }
}

internal val projectUrl = "wss://${PublicLists.projectServer.host}/signaling"

internal const val PIN_TYPE = "\"parent_pin\""

internal fun psk(n: Int) = PairingPayload.b64(ByteArray(32) { n.toByte() })

/**
 * A paired record with parent secret and the fake mailbox; the name and manager flag are optional.
 */
internal fun savedPairing(n: Int, name: String? = null, manager: Boolean = false) =
    StoredPairing(
        psk(n),
        listOf("wss://fake.example"),
        true,
        parentSecretB64url = PairingPayload.b64(ByteArray(32) { (100 + n).toByte() }),
        mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
        connectionName = name,
        manager = manager,
    )

/** The knobs of a unit: what an earlier unit left behind and the doubles the test swaps in. */
internal class UnitOptions(
    val hostThrows: Boolean = false,
    val deviceName: String = "",
    val systemDeviceName: String? = null,
    val pairingCipher: PairingCipher = FakeCipher(),
    val settings: SettingsRepository? = null,
    val pairings: RolePairings? = null,
    val talkGate: TalkGate = TalkGate.Open,
    val inviteGate: org.guardedsleep.app.link.InviteGate =
        org.guardedsleep.app.link.InviteGate.Closed,
    val hostStarts: java.util.concurrent.atomic.AtomicInteger? = null,
    val deviceChecker: DeviceChecker? = null,
    val clock: Clock? = null,
    val readiness: ReadinessProvider = ReadinessProvider { emptyList() },
    val inputTap: (uniffi.guardedsleep_core.LinkInput) -> Unit = {},
    val eventTap: (uniffi.guardedsleep_core.LinkEvent) -> Unit = {},
    val lan: LanHost = LanHost.None,
    val network: NetworkWatcher? = null,
)

internal class Unit2(
    val controller: LinkController,
    val store: PairingStore,
    val settings: SettingsRepository,
    val pairings: RolePairings,
    val sink: RecordingSink,
    val silence: FakeSilence,
    val turn: TurnStore,
)

/** The shared rig of the link controller tests: virtual time, the fake net and phones to build. */
abstract class LinkHarness {
    @get:Rule val tmp = TemporaryFolder()
    internal val scheduler = ManualScheduler()

    /** An invite gate of an unlocked device: the baby unit's lock never stands in the way. */
    internal val unlockedGate =
        object : org.guardedsleep.app.link.InviteGate {
            override fun lock() = org.guardedsleep.app.link.InviteLock.UNLOCKED

            override fun requestUnlock() = Unit
        }
    internal val net = FakeNet(scheduler)
    internal val controllers = mutableListOf<LinkController>()

    /**
     * The parent app after a restart: the stored preferences are those of a parent that chose its
     * role, plus whatever [stored] adds. The same pairing, a new data store named [name].
     */
    internal fun restartedParentWith(
        name: String,
        stored: androidx.datastore.preferences.core.MutablePreferences.() -> kotlin.Unit,
        inputTap: (uniffi.guardedsleep_core.LinkInput) -> kotlin.Unit = {},
    ): Unit2 {
        val (_, parent) = pair()
        parent.controller.stopMonitoring()
        scheduler.runUntilIdle()
        val scope = kotlinx.coroutines.CoroutineScope(kotlinx.coroutines.Dispatchers.Unconfined)
        val ds =
            androidx.datastore.preferences.core.PreferenceDataStoreFactory.create(scope = scope) {
                java.io.File(tmp.root, "$name.preferences_pb")
            }
        kotlinx.coroutines.runBlocking {
            ds.edit {
                it[androidx.datastore.preferences.core.stringPreferencesKey("role")] = "PARENT"
                it[androidx.datastore.preferences.core.stringPreferencesKey("default_role")] =
                    "PARENT"
                it.stored()
            }
        }
        return unit(
            name,
            Role.PARENT,
            UnitOptions(
                settings = SettingsRepository(ds, scope),
                pairings = parent.pairings,
                inputTap = inputTap,
            ),
        )
    }

    /**
     * A phone that chose [role]; with a null role the app starts as it would after a restart
     * ([settings] and [pairings] of an earlier [Unit2] simulate that).
     */
    internal fun unit(name: String, role: Role?, options: UnitOptions = UnitOptions()): Unit2 {
        val dir = tmp.newFolder(name)
        val settings = options.settings ?: testSettings(dir)
        val pairings =
            options.pairings
                ?: rolePairings(PairingSlotsAt(dir, role ?: Role.BABY), options.pairingCipher)
        val store = pairings[role ?: Role.BABY]
        val turnStore = TurnStore(java.io.File(dir, "turn.bin"), FakeCipher())
        val sink = RecordingSink()
        val silence = FakeSilence()
        lateinit var controller: LinkController
        val host =
            object : MonitorHost {
                override fun start() {
                    options.hostStarts?.incrementAndGet()
                    if (options.hostThrows) throw IllegalStateException("fgs not allowed")
                    controller.ensureRun()
                }

                override fun stop() = Unit
            }
        controller =
            LinkController(
                settingsRepo = settings,
                pairings = pairings,
                turnStore = turnStore,
                signaling =
                    SignalingFactory { url, l ->
                        net.openedUrls += url.raw
                        FakeTransport(net, l)
                    },
                mediaFactory = { r, _ -> FakeMedia(net, r == Role.BABY) },
                silence = silence,
                alerts = sink,
                readiness = options.readiness,
                host = host,
                network =
                    options.network
                        ?: object : NetworkWatcher {
                            override fun start(
                                onAvailable: () -> Unit,
                                onAddressesChanged: () -> Unit,
                            ) = Unit

                            override fun stop() = Unit
                        },
                clock = options.clock ?: scheduler,
                inputTap = options.inputTap,
                eventTap = options.eventTap,
                lan = options.lan,
                newExecutor = { scheduler.executor() },
                turnIo = scheduler.executor(),
                persistIo = scheduler.executor(),
                deviceCheckIo =
                    // The device-check doubles block on real latches: those tests keep a thread.
                    if (options.deviceChecker == null) scheduler.executor() else deviceCheckWorker,
                random = SecureRandom(),
                deviceName = { options.deviceName },
                systemDeviceName = { options.systemDeviceName },
                defaultNames = org.guardedsleep.app.fixtures.ENGLISH_DEFAULT_NAMES,
                talkGate = options.talkGate,
                inviteGate = options.inviteGate,
                deviceChecker = options.deviceChecker,
            )
        controller.updateSettings { it.copy(signalingUrls = listOf("wss://fake.example")) }
        if (role != null) controller.chooseRole(role)
        controllers += controller
        return Unit2(controller, store, settings, pairings, sink, silence, turnStore)
    }

    // The device-check doubles block on latches, so those tests use a real worker thread: a
    // daemon, shut down with the test.
    internal val deviceCheckWorker: java.util.concurrent.ExecutorService by lazy {
        Executors.newSingleThreadExecutor { r ->
            Thread(r, "test-device-check").apply { isDaemon = true }
        }
    }

    @After
    fun tearDown() {
        deviceCheckWorker.shutdownNow()
        controllers.forEach { it.stopMonitoring() }
        scheduler.runUntilIdle()
    }

    /** Steps virtual time until [cond] holds (no sleeping), at most [timeoutMs] of it. */
    internal fun await(what: String, timeoutMs: Long = 15_000, cond: () -> Boolean) =
        scheduler.runUntil(what, timeoutMs, cond = cond)

    /**
     * Real-time wait for the device-check tests only: their doubles block on latches on a real
     * worker thread, so wall time (not the scheduler) has to pass. The scheduler is still pumped.
     */
    internal fun awaitReal(what: String, timeoutMs: Long = 15_000, cond: () -> Boolean) {
        val end = System.currentTimeMillis() + timeoutMs
        while (System.currentTimeMillis() < end) {
            scheduler.runUntilIdle()
            if (cond()) return
            scheduler.advanceBy(5)
        }
        throw AssertionError("timeout waiting for $what")
    }

    internal fun pair(
        parentName: String = "",
        parentGate: TalkGate = TalkGate.Open,
        parentTap: (uniffi.guardedsleep_core.LinkInput) -> Unit = {},
        babyTap: (uniffi.guardedsleep_core.LinkInput) -> Unit = {},
    ): Pair<Unit2, Unit2> {
        val baby = unit("baby", Role.BABY, UnitOptions(inputTap = babyTap))
        val parent =
            unit(
                "parent",
                Role.PARENT,
                UnitOptions(deviceName = parentName, talkGate = parentGate, inputTap = parentTap),
            )
        baby.controller.startPairing()
        val payload = baby.controller.pairing.value!!.codePayload!!
        parent.controller.submitPairingCode(payload)
        try {
            await("both paired", 8_000) {
                baby.controller.pairing.value?.phase == PairingPhase.PAIRED &&
                    parent.controller.pairing.value?.phase == PairingPhase.PAIRED
            }
        } catch (e: AssertionError) {
            throw AssertionError(
                "baby pairing=${baby.controller.pairing.value?.phase} link=${baby.controller.baby.value.link}; " +
                    "parent pairing=${parent.controller.pairing.value} link=${parent.controller.parent.value.link}",
                e,
            )
        }
        await("parent connected") {
            parent.controller.parent.value.link.phase == LinkPhase.CONNECTED
        }
        await("baby connected") { baby.controller.baby.value.link.phase == LinkPhase.CONNECTED }
        return baby to parent
    }

    /** A parent unit holding the single pairing [n] (connection 1). */
    internal fun parentUnit(name: String, n: Int, options: UnitOptions = UnitOptions()): Unit2 =
        unit(name, Role.PARENT, options).also {
            it.pairings.store(Role.PARENT, ConnectionId("1")).save(savedPairing(n))
            it.controller.chooseRole(Role.PARENT)
        }

    /** A baby hub holding pairing 1 and, when [pairings] > 1, pairing 2. */
    internal fun babyUnit(pairings: Int): Unit2 =
        unit("baby-hub", Role.BABY).also { baby ->
            baby.pairings.store(Role.BABY, ConnectionId("1")).save(savedPairing(1))
            if (pairings > 1)
                baby.pairings.store(Role.BABY, ConnectionId("2")).save(savedPairing(2))
            baby.controller.chooseRole(Role.BABY)
        }

    /**
     * A baby with two saved parents (the first a manager "Dad's phone", the second "Mum's phone"),
     * the manager's phone started and connected; [events] collects its core events.
     */
    internal fun managerOnline(
        events: MutableList<uniffi.guardedsleep_core.LinkEvent>
    ): Pair<Unit2, Unit2> {
        val baby = unit("baby-hub", Role.BABY)
        baby.pairings.store(Role.BABY, ConnectionId("1")).save(savedPairing(1, "Dad's phone", true))
        baby.pairings.store(Role.BABY, ConnectionId("2")).save(savedPairing(2, "Mum's phone"))
        baby.controller.chooseRole(Role.BABY)
        val dad = unit("parent-a", Role.PARENT, UnitOptions(eventTap = { events += it }))
        dad.pairings.store(Role.PARENT, ConnectionId("1")).save(savedPairing(1, "Baby"))
        dad.controller.chooseRole(Role.PARENT)
        baby.controller.startMonitoring()
        dad.controller.startMonitoring()
        await("manager connected") { dad.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        return baby to dad
    }

    /** The baby shows its invite, the parent submits it, and both reach the paired state. */
    internal fun pairUp(baby: Unit2, parent: Unit2) {
        baby.controller.startPairing()
        parent.controller.submitPairingCode(baby.controller.pairing.value!!.codePayload!!)
        await("both paired", 8_000) {
            baby.controller.pairing.value?.phase == PairingPhase.PAIRED &&
                parent.controller.pairing.value?.phase == PairingPhase.PAIRED
        }
    }

    /** The manager asks for the places of the baby and waits until [count] of them arrived. */
    internal fun requestPlaces(
        manager: Unit2,
        events: List<LinkEvent>,
        count: Int,
    ): List<ManagedPlace> {
        manager.controller.manageInput(LinkInput.RequestManageList)
        fun latest() =
            events.filterIsInstance<LinkEvent.ManagePlaces>().lastOrNull()?.places.orEmpty()
        await("list arrives") { latest().size == count }
        return latest()
    }

    /** The manager removes place [id] and waits for the baby's `REMOVED` answer. */
    internal fun removePlace(manager: Unit2, events: List<LinkEvent>, id: UInt) {
        manager.controller.manageInput(LinkInput.RemoveParentDevice(id))
        await("removed") {
            events.filterIsInstance<LinkEvent.ManageResult>().any {
                it.outcome == ManageOutcome.REMOVED
            }
        }
    }

    internal fun talkGate(mic: Boolean, unlocked: Boolean) =
        object : TalkGate {
            override fun micPermission() = mic

            override fun talkAllowed() = unlocked
        }

    /** A paired parent with [gate] presses talk; returns it and the frames the net saw. */
    internal fun pressTalkBehind(gate: TalkGate): Pair<Unit2, List<String>> {
        val (_, parent) = pair(parentGate = gate)
        val sent = CopyOnWriteArrayList<String>()
        net.onSend = { sent += it }
        parent.controller.setTalk(true)
        return parent to sent
    }

    /** A pair whose parent kept the secret and then stopped; the baby has seen the stop. */
    internal fun pairedThenParentStopped(): Pair<Unit2, Unit2> {
        val (baby, parent) = pair("Pixel 8")
        await("secret kept") { parent.store.load()?.parentSecretB64url != null }
        parent.controller.stopMonitoring()
        await("baby sees stop") { baby.controller.baby.value.link.phase == LinkPhase.PEER_STOPPED }
        return baby to parent
    }

    internal fun seedRecord(u: Unit2, mailboxes: List<StoredMailbox>) {
        u.store.save(
            StoredPairing(
                PairingPayload.b64(ByteArray(32) { 7 }),
                // A legacy URL list that must never be opened without a stored set.
                listOf("wss://legacy.example"),
                true,
                null,
                null,
                mailboxes,
                null,
            )
        )
    }
}
