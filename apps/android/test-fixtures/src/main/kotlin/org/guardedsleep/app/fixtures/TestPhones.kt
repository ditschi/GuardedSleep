package org.guardedsleep.app.fixtures

import android.annotation.SuppressLint
import java.io.File
import java.security.SecureRandom
import java.util.Base64
import java.util.concurrent.CopyOnWriteArrayList
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.SupervisorJob
import kotlinx.coroutines.cancel
import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.link.MonitorHost
import org.guardedsleep.app.link.NetworkWatcher
import org.guardedsleep.app.link.OwnBattery
import org.guardedsleep.app.link.ReadinessProvider
import org.guardedsleep.app.link.TalkGate
import org.guardedsleep.app.media.AmbientCapture
import org.guardedsleep.app.media.AmbientCaptureFactory
import org.guardedsleep.app.outputs.MqttClient
import org.guardedsleep.app.outputs.MqttOutput
import org.guardedsleep.app.outputs.OutputDelivery
import org.guardedsleep.app.outputs.OutputFanOut
import org.guardedsleep.app.outputs.OutputHealth
import org.guardedsleep.app.outputs.OutputHealthReadiness
import org.guardedsleep.app.outputs.SmartHomePort
import org.guardedsleep.app.pairing.DefaultNames
import org.guardedsleep.app.pairing.DefaultPairingMarker
import org.guardedsleep.app.pairing.ForgetMarker
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.PairingId
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.readiness.DeviceChecker
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.RoleCaps

/**
 * A baby phone and one or more parent phones (each with its own seed, storage and pairings). Every
 * phone is a real [LinkController] with its real core, joined by an in-memory relay and fake media
 * on one [ManualScheduler]. Only signaling, media, audio, time and system services are replaced.
 * The public surface is contract types only, so UI tests built on it never see a UniFFI type.
 *
 * Nothing moves until the test thread calls [advance].
 */
