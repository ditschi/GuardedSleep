package org.guardedsleep.app.link

import java.security.SecureRandom
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.ScheduledExecutorService
import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.update
import org.guardedsleep.app.alerts.AlertSink
import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.media.AmbientCaptureFactory
import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.media.MediaEngine
import org.guardedsleep.app.outputs.OutputSink
import org.guardedsleep.app.outputs.SmartHomePort
import org.guardedsleep.app.pairing.DefaultNames
import org.guardedsleep.app.pairing.PairingLoad
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.readiness.DeviceCheckRequest
import org.guardedsleep.app.readiness.DeviceChecker
import org.guardedsleep.app.readiness.ReadinessChecker
import org.guardedsleep.app.settings.NightClock
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.silence.SilenceGateway
import org.guardedsleep.app.ui.model.AlarmToneId
import org.guardedsleep.app.ui.model.AlarmTonePlayback
import org.guardedsleep.app.ui.model.AlertPresetUi
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.TurnSaveResult
import org.guardedsleep.app.ui.model.TurnServerEntry
import uniffi.guardedsleep_core.LinkInput

/**
 * The platform layer's single entry point for the UI. Owns at most one [LinkRunner] (one
 * [uniffi .guardedsleep_core.CoreLink]) per monitoring or pairing run, keeps the persisted choices,
 * and maps the core's status and events onto the UI models. Decisions about the link itself stay in
 * the core.
 */
