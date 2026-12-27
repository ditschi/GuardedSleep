package org.guardedsleep.app.link

import androidx.annotation.VisibleForTesting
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
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TurnStore
import org.guardedsleep.app.readiness.DeviceCheckRequest
import org.guardedsleep.app.readiness.DeviceChecker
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
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.TurnSaveResult
import org.guardedsleep.app.ui.model.TurnServerEntry
import uniffi.guardedsleep_core.LinkEvent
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
    /**
     * The name the system gives this phone, or null: offered to the user as a suggestion only. It
     * is never sent; only the user's confirmed setting is (`device-setup` "Name of this device").
     */
    private val systemDeviceName: () -> String? = { null },
    /** The numbered default name of a saved connection, in the app language (`pairing`). */
    private val defaultNames: DefaultNames,
    /** Parent: microphone permission and unlocked device, asked before every `set_talk`. */
    private val talkGate: TalkGate = TalkGate.Open,
    /** Parent: the lock fact asked before an invite request, "Add" and while a code shows. */
    private val inviteGate: InviteGate = InviteGate.Closed,
    /** Parent: opens the microphone for the start-volume measurement; null measures nothing. */
    private val ambientCaptures: AmbientCaptureFactory? = null,
    private val ambientExecutor: (() -> java.util.concurrent.Executor)? = null,
    /** Sees every input handed to a run's core; tests only. */
    private val inputTap: (LinkInput) -> Unit = {},
    /** Sees every event a run's core emits; tests only. */
    private val eventTap: (LinkEvent) -> Unit = {},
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

    override val systemDeviceNameSuggestion: String?
        get() = systemDeviceName()?.trim()?.takeIf { it.isNotEmpty() }

    private val _app = MutableStateFlow(AppState())

    // Declared before `init`, which already publishes the app state.
    private val deviceCheck = DeviceCheckState(clock)
    private val appLock = Any()
    private val adapt = AdaptStartVolume(ambientCaptures, ambientExecutor)

    /** Counts the times the app came to the foreground (the service re-reads the permission). */
    val foregrounds: StateFlow<Int> = adapt.foregrounds

    private val autoStart =
        AutoStart(
            settingsRepo,
            pairings,
            pairingOpen = { _pairing.value != null },
            select = ::selectConnection,
            startMonitoring = ::startMonitoring,
        )

    private val foreground = ForegroundGuard(host, alerts, settingsRepo, ::refreshApp)
    private val lastUsed = LastUsedKeeper(persistIo, clock, localOffsetMs)
    private val ownGates = OwnGateKeeper(persistIo)
    private val babyModel =
        BabyModel(clock) { pairings.list(Role.BABY).associate { it.id to (it.name ?: "") } }
    private val runForgetter = RunForgetter({ run }, clock)
    private val connections = ConnectionBook(settingsRepo, pairings, lastUsed::today, runForgetter)

    private val appStates =
        AppStateFactory(settingsRepo, pairings, connections, talkGate, deviceCheck)
    private val turnSettings = TurnSettings(turnStore, turnIo)
    private val _settings =
        MutableStateFlow(withTurn(settingsRepo.current.settings, turnSettings.credentials))
    private val homeSettings = SmartHomeSettings(smartHome, _settings, pairings, ::refreshReadiness)
    private val _pairing = MutableStateFlow<PairingState?>(null)

    private val pairingFlow =
        PairingFlow(
            settingsRepo,
            pairings,
            connections,
            talkGate,
            lanSession,
            random,
            clock,
            _pairing,
            object : PairingHost {
                override fun stopMonitoring() = this@LinkController.stopMonitoring()

                override fun stopRun(userStop: Boolean) = lifecycle.stop(userStop)

                override fun startRun(spec: RunSpec) = lifecycle.start(spec)

                override fun pendingRun() = run?.pending != null

                override fun inviteUrls() = inviteUrls(_settings.value)

                override fun refreshApp() = this@LinkController.refreshApp()
            },
        )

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
            .also { it.inviteLock = inviteGate::lock }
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
            pairingFlow::cancel,
            ::refreshApp,
            runForgetter::forget,
        )

    private val runSlot = RunSlot()
    private val run: Run?
        get() = runSlot.current

    init {
        connections.startFresh()
        refreshApp()
        babyModel.setSettings(_settings.value.threshold, _settings.value.holdSeconds)
        babySilence.publishInactive()
        babyModel.setSilenceRestoredNotice(silence.restoreLeftover())
        parentModel.showStored(settingsRepo)
        parentModel.onRemovedByManager = {
            // The marker first: a crash after the pairing went still shows the card on restart.
            pairings.removedMarker.set()
            forgetter.removedOnParent(connections.activeId(Role.PARENT))
        }
        if (pairings.removedMarker.isSet()) parentModel.restoreRemoved()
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
        parentModel.showStored(settingsRepo)
        deviceCheck.invalidate()
        refreshApp()
    }

    override fun startConnection(role: Role, id: ConnectionId) {
        if (settingsRepo.current.monitoringActive || !connections.isSaved(role, id)) return
        enterRole(role)
        // An explicit start is this app start's entry into the role: no automatic start after it.
        autoStart.pending = false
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
        // Any touch of the baby's gate controls ends the lines (`parent-adjusts-sensitivity` D9).
        if (after.noiseGateChangedFrom(before)) babyModel.endGateLines()
        if (after.connectionAlarmTone != before.connectionAlarmTone) alerts.alarmToneChanged()
        // The headphones item depends on the output setting: re-check now, not in five minutes.
        if (after.alertOutput != before.alertOutput) refreshReadiness()
        val r = run ?: return
        if (after.onlyLocal != before.onlyLocal) restartForOnlyLocal(r)
        settingsSync.apply(r, before, after)
        adapt.settingChanged(r.takeIf { it.role == Role.PARENT }?.runner, before, after)
    }

    /**
     * The switch changes the mailbox set the core is given, so a running run starts again from the
     * stored pairing (a pairing in progress is cancelled; the screen starts a fresh invite).
     */
    private fun restartForOnlyLocal(r: Run) =
        if (r.pending != null) pairingFlow.cancel()
        else r.store.load()?.let { resumeRun(r.role, r.slot, it, monitoring = r.monitoring) }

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

    override fun setConnectionManager(role: Role, id: ConnectionId, enabled: Boolean) {
        // Only the baby holds the permission; the stored flag first, then the running hub link.
        if (role != Role.BABY || !connections.isSaved(role, id)) return
        if (pairings.setManager(role, id, enabled)) runForgetter.setManager(id, enabled)
        refreshApp()
    }

    override fun resetAllParents() {
        val r = run?.takeIf { it.role == Role.BABY } ?: return
        r.hub?.resetAllParents(ElapsedMs(clock.elapsedMs()))
        // The stored values go with the flags the core cleared; the lines and chips end.
        r.allLinks.forEach(ownGates::cleared)
        babyModel.clearParentGates()
    }

    override fun requestNoiseGate(threshold: Double?, holdMs: Long?, windowMs: Long?) =
        gateControl.request(threshold, holdMs, windowMs)

    override fun undoNoiseGate() = gateControl.undo()

    override fun gateWarning(threshold: Double, holdMs: Long) =
        SensitivityView.warning(threshold, holdMs)

    /** Test seam, see [GateControlRouting.tellForTest]. */
    // The harness module cannot see `internal`; this is a seam for it only.
    @VisibleForTesting
    fun tellGateControlForTest(allowed: Boolean) = gateControl.tellForTest(allowed)

    override fun forgetConnection(role: Role, id: ConnectionId) {
        // Like select and rename: a connection the user no longer has is ignored.
        if (connections.isSaved(role, id)) forgetter.connection(role, id)
    }

    override fun forgetAll() = forgetter.all()

    /**
     * MainActivity start/resume: resume a monitoring flag that outlived the process and re-check
     * readiness.
     */
    fun onForeground() {
        adapt.onForeground()
        if (!autoStart.startOnce() && shouldResumeHost()) foreground.start()
        refreshReadiness()
    }

    /** A monitoring flag that outlived the process (or a lost service) with a pairing to resume. */
    private fun shouldResumeHost() =
        settingsRepo.current.monitoringActive &&
            (run == null || foreground.lost) &&
            connections.activeStoreOrNull()?.exists() == true

    fun refreshReadiness() {
        if (settingsRepo.current.role == Role.PARENT)
            parentModel.setReadiness(readiness.check(), readiness.ownBatteryPct())
    }

    /** The alert output changed (`OutputWatcher`); the monitor names it. */
    fun onOutputChanged(output: OutputUi) {
        parentModel.setOutput(output)
        val r = run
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
        connections.syncDefaultRole()
        babyModel.refreshParentGates()
        synchronized(appLock) { _app.value = appStates.build(autoStart.started, foreground.lost) }
        homeSettings.refreshAvailability()
    }

    // ---- pairing -----------------------------------------------------------------------------

    override fun startPairing() = pairingFlow.start()

    override fun refreshPairingCode() = pairingFlow.start()

    override fun cancelPairing() {
        pairingFlow.cancel()
        connections.leaveEmptyRole()
        refreshApp()
    }

    override fun submitPairingCode(payload: String) = pairingFlow.submit(payload)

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
        autoStart.started = false
        val ended = settingsRepo.current.role?.let { it to connections.activeId(it) }
        settingsRepo.update { it.copy(monitoringActive = false, pairingId = null) }
        lanSession.monitoringStopped(run)
        lifecycle.stop(userStop = true)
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

    /** OK on the "removed" card: the run ends, then the card and its notification. */
    override fun acknowledgeRemoved() =
        stopMonitoring().also {
            pairings.removedMarker.clear()
            parentModel.acknowledgeRemoved()
        }

    override fun letAnotherParentJoin() = parentIntents.letAnotherParentJoin()

    override fun requestManagePlaces() = parentIntents.requestManagePlaces()

    override fun requestInvite() = parentIntents.requestInvite()

    override fun cancelInvite() = parentIntents.cancelInvite()

    override fun confirmInvite(accept: Boolean) = parentIntents.confirmInvite(accept)

    // `baby-unit-invite`: the core decides; `BabyInviteControl` forwards the taps.
    private val babyInvite = BabyInviteControl({ run }, babyModel, clock)

    override fun addParentDevice() = babyInvite.add()

    override fun answerBabyInvite(accept: Boolean) = babyInvite.answer(accept)

    override fun cancelBabyInvite() = babyInvite.cancel()

    override fun babyInviteInFront(front: Boolean) = babyInvite.inFront(front)

    override fun removeParentDevice(id: Long) = parentIntents.removeParentDevice(id)

    override fun acknowledgeRemovalNotice() =
        parentIntents.acknowledgeRemovalNotice().also { babyModel.acknowledgeRemovalNotice() }

    private fun resumeRun(
        role: Role,
        slot: ConnectionId,
        stored: StoredPairing,
        monitoring: Boolean = true,
        resuming: Boolean = false,
    ) =
        RunSpec.stored(role, slot, stored, clock.elapsedMs()).resumingFrom(stored, resuming).let {
            lifecycle.start(if (monitoring) it else it.withoutMonitoring())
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

    private val runnerAssembly by lazy {
        RunnerAssembly(
            RunnerDeps(
                { if (it == Role.BABY) lan.babySignaling(signaling) else signaling },
                clock,
                random,
                inputTap,
                newExecutor,
                adapt,
                outputs,
                network::networkType,
                eventTap,
            ),
            connectedFlag,
            runHost,
            recorder,
            babySilence,
            RunSetup(
                pairings,
                mediaFactory,
                turnSettings,
                runSlot::nextId,
                { random.newCoreSeed() },
                inviteMaker,
            ),
        )
    }

    private val inviteMaker =
        HubInviteMaker(
            InviteMakerParts(
                _settings,
                connections,
                pairings,
                lanSession,
                random,
                clock,
                deviceName,
                runSlot,
            )
        )

    // ---- parent intents ----------------------------------------------------------------------

    private val settingsSync = RunSettingsSync(babySilence::apply)

    private val parentIntents =
        ParentIntents(
            settingsRepo,
            parentModel,
            alerts,
            clock,
            talkGate,
            inviteGate,
            currentRun = { run },
        )

    private val gateControl = GateControlRouting(parentModel, parentIntents, clock)

    private val lifecycle: RunLifecycle =
        RunLifecycle(
            RunParts(
                runSlot,
                { runnerAssembly },
                network,
                lanSession,
                pairings,
                clock,
                _settings,
                deviceName,
                random,
            ),
            RunSurfaces(
                parentModel,
                babyModel,
                babySilence,
                alerts,
                outputs,
                foreground,
                deviceCheck,
                autoStart,
                devSoundRelay,
                parentIntents,
                adapt,
                settingsSync,
                ::refreshReadiness,
            ),
        )

    override fun setListen(mode: ListenMode) = parentIntents.setListen(mode)

    override fun extendListen() = parentIntents.extendListen()

    override fun requestTestAlert() = parentIntents.requestTestAlert()

    override fun startPause() = parentIntents.startPause()

    override fun extendPause() = parentIntents.extendPause()

    override fun endPause() = parentIntents.endPause()

    override fun acknowledgeAlarm() = parentIntents.acknowledgeAlarm()

    override fun goToTheChild() = parentIntents.goToTheChild()

    override fun stayWithTheChild() = parentIntents.stayWithTheChild()

    override fun confirmStillWithTheChild() = parentIntents.confirmStillWithTheChild()

    override fun leaveTheChild() = parentIntents.leaveTheChild()

    override fun alertsOn() = parentIntents.alertsOn()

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

    /**
     * Hands [input] to the running parent link's core: the manage screen's two calls, and the way a
     * test acts as the manager.
     */
    internal fun manageInput(input: LinkInput) = parentIntents.manageInput(input)

    override fun talkSettingsOpened() {
        run?.takeIf { it.role == Role.BABY }?.runner?.input(LinkInput.TalkSettingsOpened)
    }

    // Locked means nobody is at the cot to answer: the baby unit's own invite ends.
    override fun setKioskLocked(locked: Boolean) =
        babyModel.setKioskLocked(locked).also { if (locked) babyInvite.cancel() }

    override fun dismissSilenceRestoredNotice() = babyModel.setSilenceRestoredNotice(false)

    override fun dismissQuietSend() = babyModel.dismissQuietSend()

    // ---- core thread -------------------------------------------------------------------------

    private val recorder =
        PairingRecorder(pairings, defaultNames, onNamed = ::refreshApp, wallMs = clock::wallMs)

    private val runHost =
        ControllerRunHost(
            RunHostParts(
                runSlot,
                network,
                lanSession,
                parentModel,
                babyModel,
                devSoundRelay,
                lastUsed,
                ownGates,
                forgetter,
                settingsRepo,
                foreground,
                readiness,
                _pairing,
                clock,
            ),
            object : HostCallbacks {
                override fun stopMonitoring() = this@LinkController.stopMonitoring()

                override fun clearResume() = this@LinkController.clearResume()

                override fun refreshApp() = this@LinkController.refreshApp()

                override fun refreshReadiness() = this@LinkController.refreshReadiness()
            },
        )
}