class TestPhones
private constructor(
    dir: File,
    private val babyDevSound: DevSoundHook?,
    parentCount: Int,
    private val caps: RoleCaps,
) {
    private val scheduler = ManualScheduler()
    private val net = FakeNet(scheduler)
    private val babyMedia = CopyOnWriteArrayList<FakeMedia>()
    private val parentMedia = CopyOnWriteArrayList<FakeMedia>()
    @Volatile private var noiseRms: Double? = null
    @Volatile private var babyPlugged = true

    /** The parent's outputs (`add-local-alert-outputs`): the real queue over a fake sender. */
    val outputSender = FakeOutputSender(scheduler, alertsStarted = { parentNoiseAlerts })
    val outputHealth = OutputHealth()
    val parentOutputs =
        OutputDelivery(outputSender, scheduler.executor(), scheduler, health = outputHealth)

    /** The parent's MQTT client over a transport whose broker can be down (not yet wired). */
    val mqttTransport = FakeMqttTransport(scheduler, alertsStarted = { parentNoiseAlerts })
    val parentMqtt = MqttClient(mqttTransport, scheduler)
    val parentMqttOutput = MqttOutput(parentMqtt, scheduler.executor(), scheduler, outputHealth)
    private val parentSinks = OutputFanOut(parentOutputs, parentMqttOutput)

    /** What the parent phone's microphone hears when the app measures its surroundings. */
    @Volatile private var ambientRms = 0.01

    /**
     * A capture of a steady room: every frame has the level [ambientRms] (whole samples, plus one
     * in every other frame so the frames are not constant).
     */
    private val ambientCaptures =
        object : AmbientCaptureFactory {
            override fun open() =
                object : AmbientCapture {
                    private val sample = (ambientRms * FULL_SCALE).toInt().toShort()

                    override fun start() = true

                    private var reads = 0

                    override fun read(buf: ShortArray): Int {
                        // One whole sample of difference between frames: a real room is never
                        // exactly constant, and the core takes constant frames for a dead capture.
                        val noisy = if (sample == 0.toShort()) sample else (sample + reads++ % 2)
                        buf.fill(noisy.toShort())
                        return buf.size
                    }

                    override fun close() = Unit
                }
        }

    /** The parent's room is at [rms] (0.0 to 1.0) for the next measurement. */
    fun setAmbientLevel(rms: Double) {
        ambientRms = rms
    }

    private inner class Phone(val role: Role, val dir: File, seed: Long) {
        val random = RecordingRandom(seed)
        val sink = RecordingSink { scheduler.elapsedMs() }
        val silence = FakeSilence()
        val deviceEnv = FakeDeviceCheckEnv()

        /** Seals this phone's pairing record; can be told to fail its writes. */
        val cipher = FlakyCipher { scheduler.elapsedMs() }
        private val executors = CopyOnWriteArrayList<java.util.concurrent.ExecutorService>()
        private val transports = CopyOnWriteArrayList<FakeTransport>()
        private var scope = CoroutineScope(Dispatchers.Unconfined + SupervisorJob())
        lateinit var controller: LinkController
            private set

        /** The system keyguard is up; talk is dropped unless the monitor is shown over it. */
        @Volatile var keyguardLocked = false

        /** The monitoring screen is shown over the keyguard (`lock-screen-status`). */
        @Volatile var monitorOverKeyguard = false

        /** The platform callback of the network watcher, and how often it was invoked. */
        @Volatile private var onAvailable: (() -> Unit)? = null
        val availableSignals = java.util.concurrent.atomic.AtomicInteger()

        /** The platform reports a network that came back (`NetworkWatcher.onAvailable`). */
        fun signalNetworkAvailable() {
            availableSignals.incrementAndGet()
            onAvailable?.invoke()
        }

        /** The cipher of every pairing file by name, to see which Keystore keys were deleted. */
        val ciphers = java.util.concurrent.ConcurrentHashMap<String, PairingCipher>()

        lateinit var pairings: RolePairings
            private set

        /** The forget marker files; can end the process right after a marker is written. */
        val forgetMarker = CrashingForgetMarker(ForgetMarker.Files(dir)) { kill() }

        /** The single-role file of the oldest layout, under its own (fake) key. */
        val legacyCipher = FakeCipher()
        val legacy by lazy { PairingStore(File(dir, LEGACY_FILE), legacyCipher) }
        var legacySeeded = false

        /** What the system offers as this phone's name; null: nothing (the default). */
        var systemDeviceName: String? = null

        /**
         * The process dies: no clean stop, nothing told to the peer. The run's executor is gone,
         * its sockets and attempts are closed, and the saved files stay as they were.
         */
        fun kill() {
            executors.forEach { it.shutdownNow() }
            transports.forEach { it.close() }
            net.fakeAttempts.filter { it.baby == (role == Role.BABY) }.forEach { it.close() }
        }

        /** An app start: a new controller over the files the last one left, then `onForeground`. */
        fun boot(first: Boolean) {
            if (!first) scope.cancel()
            scope = CoroutineScope(Dispatchers.Unconfined + SupervisorJob())
            controller = build()
            if (first) {
                // The relay every pairing uses is the fake one; a public default never connects.
                controller.updateSettings { it.copy(signalingUrls = listOf("wss://fake.example")) }
            }
            // What MainActivity does on start.
            controller.onForeground()
        }

        private fun keyguardTalkGate() =
            object : TalkGate {
                override fun micPermission() = true

                // Mirrors the production gate (AppGraph).
                override fun talkAllowed() = !keyguardLocked || monitorOverKeyguard
            }

        // The real decorator, so the failed-output item takes the production path.
        private fun testReadiness() =
            OutputHealthReadiness(
                object : ReadinessProvider {
                    // Something to show: the test alert was never run, the battery is half.
                    override fun check() = listOf(ReadinessIssue.NEVER_TESTED)

                    override fun ownBatteryPct() = OWN_BATTERY_PCT

                    override fun ownBattery() =
                        OwnBattery(OWN_BATTERY_PCT, plugged = role != Role.BABY || babyPlugged)
                },
                outputHealth,
            )

        private fun build(): LinkController {
            lateinit var c: LinkController
            pairings =
                rolePairings(
                    PairingSlotsAt(dir, role, caps),
                    cipher,
                    legacy = legacy,
                    defaults = DefaultPairingMarker.Files(dir),
                    ciphers = ciphers,
                    forgetMarker = forgetMarker,
                )
            c =
                LinkController(
                    settingsRepo = testSettings(dir, scope = scope),
                    // A fixed zone (UTC), so no test depends on the machine's time zone.
                    localOffsetMs = { 0L },
                    // The default marker is a file, so it survives an app restart like on the
                    // phone.
                    pairings = pairings,
                    turnStore = TurnStore(File(dir, "turn.bin"), FakeCipher()),
                    signaling =
                        SignalingFactory { url, l ->
                            net.openedUrls += url.raw
                            FakeTransport(net, l).also { transports += it }
                        },
                    mediaFactory = { r, _ ->
                        FakeMedia(net, r == Role.BABY).also {
                            if (r == Role.BABY) {
                                it.micRms = noiseRms
                                it.canPlayTalk = true
                                babyMedia += it
                            } else {
                                it.remoteRms = noiseRms
                                parentMedia += it
                            }
                        }
                    },
                    talkGate = keyguardTalkGate(),
                    silence = silence,
                    alerts = sink,
                    readiness = testReadiness(),
                    devSound = babyDevSound.takeIf { role == Role.BABY },
                    deviceName = { controller.settings.value.deviceName },
                    systemDeviceName = { systemDeviceName },
                    defaultNames = ENGLISH_DEFAULT_NAMES,
                    host =
                        object : MonitorHost {
                            override fun start() {
                                c.ensureRun()
                            }

                            override fun stop() = Unit
                        },
                    network =
                        object : NetworkWatcher {
                            override fun start(
                                onAvailable: () -> Unit,
                                onAddressesChanged: () -> Unit,
                            ) {
                                this@Phone.onAvailable = onAvailable
                            }

                            override fun stop() {
                                this@Phone.onAvailable = null
                            }
                        },
                    ambientCaptures = ambientCaptures,
                    // Inline, so the measurement answers inside the test's own step.
                    ambientExecutor = { java.util.concurrent.Executor { it.run() } },
                    clock = scheduler,
                    newExecutor = { scheduler.executor().also { executors += it } },
                    random = random,
                    deviceChecker = DeviceChecker(deviceEnv, InlineExecutorService()),
                    deviceCheckIo = scheduler.executor(),
                    turnIo = scheduler.executor(),
                    outputs = parentSinks.takeIf { role == Role.PARENT },
                    smartHome =
                        object : SmartHomePort {
                                override val health = outputHealth
                            }
                            .takeIf { role == Role.PARENT },
                    persistIo = scheduler.executor(),
                )
            return c
        }
    }

    private val babyPhone = Phone(Role.BABY, File(dir, "baby").apply { mkdirs() }, BABY_SEED)

    /** The parent phones: the first one is "the" parent of every older fixture. */
    private val parentPhones =
        List(parentCount) { i ->
            val name = if (i == 0) "parent" else "parent${i + 1}"
            Phone(Role.PARENT, File(dir, name).apply { mkdirs() }, PARENT_SEED + i)
        }
    private val parentPhone = parentPhones.first()

    init {
        babyPhone.boot(first = true)
        parentPhones.forEach { it.boot(first = true) }
    }

    /** The controllers of all parent phones, in the order they were created. */
    val parents: List<AppController>
        get() = parentPhones.map { it.controller }

    val baby: AppController
        get() = babyPhone.controller

    val parent: AppController
        get() = parentPhone.controller

    /** The facts the baby's device check sees; change one and run the check again. */
    val babyDevice: FakeDeviceCheckEnv
        get() = babyPhone.deviceEnv

    /**
     * Every form a pairing secret of this run could take in a log line: raw 32-byte draws of the
     * baby's random source as Base64URL (with and without padding), standard Base64 and hex, in
     * both cases. The harness fails a run that finds one of them in the logs.
     */
    val pskForms: List<String>
        get() =
            (babyPhone.random.drawn.filter { it.size == PSK_BYTES } + seededPsks).flatMap { b ->
                val url = Base64.getUrlEncoder()
                val hex = b.joinToString("") { "%02x".format(it) }
                listOf(
                    url.withoutPadding().encodeToString(b),
                    url.encodeToString(b),
                    Base64.getEncoder().encodeToString(b),
                    hex,
                    hex.uppercase(),
                )
            }

    private val seededPsks = CopyOnWriteArrayList<ByteArray>()

    /**
     * Saves the same pairing on both phones as one that never verified its peer (the state of a
     * first connection attempt). Only a link without a verified past can fail terminally, which is
     * what "Pair again" answers. Restart both apps afterwards to load it.
     */
    fun seedUnverifiedPairing() {
        val b64 = seededPsk(SEEDED_PSK)
        listOf(babyPhone, parentPhone).forEach {
            val id = it.pairings.ids(it.role).first()
            it.pairings
                .store(it.role, id)
                .save(
                    StoredPairing(
                        b64,
                        listOf("wss://fake.example"),
                        false,
                        mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
                    )
                )
        }
    }

    /** 32 reproducible bytes for [seed], as base64url without padding. */
    private fun seededSecret(seed: Long): String =
        Base64.getUrlEncoder()
            .withoutPadding()
            .encodeToString(ByteArray(PSK_BYTES).also(java.util.Random(seed)::nextBytes))

    /** A seeded PSK, registered with the log canary. */
    private fun seededPsk(seed: Long): String =
        seededSecret(seed).also {
            seededPsks += Base64.getUrlDecoder().decode(it)
        }

    /**
     * Saves [count] more verified pairings with made-up peers on [role]'s phone, into its free
     * slots. Call it before the role is chosen, so the first screen already lists them.
     * [lastUsedDays] gives the epoch day of each pairing's last session, in slot order (null or
     * missing: never used).
     */
    fun seedSavedPairings(
        role: Role,
        count: Int,
        lastUsedDays: List<Int?> = emptyList(),
        onDeviceOf: Role = role,
        pinned: Boolean = false,
    ) {
        val phone = phone(onDeviceOf)
        repeat(count) { index ->
            val id = checkNotNull(phone.pairings.freeId(role)) { "no free slot for $role" }
            val psk = seededPsk(SEEDED_PSK + id.value.hashCode())
            phone.pairings
                .store(role, id)
                .save(
                    StoredPairing(
                        psk,
                        listOf("wss://fake.example"),
                        true,
                        mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
                        lastUsedDay = lastUsedDays.getOrNull(index),
                        pairingId = PairingId("seeded-${role.name.lowercase()}-${id.value}"),
                        parentSecretB64url =
                            if (pinned) seededSecret(SEEDED_PSK + 1 + id.value.hashCode())
                            else null,
                    )
                )
        }
    }

    /**
     * The parent phone is told by its core whether it may change the baby's gate. A link that stays
     * unpinned cannot be made through the harness (the baby refuses it with "pair again"), so a
     * legacy pairing is the core's word `false`.
     */
    // This module exists only for tests, which is what `@VisibleForTesting` allows; lint cannot
    // know.
    @SuppressLint("VisibleForTests")
    fun tellParentGateControl(allowed: Boolean) =
        parentPhone.controller.tellGateControlForTest(allowed)

    /**
     * Breaks the storage of [device]'s phone the way [damage] says (a phone given away has seen
     * years of crashes, restores and busy Keystores).
     */
    fun damageStorage(device: Role, damage: StorageDamage) {
        val phone = phone(device)
        when (damage) {
            StorageDamage.LEGACY_FILE -> {
                phone.legacy.save(legacyRecord())
                phone.legacySeeded = true
            }
            StorageDamage.TEMP_SIBLINGS ->
                pairingFiles(device)
                    .filter { it.endsWith(".bin") }
                    .forEach {
                        File(phone.dir, "$it.tmp").writeText("interrupted")
                    }
            StorageDamage.UNREADABLE_PARENT_DEVICE ->
                (phone.ciphers.getValue("pairing-baby-2.bin") as FakeCipher).unreadable = true
            StorageDamage.UNDELETABLE_BABY_DEVICE ->
                File(phone.dir, "pairing-parent-3.bin").apply {
                    // A non-empty directory cannot be deleted by any user, root included.
                    delete()
                    mkdirs()
                    File(this, "stuck").writeText("x")
                }
        }
    }

    private fun legacyRecord() =
        StoredPairing(
            Base64.getUrlEncoder().withoutPadding().encodeToString(ByteArray(PSK_BYTES)),
            listOf("wss://fake.example"),
            true,
        )

    /** The names of the pairing record files in [device]'s storage, with their `.tmp` siblings. */
    fun pairingFiles(device: Role): List<String> =
        checkNotNull(phone(device).dir.list()).filter { PAIRING_FILE.matches(it) }.sorted()

    /** True when every Keystore key the phone ever used for a pairing is deleted. */
    fun allKeysDeleted(device: Role): Boolean {
        val phone = phone(device)
        val used =
            phone.ciphers.values + listOfNotNull(phone.legacyCipher.takeIf { phone.legacySeeded })
        return used.all { it.deleted() }
    }

    /** Noise alerts the parent phone raised (the full-screen notification would open). */
    val parentNoiseAlerts: Int
        get() = parentPhone.sink.noise.size

    /** Times the parent phone's vibration channel started. */
    val parentVibrations: Int
        get() = parentPhone.sink.vibrations

    /** Times the parent phone stopped its running alert. */
    val parentNoiseEnds: Int
        get() = parentPhone.sink.noiseEnds

    /** Times the core's warning tone was due on the parent phone. */
    val parentWarningTones: Int
        get() = parentPhone.sink.warningTones

    /** Noise alerts of the parent phone that started a new event (full alert). */
    val parentFullNoiseAlerts: Int
        get() = parentPhone.sink.fullNoiseAlerts

    /**
     * The baby phone has (or lacks) Do Not Disturb access; without it quiet mode never turns on.
     */
    fun setBabyDoNotDisturbAccess(granted: Boolean) {
        babyPhone.silence.access = granted
    }

    /** False: the baby platform has no device status to report (nothing is ever sent). */
    fun setBabyStatusAvailable(available: Boolean) {
        babyPhone.silence.statusAvailable = available
    }

    /** The baby phone reports this device state (ringer, Do Not Disturb, next alarm). */
    fun setBabyDevice(device: BabyDevice) {
        babyPhone.silence.device = device
    }

    /** The baby's quiet-mode rule is on or off (as if the baby switched it). */
    fun setBabyQuiet(on: Boolean) {
        babyPhone.silence.active = on
    }

    /** True while the baby phone's quiet-mode (Do Not Disturb) rule is on. */
    val babyQuietOn: Boolean
        get() = babyPhone.silence.active

    /** The parent phone's audio output changes, as its route watcher reports it. */
    fun parentOutputChanged(output: OutputUi) = parentPhone.controller.onOutputChanged(output)

    /**
     * The alert setting the parent platform last sent to the core of its current run
     * (`LinkInput.SetAlertSetting`), or null while it sent none in this run. The platform records
     * what it sends in the parent state at the moment of the call.
     */
    val parentAlertSettingAtCore: AlertSettingUi?
        get() = parentPhone.controller.parent.value.alertSetting

    /** What the device's alert layer was asked to play and show for the chain and the chime. */
    fun feedbackOf(role: Role, parentIndex: Int = 0): RecordingSink = phone(role, parentIndex).sink

    /** Link-loss alarms the parent phone number [parentIndex] raised. */
    fun linkLostAlarmsOf(parentIndex: Int): Int = parentPhones[parentIndex].sink.lost.size

    /** Link-loss alarms the parent phone raised. */
    val parentLinkLostAlarms: Int
        get() = parentPhone.sink.lost.size

    /** Every address a mailbox socket was opened at (for failure messages). */
    val openedUrls: List<String>
        get() = net.openedUrls.toList()

    /** Every frame the fake network carried so far: signaling frames and data-channel sends. */
    val carriedFrames: List<String>
        get() = net.carried.toList()

    /** The last used day of the device's first saved pairing, null while none or unreadable. */
    fun lastUsedDayOf(role: Role): Int? {
        val phone = phone(role)
        val id = phone.pairings.ids(role).firstOrNull() ?: return null
        return phone.pairings.store(role, id).load()?.lastUsedDay
    }

    /** The PSK and pin of every readable saved pairing of [role], in slot order. */
    fun savedSecretsOf(role: Role): List<SavedSecret> {
        val phone = phone(role)
        return phone.pairings.ids(role).mapNotNull { id ->
            phone.pairings.store(role, id).load()?.let {
                SavedSecret(it.pskB64url, it.parentSecretB64url)
            }
        }
    }

    /** How many pairing slots of [role] hold a readable record. */
    fun storedPairingsOf(role: Role): Int {
        val phone = phone(role)
        return phone.pairings.ids(role).count { phone.pairings.store(role, it).load() != null }
    }

    /**
     * The pairing files of [role]'s phone whose Keystore key was deleted, as slot numbers (1
     * first).
     */
    fun deletedKeySlotsOf(role: Role): Set<Int> =
        phone(role)
            .ciphers
            .entries
            .filter { (file, c) ->
                file.startsWith("pairing-${role.name.lowercase()}") && c.deleted()
            }
            .map { (file, _) ->
                file.substringAfterLast('-').removeSuffix(".bin").toIntOrNull() ?: 1
            }
            .toSet()

    private fun PairingCipher.deleted() =
        (this as? FakeCipher)?.keyDeleted ?: (this as? FlakyCipher)?.keyDeleted ?: false

    /** The virtual monotonic clock (what the contract's elapsed timestamps are measured on). */
    fun elapsedMs(): Long = scheduler.elapsedMs()

    /** The virtual wall clock. */
    fun wallMs(): Long = scheduler.wallMs()

    /** Virtual time moves by [ms]; everything due runs in order. */
    fun advance(ms: Long) = scheduler.advanceBy(ms)

    /** The baby's microphone hears [rms] (0.0 to 1.0) until [stopNoise]. */
    fun injectNoise(rms: Double = NOISE_RMS) {
        babyMedia.forEach { it.micRms = rms }
        parentMedia.forEach { it.remoteRms = rms }
        noiseRms = rms
    }

    fun stopNoise() {
        // A real microphone keeps reporting the quiet room; with no frames the noise gate would
        // stay
        // loud and the core would never end the event.
        babyMedia.forEach { it.micRms = QUIET_RMS }
        parentMedia.forEach { it.remoteRms = null }
        noiseRms = null
    }

    /** Both ends of every live connection fail at once and none is made until [restoreNetwork]. */
    /** The baby phone's charger is plugged in or pulled out; the next battery read sees it. */
    fun setBabyPlugged(plugged: Boolean) {
        babyPlugged = plugged
    }

    fun dropNetwork() {
        net.outage = true
        net.breakAll()
    }

    /**
     * The relay refuses every new join with "unsupported protocol" (a terminal failure for a link
     * that has not verified its peer yet) until it is set back to false.
     */
    fun relayRejectsProtocol(rejects: Boolean) {
        net.relay.rejectProtocol = rejects
    }

    fun setKeyguardLocked(role: Role, locked: Boolean) {
        phone(role).keyguardLocked = locked
    }

    fun setMonitorOverKeyguard(role: Role, shown: Boolean) {
        phone(role).monitorOverKeyguard = shown
    }

    /**
     * One device loses its network: every live connection fails (both ends see it) and none is made
     * until [restoreDeviceNetwork]. The other device keeps its own network.
     */
    fun dropDeviceNetwork(role: Role) {
        net.deviceOffline.add(role)
        net.breakAll()
    }

    /** The device's network is back: the cores' next attempts connect again. */
    fun restoreDeviceNetwork(role: Role) {
        net.deviceOffline.remove(role)
        phone(role).signalNetworkAvailable()
    }

    private fun phone(role: Role, parentIndex: Int = 0) =
        if (role == Role.BABY) babyPhone else parentPhones[parentIndex]

    /** The name the system offers for the phone of [role] (null: none); only a suggestion. */
    fun offerSystemDeviceName(role: Role, name: String?) {
        phone(role).systemDeviceName = name
    }

    /** How often the device's network watcher reported a restored network. */
    fun networkAvailableSignals(role: Role): Int = phone(role).availableSignals.get()

    /** Attempts the device's media engine was asked to create. */
    fun attemptsCreated(role: Role): Int = net.fakeAttempts.count { it.baby == (role == Role.BABY) }

    /** Attempts of the device that are still open. */
    fun liveAttempts(role: Role): Int =
        net.fakeAttempts.count { it.baby == (role == Role.BABY) && !it.closed }

    /** The network is back: the cores' next attempts connect again. */
    fun restoreNetwork() {
        net.outage = false
        (listOf(babyPhone) + parentPhones).forEach { it.signalNetworkAvailable() }
    }

    /**
     * The baby app starts again (process restart): a new controller over the saved files. Only
     * after monitoring was stopped, since the old controller is not shut down.
     */
    fun restartBaby() = babyPhone.boot(first = false)

    /**
     * The device's process dies without a clean stop; [restartBaby] or [restartParent] resumes.
     * [parentIndex] picks the parent phone (0, the default, is "the" parent of older fixtures).
     */
    fun killDevice(role: Role, parentIndex: Int = 0) =
        (if (role == Role.BABY) babyPhone else parentPhones[parentIndex]).kill()

    /** The next forget marker [role]'s phone writes ends its process right after the write. */
    fun crashAfterForgetMarker(role: Role) {
        phone(role).forgetMarker.armed = true
    }

    /** The pairing ids whose forget marker is on [role]'s phone (forgetting not finished). */
    fun pendingForgetMarkers(role: Role): Set<PairingId> = phone(role).forgetMarker.pending()

    /**
     * The saved pairing in [id]'s slot is replaced by a new one with another pairing id, as if its
     * deletion had finished and a new pairing took the free slot before the marker was cleared.
     */
    fun replaceSlotWithNewPairing(role: Role, id: ConnectionId) {
        val store = phone(role).pairings.store(role, id)
        val old = checkNotNull(store.load()) { "slot ${id.value} holds no pairing" }
        store.save(
            // A new pairing is a new record: it carries none of the old one's own gate values.
            old.copy(
                pairingId = PairingId("replacement-${role.name.lowercase()}-${id.value}"),
                ownGate = null,
            )
        )
    }

    /** The device's sealed pairing record cannot be written until [failSealedWrites] is false. */
    fun failSealedWrites(role: Role, fail: Boolean) {
        phone(role).cipher.failing = fail
    }

    /** Sealed writes the device tried while they failed, as the virtual times they were tried. */
    fun failedSealedWriteTimesMs(role: Role): List<Long> = phone(role).cipher.failedAtMs

    /** As [restartBaby], for the parent app. */
    fun restartParent(parentIndex: Int = 0) = parentPhones[parentIndex].boot(first = false)

    fun close() {
        (listOf(babyPhone) + parentPhones).forEach {
            runCatching { it.controller.stopMonitoring() }
        }
        scheduler.runUntilIdle()
    }

    companion object {
        /**
         * [babyDevSound]: the dev-only sound collector hook of the baby (null: none, as in
         * release).
         */
        fun create(
            dir: File,
            babyDevSound: DevSoundHook? = null,
            parentCount: Int = 1,
            caps: RoleCaps = RolePairings.CAPS,
        ): TestPhones {
            require(parentCount >= 1) { "at least one parent phone" }
            return TestPhones(dir, babyDevSound, parentCount, caps)
        }

        private const val PSK_BYTES = 32
        private const val LEGACY_FILE = "pairing.bin"

        /** A record file of any slot or role, the legacy file, or an interrupted write of one. */
        private val PAIRING_FILE = Regex("""pairing(-(baby|parent)(-\d+)?)?\.bin(\.tmp)?""")
        private const val FULL_SCALE = 32768.0
        private const val BABY_SEED = 0x6275_6279L
        private const val SEEDED_PSK = 0x7365_6564L
        private const val PARENT_SEED = 0x7061_7265L
        private const val NOISE_RMS = 0.3
        private const val QUIET_RMS = 0.002
        private const val OWN_BATTERY_PCT = 57
    }
}

/** Deterministic and recording: the first 32-byte draw of the baby is its pairing secret. */
private class RecordingRandom(seed: Long) : SecureRandom() {
    private val inner = java.util.Random(seed)
    val drawn = CopyOnWriteArrayList<ByteArray>()

    override fun nextBytes(bytes: ByteArray) {
        inner.nextBytes(bytes)
        drawn += bytes.copyOf()
    }

    override fun nextLong() = inner.nextLong()
}

/** The English default names of the catalogue, for tests that have no string resources. */
val ENGLISH_DEFAULT_NAMES = DefaultNames { role, n ->
    val base = if (role == Role.PARENT) "Baby device" else "Parent device"
    if (n == 1) base else "$base $n"
}

/** The process died: thrown by [CrashingForgetMarker] to cut the forget short. */
class ProcessDied : RuntimeException("simulated process death")

/** A [ForgetMarker] that, when armed, ends the process right after the next write. */
class CrashingForgetMarker(private val inner: ForgetMarker, private val die: () -> Unit) :
    ForgetMarker by inner {
    @Volatile var armed = false

    override fun write(pairingId: PairingId) {
        inner.write(pairingId)
        if (!armed) return
        armed = false
        die()
        throw ProcessDied()
    }
}