class LinkController(
    private val settingsRepo: SettingsRepository,
    private val pairings: RolePairings,
    private val turnStore: TurnStore,
    private val signaling: SignalingFactory,
    private val mediaFactory: (Role, IceConfig) -> MediaEngine,
    private val silence: SilenceGateway,
    private val alerts: AlertSink,
    private val readiness: ReadinessProvider,
    private val host: MonitorHost,
    private val network: NetworkWatcher,
    private val clock: Clock = SystemClockSource,
    private val newExecutor: () -> ScheduledExecutorService = {
        Executors.newSingleThreadScheduledExecutor { r -> Thread(r, "gs-core") }
    },
    private val random: SecureRandom = SecureRandom(),
    /**
     * The name this device shows on the other device ("Connected to {name}"), sent over the
     * verified DataChannel only, by both roles. The wiring passes the user's setting (empty by
     * default); never the phone model, an identifier or a fingerprint.
     */
    private val deviceName: () -> String = { "" },
    /** The numbered default name of a saved connection, in the app language (`pairing`). */
    private val defaultNames: DefaultNames,
    /** Parent: microphone permission and unlocked device, asked before every `set_talk`. */
    private val talkGate: TalkGate = TalkGate.Open,
    /** Parent: opens the microphone for the start-volume measurement; null measures nothing. */
    private val ambientCaptures: AmbientCaptureFactory? = null,
    private val ambientExecutor: (() -> java.util.concurrent.Executor)? = null,
    /** Sees every input handed to a run's core; tests only. */
    private val inputTap: (LinkInput) -> Unit = {},
    private val chimePreview: TalkChimePreview = TalkChimePreview {},
    /** Offset of the local time zone at an instant, for the night mode window; tests replace it. */
    private val localOffsetMs: (Long) -> Long = NightClock::systemOffsetMs,
    /** Baby: the device check of the setup screen; null (previews, tests) leaves it unknown. */
    private val deviceChecker: DeviceChecker? = null,
    // Executor seams: production keeps one daemon thread each; the journey tests pass the virtual
    // scheduler so no work runs outside the test thread.
    private val deviceCheckIo: ExecutorService = Executors.newSingleThreadExecutor { r ->
        Thread(r, "gs-device-check").apply { isDaemon = true }
    },
    /** The sealed TURN entry is written here so the caller never blocks. */
    private val turnIo: ExecutorService = Executors.newSingleThreadExecutor { r ->
        Thread(r, "gs-turn-io").apply { isDaemon = true }
    },
    /** The connected-since-start flag is written (and cleared) here, off the core thread. */
    private val persistIo: ExecutorService = ConnectedFlagKeeper.newIo(),
    /** Dev builds: the sound collector (`spike-sound-classification`); null in release builds. */
    private val devSound: DevSoundHook? = null,
    /** Parent: the delivery queue of the user's outputs (`add-local-alert-outputs`). */
    private val outputs: OutputSink? = null,
    /** The offline LAN (`add-offline-lan` 2.1, 2.3); [LanHost.None] where there is none. */
    private val lan: org.guardedsleep.app.lan.LanHost = org.guardedsleep.app.lan.LanHost.None,
    /** Parent: the saved smart home settings and the delivery health; null shows no output. */
    private val smartHome: SmartHomePort? = null,
) : AppController {
    private val devSoundRelay = DevSoundRelay(devSound)
    private val lanSession = LanSession(lan, pairings) { settingsRepo.current.monitoringActive }
    private val connectedFlag = ConnectedFlagKeeper(persistIo, pairings) { run }

    override val devSettings: DevSettings? = devSoundRelay.settings

    private val _app = MutableStateFlow(AppState())

    // Declared before `init`, which already publishes the app state.
    private val deviceCheck = DeviceCheckState(clock)
    private val appLock = Any()
    private val adapt = AdaptStartVolume(ambientCaptures, ambientExecutor)

    /** Counts the times the app came to the foreground (the service re-reads the permission). */
    val foregrounds: StateFlow<Int> = adapt.foregrounds

    private val foreground = ForegroundGuard(host, alerts, settingsRepo, ::refreshApp)
    private val lastUsed = LastUsedKeeper(persistIo, clock, localOffsetMs)
    private val connections = ConnectionBook(settingsRepo, pairings, lastUsed::today)

    private val appStates =
        AppStateFactory(settingsRepo, pairings, connections, talkGate, deviceCheck)
    private val turnSettings = TurnSettings(turnStore, turnIo)
    private val _settings =
        MutableStateFlow(withTurn(settingsRepo.current.settings, turnSettings.credentials))
    private val homeSettings = SmartHomeSettings(smartHome, _settings, pairings, ::refreshReadiness)
    private val _pairing = MutableStateFlow<PairingState?>(null)

    override val app: StateFlow<AppState> = _app
    override val settings: StateFlow<SettingsState> = _settings
    override val pairing: StateFlow<PairingState?> = _pairing
    override val parent: StateFlow<ParentMonitorState>
        get() = parentModel.state

    override val baby: StateFlow<BabyMonitorState>
        get() = babyModel.state

    private val parentEffects = ParentRunEffects(settingsRepo, alerts) { run }

    private val preemptingAlerts: AlertSink =
        PreemptingAlertSink(alerts, currentRun = { run }, talkActive = { parentModel.talkActive() })

    private val parentModel =
        ParentModel(clock, preemptingAlerts, parentEffects) {
            _settings.value.threshold.toDouble()
        }
    private val babyModel = BabyModel(clock)
    private val babySilence = BabySilence(silence, babyModel)

    private val forgetter =
        ConnectionForgetter(
            settingsRepo,
            pairings,
            connections,
            lanSession,
            babySilence,
            parentModel,
            deviceCheck,
            ::stopMonitoring,
            ::cancelPairing,
            ::refreshApp,
        )

    @Volatile private var lastReadinessAt = clock.elapsedMs()
    @Volatile private var run: Run? = null
    private var runCounter = 0

    init {
        connections.startFresh()
        refreshApp()
        babyModel.setSettings(_settings.value.threshold, _settings.value.holdSeconds)
        babySilence.publishInactive()
        babyModel.setSilenceRestoredNotice(silence.restoreLeftover())
        showStoredParentState()
    }

    /**
     * The pause and the soft window of an earlier run, shown again after a start or role change.
     */
    private fun showStoredParentState() {
        val s = settingsRepo.current
        parentModel.showStoredPause(s.pauseUntilWallMs, s.pauseNoiseSeen)
        parentModel.showStoredSoftWindow(s.softWindowUntilWallMs)
    }

    // ---- app ---------------------------------------------------------------------------------

    override fun chooseRole(role: Role) = enterRole(role)

    /**
     * Makes [role] the session role. Both pairings are kept: a role change never forgets one, and
     * the start mode stays as it is. The parent's in-memory pause is dropped on a change; the
     * persisted one belongs to its role and comes back with it.
     */
    private fun enterRole(role: Role) {
        if (settingsRepo.current.role != role) {
            settingsRepo.update { it.copy(role = null) }
            parentModel.clearPause()
            settingsRepo.update { it.copy(role = role) }
        }
        showStoredParentState()
        deviceCheck.invalidate()
        refreshApp()
    }

    override fun startConnection(role: Role, id: ConnectionId) {
        if (settingsRepo.current.monitoringActive || !connections.isSaved(role, id)) return
        enterRole(role)
        // An explicit start is this app start's entry into the role: no automatic start after it.
        autoStartPending = false
        selectConnection(id)
        startMonitoring()
    }

    override fun setUpNewDevices(role: Role) {
        if (settingsRepo.current.monitoringActive) return
        enterRole(role)
        startPairing()
    }

    override fun setDefaultRole(role: Role?) {
        settingsRepo.update { it.copy(defaultRole = role) }
        refreshApp()
    }

    override fun completeOnboarding() {
        settingsRepo.update { it.copy(onboardingDone = true) }
        refreshApp()
    }

    override fun completePermissionsIntro() {
        settingsRepo.update { it.copy(onboardingDone = true, permissionsIntroDone = true) }
        refreshApp()
    }

    override fun updateSettings(transform: (SettingsState) -> SettingsState) {
        val before = _settings.value
        val after = transform(before).keepingTurnOf(before)
        if (after == before) return
        settingsRepo.update { it.copy(settings = after) }
        _settings.value = after
        refreshApp()
        babyModel.setSettings(after.threshold, after.holdSeconds)
        if (after.connectionAlarmTone != before.connectionAlarmTone) alerts.alarmToneChanged()
        // The headphones item depends on the output setting: re-check now, not in five minutes.
        if (after.alertOutput != before.alertOutput) refreshReadiness()
        val r = run ?: return
        if (after.onlyLocal != before.onlyLocal) restartForOnlyLocal(r)
        settingsSync.apply(r, before, after)
        parentIntents.softAlertChanged(r, before, after)
        adapt.settingChanged(r.takeIf { it.role == Role.PARENT }?.runner, before, after)
    }

    /**
     * The switch changes the mailbox set the core is given, so a running run starts again from the
     * stored pairing (a pairing in progress is cancelled; the screen starts a fresh invite).
     */
    private fun restartForOnlyLocal(r: Run) {
        if (r.pending != null) {
            cancelPairing()
            return
        }
        r.store.load()?.let { resumeRun(r.role, r.slot, it, monitoring = r.monitoring) }
    }

    @Synchronized
    override fun setTurnServer(entry: TurnServerEntry): TurnSaveResult {
        val result = turnSettings.save(entry)
        if (result == TurnSaveResult.SAVED || result == TurnSaveResult.CLEARED) publishTurn()
        return result
    }

    @Synchronized
    override fun clearTurnServer() {
        turnSettings.clear()
        publishTurn()
    }

    private fun publishTurn() = _settings.update { withTurn(it, turnSettings.credentials) }

    override suspend fun saveWebhookOutput(url: String, confirmedHost: String?) =
        homeSettings.saveWebhook(url, confirmedHost)

    override suspend fun saveMqttOutput(entry: MqttEntry, confirmedHost: String?) =
        homeSettings.saveMqtt(entry, confirmedHost)

    override fun clearSmartHomeOutput(target: SmartHomeTarget) = homeSettings.clear(target)

    override suspend fun sendSmartHomeTestEvent() = homeSettings.sendTests()

    override fun trustSmartHomeCertificate(target: SmartHomeTarget, fingerprint: String) =
        homeSettings.trust(target, fingerprint)

    override fun forgetPairing() {
        // Taken first: stopping clears the session's choice, and this deletes the one in use.
        connections.viewRole()?.let { forgetter.pairing(it, connections.activeId(it)) }
    }

    override fun selectConnection(id: ConnectionId) {
        val role = settingsRepo.current.role ?: return
        // The choice is per session: it does not change while monitoring runs.
        if (settingsRepo.current.monitoringActive || !connections.isSaved(role, id)) return
        settingsRepo.update { it.copy(pairingId = id.value) }
        refreshApp()
    }

    override fun renameConnection(role: Role, id: ConnectionId, name: String): Boolean =
        connections.rename(role, id, name).also { if (it) refreshApp() }

    override fun setDefaultConnection(role: Role, id: ConnectionId) {
        if (pairings.setDefault(role, id)) refreshApp()
    }

    /** A user stop; Home lists the saved connections. */
    override fun chooseAnotherConnection() = stopMonitoring()

    override fun clearDefaultConnection(role: Role) {
        pairings.clearDefault(role)
        refreshApp()
    }

    override fun forgetConnection(role: Role, id: ConnectionId) = forgetter.connection(role, id)

    override fun forgetAll() = forgetter.all()

    /**
     * MainActivity start/resume: resume a monitoring flag that outlived the process and re-check
     * readiness.
     */
    fun onForeground() {
        adapt.onForeground()
        if (!autoStartOnce() && shouldResumeHost()) foreground.start()
        refreshReadiness()
    }

    /** A monitoring flag that outlived the process (or a lost service) with a pairing to resume. */
    private fun shouldResumeHost(): Boolean {
        if (!settingsRepo.current.monitoringActive) return false
        if (run != null && !foreground.lost) return false
        return connections.activeStoreOrNull()?.exists() == true
    }

    /**
     * "The first time the parent role is entered in this app start": set once per process (this
     * construction) and consumed by that entry (first [onForeground] with the parent role, first
     * [startConnection] of the parent). The start mode and the parent default are independent. The
     * baby unit monitoring or showing an invite first clears it ([startRun]). Touched on the main
     * thread only (lifecycle callbacks and UI actions).
     */
    private var autoStartPending = true

    /** True for the monitoring session the automatic start began, until monitoring stops. */
    private var autoStarted = false

    /**
     * Parent only (`device-setup`, "Automatic start with the default connection"): a connection the
     * user marked as default starts monitoring on the first entry into the parent role. A running
     * or resumable monitoring flag, an open pairing, unfinished onboarding or a missing marker act
     * on nothing, but the entry is used up. Returns true when it started monitoring.
     */
    private fun autoStartOnce(): Boolean {
        if (!autoStartPending) return false
        val p = settingsRepo.current
        if (p.role != Role.PARENT) return false
        autoStartPending = false
        if (!p.onboardingDone || p.monitoringActive) return false
        if (_pairing.value != null) return false
        val id = pairings.markedDefaultId(Role.PARENT) ?: return false
        selectConnection(id)
        autoStarted = true
        startMonitoring()
        return true
    }

    fun refreshReadiness() {
        if (settingsRepo.current.role == Role.PARENT)
            parentModel.setReadiness(readiness.check(), readiness.ownBatteryPct())
    }

    /** The alert output changed (`OutputWatcher`); the monitor names it. */
    fun onOutputChanged(output: OutputUi) {
        parentModel.setOutput(output)
        val r = synchronized(this) { run }
        adapt.onOutput(output, r?.takeIf { it.role == Role.PARENT }?.runner)
    }

    /**
     * The setting "Adapt start volume to surroundings", off by default and stored on this device
     * only; [updateSettings] tells the core and the service when it changes.
     */
    override fun setAdaptStartVolume(enabled: Boolean) = updateSettings {
        it.copy(adaptStartVolume = enabled)
    }

    override fun closeTestSheet() = parentModel.setTestStartVolume(null)

    /** MonitorService reports whether it is in the foreground. */
    fun onServiceRunning(running: Boolean) = foreground.onServiceRunning(running)

    // ---- device check ------------------------------------------------------------------------

    private val deviceCheckRunner = deviceChecker?.let {
        DeviceCheckRunner(deviceCheck, it, deviceCheckIo, ::refreshApp)
    }

    override fun runDeviceCheck(force: Boolean) {
        val runner = deviceCheckRunner ?: return
        if (settingsRepo.current.role != Role.BABY) return
        runner.run(force) {
            DeviceCheckRequest(
                mailboxUrls = deviceCheckMailboxUrls(connections, _settings.value),
                sampleMic = run == null,
                threshold = _settings.value.threshold.toDouble(),
            )
        }
    }

    // One build-and-set at a time (the device-check thread calls it too): every build reads the
    // live state inside the lock, so an older snapshot never overwrites a newer one.
    private fun refreshApp() {
        synchronized(appLock) { _app.value = appStates.build(autoStarted, foreground.lost) }
        homeSettings.refreshAvailability()
    }

    // ---- pairing -----------------------------------------------------------------------------

    override fun startPairing() {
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
        if (settingsRepo.current.monitoringActive) stopMonitoring()
        cancelPairing()
        _pairing.value = PairingState(PairingPhase.SCANNING)
    }

    private fun startBabyInvite() {
        // At the cap nothing is offered and nothing is replaced until one pairing is forgotten.
        val slot = connections.newPairingId(Role.BABY) ?: return
        // No microphone, no code and no connection: the screen says why and offers the permission;
        // it asks again once it is granted (`device-setup` "Baby unit permission gate").
        if (!talkGate.micPermission()) {
            cancelPairing()
            _pairing.value = PairingState(PairingPhase.NEEDS_MICROPHONE)
            refreshApp()
            return
        }
        // "Pair again" from the monitor screen: the monitoring flag must go first, or the monitor
        // screen stays up over the invite (found by the UI journeys).
        if (settingsRepo.current.monitoringActive) stopMonitoring()
        cancelPairing()
        stopRun(userStop = true)
        // The baby's own choice for a NEW invite: the settings list (Advanced or the build
        // default).
        val invite =
            BabyInvite.create(inviteUrls(_settings.value), random, clock, lanSession.inviteUrl())
        if (invite == null) {
            lanSession.inviteEnded()
            _pairing.value = PairingState(PairingPhase.FAILED, error = PairingError.UNREACHABLE)
            return
        }
        _pairing.value =
            PairingState(
                PairingPhase.SHOWING_CODE,
                codePayload = invite.text,
                expiresAtElapsedMs = invite.pending.expiresAt?.value,
            )
        lanSession.registerInvite(slot, invite.pending.psk)
        startRun(RunSpec.pairing(Role.BABY, slot, invite.pending))
    }

    override fun refreshPairingCode() = startPairing()

    override fun cancelPairing() {
        val r = run
        if (r?.pending != null) stopRun(userStop = true)
        lanSession.inviteEnded()
        _pairing.value = null
    }

    override fun submitPairingCode(payload: String) {
        if (settingsRepo.current.role != Role.PARENT) return
        // At the cap nothing is added until one pairing is forgotten (the screens hide the button).
        val slot = connections.newPairingId(Role.PARENT) ?: return
        when (val parsed = PairingPayload.parse(payload, clock.wallMs())) {
            is PairingPayload.Companion.Result.Rejected ->
                _pairing.value = PairingState(PairingPhase.FAILED, error = parsed.error)
            is PairingPayload.Companion.Result.Ok -> {
                stopRun(userStop = true)
                _pairing.value = PairingState(PairingPhase.CONNECTING)
                // Persisted only after the first verification, so a wrong code never leaves a
                // pairing.
                val pending =
                    PendingPairing.forScannedCode(parsed.payload, ElapsedMs(clock.elapsedMs()))
                startRun(RunSpec.pairing(Role.PARENT, slot, pending))
            }
        }
    }

    // ---- monitoring --------------------------------------------------------------------------

    override fun startMonitoring() {
        // A baby unit without the microphone could only watch silence: it never starts
        // (`device-setup` "No later permission prompts"); the screens ask for the permission.
        if (settingsRepo.current.role == Role.BABY && !talkGate.micPermission()) {
            PocLog.event("baby_start_refused", "reason" to "no_microphone")
            refreshApp()
            return
        }
        // The session's connection stays fixed while monitoring runs, also over a restart.
        val id = settingsRepo.current.role?.let(connections::activeId)?.value
        connectedFlag.userStarts(run != null)
        settingsRepo.update { it.copy(monitoringActive = true, pairingId = id ?: it.pairingId) }
        refreshApp()
        foreground.start()
    }

    /** What [ensureRun] found. */
    enum class EnsureRun {
        /** A run exists. */
        RUNNING,

        /** No role or no pairing: monitoring cannot run. */
        NO_PAIRING,

        /** The pairing is kept but unreadable right now; the caller retries once. */
        UNREADABLE,
    }

    /**
     * Called by the service once it is in the foreground: starts (or adopts) the run. Anything but
     * [EnsureRun.RUNNING] while monitoring is persisted active must not leave the service up: the
     * service reports it through [onServiceRunning] (platform fact, same path as a lost service).
     */
    fun ensureRun(): EnsureRun {
        val existing = run
        if (existing != null && !existing.missesHub(pairings)) {
            promote(existing)
            return EnsureRun.RUNNING
        }
        val role = settingsRepo.current.role ?: return EnsureRun.NO_PAIRING
        val slot = connections.activeId(role)
        return when (val r = pairings.store(role, slot).loadResult()) {
            PairingLoad.Absent -> EnsureRun.NO_PAIRING
            PairingLoad.Unreadable -> EnsureRun.UNREADABLE
            is PairingLoad.Loaded -> {
                val stored = connectedFlag.resumed(role, slot, r.pairing)
                resumeRun(role, slot, stored, resuming = connectedFlag.resuming)
                EnsureRun.RUNNING
            }
        }
    }

    private fun promote(r: Run) {
        if (r.monitoring) return
        r.monitoring = true
        lanSession.monitoringStarted(r)
        if (r.role == Role.BABY) babySilence.apply(_settings.value.silenceWhileMonitoring)
    }

    override fun stopMonitoring() {
        // The next start preselects the default connection again.
        autoStarted = false
        val ended = settingsRepo.current.role?.let { it to connections.activeId(it) }
        settingsRepo.update { it.copy(monitoringActive = false, pairingId = null) }
        lanSession.monitoringStopped(run)
        stopRun(userStop = true)
        connectedFlag.userStops(ended)
        // PAIRED outlives the pairing it reports: left in place, the next screen after "Stop" would
        // be the pairing screen again instead of the home (found by the UI journeys).
        if (_pairing.value?.phase == PairingPhase.PAIRED) _pairing.value = null
        foreground.stop()
    }

    /**
     * The core refused this parent (`places_full`): nothing to resume; the notice keeps the run.
     */
    private fun clearResume() {
        settingsRepo.update { it.copy(monitoringActive = false, pairingId = null) }
        refreshApp()
    }

    /** OK on the notice: the run it kept is released, then the notice and its notification end. */
    override fun acknowledgePlacesFull() =
        stopMonitoring().also { parentModel.acknowledgePlacesFull() }

    override fun letAnotherParentJoin() = parentIntents.letAnotherParentJoin()

    private fun resumeRun(
        role: Role,
        slot: ConnectionId,
        stored: StoredPairing,
        monitoring: Boolean = true,
        resuming: Boolean = false,
    ) =
        RunSpec.stored(role, slot, stored, clock.elapsedMs()).resumingFrom(stored, resuming).let {
            startRun(if (monitoring) it else it.withoutMonitoring())
        }

    override fun alertPreset(preset: AlertPresetUi): AlertSettingUi =
        AlertSettingSync.preset(preset)

    override fun alertDelaysMs(): List<Long> = AlertSettingSync.delaysMs()

    override fun customAlertSetting(vibration: ChannelPlanUi, sound: ChannelPlanUi) =
        AlertSettingSync.custom(vibration, sound)

    override fun alertSettingRisky(setting: AlertSettingUi): Boolean =
        AlertSettingSync.risky(setting)

    override fun switchSessionAlertSetting(setting: AlertSettingUi) =
        parentIntents.sendAlertSetting(setting)

    override fun dismissRiskyChip() = parentModel.dismissRiskyChip()

    private fun startRun(spec: RunSpec) {
        val role = spec.role
        val pending = spec.pending
        val monitoring = spec.monitoring
        // The baby unit ran or showed an invite in this app start: no automatic parent start.
        if (role == Role.BABY) autoStartPending = false
        stopRun(userStop = false)
        // The run takes the microphone: a running device check stops sampling and is dropped.
        deviceCheck.invalidate()
        val s = _settings.value
        val config = buildLinkConfig(spec, s, deviceName(), newSeed())
        devSoundRelay.runStarting(role, config)
        val r =
            Run(
                ++runCounter,
                role,
                spec.slot,
                if (spec.isPending) pending else null,
                monitoring,
                pairings,
            )
        r.resume = spec.resume
        runnerAssembly.assemble(r, spec, config, s)
        val runner = r.runner
        synchronized(this) { run = r }
        parentModel.reset()
        if (role == Role.PARENT) parentModel.runStarted(ElapsedMs(clock.elapsedMs()))
        babyModel.reset()
        babySilence.publishInactive()
        network.start {
            runner.input(LinkInput.NetworkAvailable)
            lanSession.networkChanged(r)
        }
        // The other seats first: the hub's actions for them arrive once the primary starts it.
        r.extras.forEach { it.runner.start() }
        runner.start()
        lanSession.runStarted(r, monitoring)
        foreground.publishAlert()
        if (role == Role.PARENT) {
            parentIntents.onRunStarted(runner, s)
            adapt.send(runner, s.adaptStartVolume)
            refreshReadiness()
        } else {
            settingsSync.sendTalkBack(runner, s)
            if (monitoring) babySilence.apply(s.silenceWhileMonitoring)
        }
    }

    private val runnerAssembly by lazy {
        RunnerAssembly(
            RunnerDeps(signaling, clock, random, inputTap, newExecutor, adapt, outputs),
            connectedFlag,
            runHost,
            recorder,
            babySilence,
            RunSetup(pairings, mediaFactory, turnSettings, { ++runCounter }, ::newSeed),
        )
    }

    private fun stopRun(userStop: Boolean) {
        val r = synchronized(this) { run.also { run = null } } ?: return
        network.stop()
        lanSession.runStopped(r)
        // The primary ends the shared thread and engine, so it goes last.
        for (x in r.extras + r) if (userStop) x.runner.stop() else x.runner.abort()
        parentModel.reset()
        babyModel.reset()
        if (r.role == Role.BABY) babySilence.deactivate()
        alerts.clear()
        outputs?.stop()
    }

    /** A fresh seed for every run: the core derives every nonce from it. */
    private fun newSeed() = ByteArray(CORE_SEED_BYTES).also(random::nextBytes)

    // ---- parent intents ----------------------------------------------------------------------

    private val settingsSync = RunSettingsSync(babySilence::apply)

    private val parentIntents =
        ParentIntents(
            settingsRepo,
            parentModel,
            alerts,
            clock,
            talkGate,
            currentRun = { run },
        )

    override fun setListen(mode: ListenMode) = parentIntents.setListen(mode)

    override fun requestTestAlert() = parentIntents.requestTestAlert()

    override fun startPause(minutes: Int, undoExtended: Boolean) =
        parentIntents.startPause(minutes, undoExtended)

    override fun changePause(minutes: Int) = parentIntents.changePause(minutes)

    override fun undoPause() = parentIntents.undoPause()

    override fun endPause() = parentIntents.endPause()

    override fun acknowledgeAlarm() = parentIntents.acknowledgeAlarm()

    override fun claimNoise() = parentIntents.claimNoise()

    override fun requestSilenceBaby() = parentIntents.requestSilenceBaby()

    override fun tryReconnectNow() = parentIntents.tryReconnectNow()

    override fun keepTrying() = parentIntents.keepTrying()

    override fun dismissMissedEvents() = parentModel.dismissMissed()

    override fun dismissRestored() = parentModel.dismissRestored()

    override fun acknowledgePeerStopped() = parentIntents.acknowledgePeerStopped()

    override fun setTalk(pressed: Boolean) = parentIntents.setTalk(pressed)

    override fun interruptTalk() = parentIntents.interruptTalk()

    override fun talkPermissionResult(granted: Boolean) =
        parentIntents.talkPermissionResult(granted)

    override fun dismissTalkPermission() = parentIntents.dismissTalkPermission()

    override fun keepBluetooth() = readiness.keepBluetooth().also { refreshReadiness() }

    // Deliberate no-op: what the parent's answer to "Did you hear and feel it?" does is not
    // specified yet. See the docs/backlog.md IDEA entries added by ui-journey-tests task 4.1.
    override fun reportTestResult(heardAndFelt: Boolean) = Unit

    // Deliberate no-op: the first-run coach is not specified yet. See the docs/backlog.md IDEA
    // entries added by ui-journey-tests task 4.1.
    override fun dismissCoach() = Unit

    override fun dismissTalkCoach() = updateSettings { it.copy(talkCoachSeen = true) }

    // ---- baby intents ------------------------------------------------------------------------

    override val alarmTonePlayback: StateFlow<AlarmTonePlayback> by alerts::alarmTonePlayback

    override val flashLit: StateFlow<Boolean> by alerts::flashLit

    override val nightActive: Flow<Boolean> =
        NightClock.active(_settings, clock::wallMs, localOffsetMs)

    override fun previewAlarmTone(id: AlarmToneId) = alerts.previewAlarmTone(id)

    override fun testAlarmTone(id: AlarmToneId) = alerts.testAlarmTone(id)

    override fun stopAlarmTone() = alerts.stopAlarmTone()

    override fun playTalkChimeSample() = chimePreview.play(_settings.value.talkVolumePct)

    override fun talkSettingsOpened() {
        run?.takeIf { it.role == Role.BABY }?.runner?.input(LinkInput.TalkSettingsOpened)
    }

    override fun setKioskLocked(locked: Boolean) = babyModel.setKioskLocked(locked)

    override fun dismissSilenceRestoredNotice() = babyModel.setSilenceRestoredNotice(false)

    // ---- core thread -------------------------------------------------------------------------

    private val recorder = PairingRecorder(pairings, defaultNames, onNamed = ::refreshApp)

    private val runHost =
        object : RunHost {
            override val parentModel: ParentModel
                get() = this@LinkController.parentModel

            override val babyModel: BabyModel
                get() = this@LinkController.babyModel

            override val devSound = devSoundRelay

            override val lastUsed = this@LinkController.lastUsed

            override fun isCurrent(r: Run) = run === r

            override fun endPendingRun(r: Run) {
                val owned =
                    synchronized(this@LinkController) { (run === r).also { if (it) run = null } }
                if (!owned) return
                network.stop()
                lanSession.inviteEnded()
                r.runner.stop()
                parentModel.reset()
                babyModel.reset()
            }

            override fun stopMonitoring() = this@LinkController.stopMonitoring()

            override fun clearResume() = this@LinkController.clearResume()

            override fun publishPairing(state: PairingState) = _pairing.update { state }

            override fun pairingCompleted(slot: ConnectionId) {
                settingsRepo.update { it.copy(monitoringActive = true, pairingId = slot.value) }
                refreshApp()
                foreground.start()
            }

            override fun refreshReadiness() = this@LinkController.refreshReadiness()

            override fun recheckReadinessIfDue(at: ElapsedMs) {
                if (at.value - lastReadinessAt < ReadinessChecker.RECHECK_MS) return
                lastReadinessAt = at.value
                refreshReadiness()
            }

            override fun ownBattery() = readiness.ownBattery()
        }
}
