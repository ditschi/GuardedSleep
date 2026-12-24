package org.guardedsleep.app.ui

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import kotlinx.coroutines.flow.map
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.pairing.TurnServerInput
import org.guardedsleep.app.ui.model.AlarmToneId
import org.guardedsleep.app.ui.model.AlarmTonePlayback
import org.guardedsleep.app.ui.model.AlertPresetUi
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.DevSettings
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.LocalInstant
import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.NightSchedule
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.PairingState
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PauseUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SmartHomeSaveResult
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.SmartHomeTestOutcome
import org.guardedsleep.app.ui.model.TurnSaveResult
import org.guardedsleep.app.ui.model.TurnServerEntry
import org.guardedsleep.app.ui.model.connectionCap

/**
 * Test double: plain state flows plus a call log. Listen and kiosk changes are applied to state
 * like the real controller would.
 */
class FakeAppController(
    app: AppState =
        AppState(role = Role.PARENT, onboardingDone = true, paired = true, peerName = null),
    settings: SettingsState = SettingsState(),
    parent: ParentMonitorState = ParentMonitorState(),
    baby: BabyMonitorState = BabyMonitorState(),
    pairing: PairingState? = null,
    override val devSettings: DevSettings? = null,
    override val systemDeviceNameSuggestion: String? = null,
) : AppController {
    val appFlow = MutableStateFlow(app)
    val settingsFlow = MutableStateFlow(settings)
    val parentFlow = MutableStateFlow(parent)
    val babyFlow = MutableStateFlow(baby)
    val pairingFlow = MutableStateFlow(pairing)
    val calls = mutableListOf<String>()

    override val app: StateFlow<AppState>
        get() = appFlow

    override val settings: StateFlow<SettingsState>
        get() = settingsFlow

    override val parent: StateFlow<ParentMonitorState>
        get() = parentFlow

    override val baby: StateFlow<BabyMonitorState>
        get() = babyFlow

    override val pairing: StateFlow<PairingState?>
        get() = pairingFlow

    override fun alertPreset(preset: AlertPresetUi): AlertSettingUi =
        when (preset) {
            AlertPresetUi.SOUND_AND_VIBRATION -> AlertSettingUi.SOUND_AND_VIBRATION
            AlertPresetUi.VIBRATE_FIRST ->
                AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(true, 60_000))
            AlertPresetUi.SCREEN_AND_SOUND ->
                AlertSettingUi(ChannelPlanUi(false, 0), ChannelPlanUi(true, 0))
            AlertPresetUi.VIBRATE_ONLY ->
                AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(false, 0))
            AlertPresetUi.SCREEN_ONLY ->
                AlertSettingUi(ChannelPlanUi(false, 0), ChannelPlanUi(false, 0))
        }

    override fun alertDelaysMs(): List<Long> = listOf(0, 30_000, 60_000)

    // The core's rule, for the double: at least one channel that is on starts Now.
    override fun customAlertSetting(vibration: ChannelPlanUi, sound: ChannelPlanUi) =
        AlertSettingUi(vibration, sound).takeIf {
            (vibration.on && vibration.delayMs == 0L) || (sound.on && sound.delayMs == 0L)
        }

    // The core's rule, for the double: a setting without sound is risky.
    override fun alertSettingRisky(setting: AlertSettingUi): Boolean = !setting.sound.on

    override fun switchSessionAlertSetting(setting: AlertSettingUi) {
        calls += "switchSessionAlertSetting:$setting"
        parentFlow.value = parentFlow.value.copy(alertSetting = setting)
    }

    override fun requestNoiseGate(threshold: Double?, holdMs: Long?, windowMs: Long?) {
        calls += "requestNoiseGate:$threshold:$holdMs:$windowMs"
    }

    override fun resetAllParents() {
        calls += "resetAllParents"
    }

    override fun dismissRiskyChip() {
        calls += "dismissRiskyChip"
        parentFlow.value = parentFlow.value.copy(riskyChipDismissed = true)
    }

    override fun chooseRole(role: Role) {
        calls += "chooseRole:$role"
        appFlow.value = appFlow.value.copy(role = role, lastRole = role)
    }

    override fun startConnection(role: Role, id: ConnectionId) {
        calls += "startConnection:$role:$id"
        appFlow.value = appFlow.value.copy(role = role, lastRole = role, monitoring = true)
    }

    override fun setUpNewDevices(role: Role) {
        calls += "setUpNewDevices:$role"
        appFlow.value = appFlow.value.copy(role = role, lastRole = role)
        // The parent opens the scan screen (not at the cap), as the platform does.
        if (role == Role.PARENT && appFlow.value.hasRoomFor(Role.PARENT))
            pairingFlow.value = PairingState(PairingPhase.SCANNING)
    }

    override fun setDefaultRole(role: Role?) {
        calls += "setDefaultRole:$role"
        appFlow.value = appFlow.value.copy(defaultRole = role)
    }

    override fun runDeviceCheck(force: Boolean) {
        calls += "runDeviceCheck"
    }

    override fun completeOnboarding() {
        calls += "completeOnboarding"
        appFlow.value = appFlow.value.copy(onboardingDone = true)
    }

    override fun completePermissionsIntro() {
        calls += "completePermissionsIntro"
        appFlow.value = appFlow.value.copy(onboardingDone = true, permissionsIntroDone = true)
    }

    override fun startPairing() {
        calls += "startPairing"
        // The parent opens the scan screen (not at the cap), as the platform does.
        if (appFlow.value.role == Role.PARENT && appFlow.value.hasRoomFor(Role.PARENT))
            pairingFlow.value = PairingState(PairingPhase.SCANNING)
    }

    override fun cancelPairing() {
        calls += "cancelPairing"
        pairingFlow.value = null
    }

    override fun submitPairingCode(payload: String) {
        calls += "submitPairingCode"
    }

    override fun refreshPairingCode() {
        calls += "refreshPairingCode"
    }

    override fun startMonitoring() {
        calls += "startMonitoring"
        appFlow.value = appFlow.value.copy(monitoring = true)
    }

    override fun stopMonitoring() {
        calls += "stopMonitoring"
        appFlow.value = appFlow.value.copy(monitoring = false)
    }

    override fun selectConnection(id: ConnectionId) {
        calls += "selectConnection:$id"
        appFlow.value =
            appFlow.value.copy(
                connections = appFlow.value.connections.map { it.copy(selected = it.id == id) }
            )
    }

    /**
     * Applies [f] to the saved connections of [role] (and to `connections` when it is the view).
     */
    private fun editConnections(role: Role, f: (List<ConnectionUi>) -> List<ConnectionUi>) {
        val app = appFlow.value
        appFlow.value =
            when (role) {
                Role.PARENT -> app.copy(parentConnections = f(app.parentConnections))
                Role.BABY -> app.copy(babyConnections = f(app.babyConnections))
            }.let { if (it.viewRole == role) it.copy(connections = f(it.connections)) else it }
    }

    override fun setConnectionManager(role: Role, id: ConnectionId, enabled: Boolean) {
        calls += "setConnectionManager:$role:$id:$enabled"
        editConnections(role) { list ->
            list.map { if (it.id == id) it.copy(manager = enabled) else it }
        }
    }

    override fun renameConnection(role: Role, id: ConnectionId, name: String): Boolean {
        calls += "renameConnection:$role:$id"
        val ok =
            name.trim().codePointCount(0, name.trim().length) in 1..ConnectionUi.MAX_NAME_LENGTH
        if (ok) {
            editConnections(role) { list ->
                list.map { if (it.id == id) it.copy(name = name.trim()) else it }
            }
        }
        return ok
    }

    override fun setDefaultConnection(role: Role, id: ConnectionId) {
        calls += "setDefaultConnection:$role:$id"
        editConnections(role) { list -> list.map { it.copy(isDefault = it.id == id) } }
    }

    override fun chooseAnotherConnection() {
        calls += "chooseAnotherConnection"
        appFlow.value = appFlow.value.copy(monitoring = false, autoStarted = false)
    }

    override fun clearDefaultConnection(role: Role) {
        calls += "clearDefaultConnection:$role"
        editConnections(role) { list -> list.map { it.copy(isDefault = false) } }
    }

    /** When true the fake refuses to forget (the connection is in use), as the controller does. */
    var refuseForget = false

    override fun forgetConnection(role: Role, id: ConnectionId) {
        calls += "forgetConnection:$role:$id"
        if (refuseForget) return
        editConnections(role) { list -> list.filter { it.id != id } }
    }

    /** What [forgetAll] answers (false: not every connection could be forgotten). */
    var forgetAllResult = true

    override fun forgetAll(): Boolean {
        calls += "forgetAll"
        if (forgetAllResult) {
            appFlow.value =
                appFlow.value.copy(
                    connections = emptyList(),
                    parentConnections = emptyList(),
                    babyConnections = emptyList(),
                )
        }
        return forgetAllResult
    }

    override fun updateSettings(transform: (SettingsState) -> SettingsState) {
        calls += "updateSettings"
        settingsFlow.value = transform(settingsFlow.value)
    }

    override fun setTurnServer(entry: TurnServerEntry): TurnSaveResult {
        val (url, username, password) = entry
        // Never record the password.
        calls += "setTurnServer:$url:$username:${password.isNotEmpty()}"
        val cur = settingsFlow.value
        // The fake keeps no password; a placeholder stands in for a saved one.
        val saved =
            cur.turnUrl?.let {
                TurnCredentials(
                    it,
                    cur.turnUsername.orEmpty(),
                    if (cur.turnPasswordSaved) "kept" else "",
                )
            }
        return when (val r = TurnServerInput.resolve(saved, url, username, password)) {
            TurnServerInput.Resolution.Cleared -> {
                clearTurnServer()
                TurnSaveResult.CLEARED
            }
            is TurnServerInput.Resolution.Invalid ->
                if (r.reason == TurnServerInput.Result.InvalidAddress) {
                    TurnSaveResult.INVALID_ADDRESS
                } else {
                    TurnSaveResult.INVALID_CREDENTIALS
                }
            is TurnServerInput.Resolution.Saved -> {
                settingsFlow.value =
                    cur.copy(
                        turnUrl = r.turn.url,
                        turnUsername = r.turn.username.ifEmpty { null },
                        turnPasswordSaved = r.turn.credential.isNotEmpty(),
                    )
                TurnSaveResult.SAVED
            }
        }
    }

    override fun clearTurnServer() {
        calls += "clearTurnServer"
        settingsFlow.value =
            settingsFlow.value.copy(turnUrl = null, turnUsername = null, turnPasswordSaved = false)
    }

    /** A host the fake asks to confirm before it saves (null: every destination is local). */
    var warnHost: String? = null

    /** What "Send test event" answers. */
    var smartHomeTests: List<SmartHomeTestOutcome> = emptyList()

    override suspend fun saveWebhookOutput(
        url: String,
        confirmedHost: String?,
    ): SmartHomeSaveResult {
        calls += "saveWebhookOutput:$url:$confirmedHost"
        return savedUnlessWarned(confirmedHost) {
            it.copy(smartHome = it.smartHome.copy(webhookUrl = url))
        }
    }

    override suspend fun saveMqttOutput(
        entry: MqttEntry,
        confirmedHost: String?,
    ): SmartHomeSaveResult {
        // Never record the password.
        calls += "saveMqttOutput:${entry.host}:${entry.port}:${entry.tls}:$confirmedHost"
        return savedUnlessWarned(confirmedHost) {
            it.copy(
                smartHome =
                    it.smartHome.copy(
                        mqtt = entry.copy(password = ""),
                        mqttPasswordSaved = entry.password.isNotEmpty(),
                    )
            )
        }
    }

    private fun savedUnlessWarned(
        confirmedHost: String?,
        save: (SettingsState) -> SettingsState,
    ): SmartHomeSaveResult {
        val warn = warnHost
        if (warn != null && confirmedHost != warn) return SmartHomeSaveResult.NeedsWarning(warn)
        settingsFlow.value = save(settingsFlow.value)
        return SmartHomeSaveResult.Saved
    }

    override fun clearSmartHomeOutput(target: SmartHomeTarget) {
        calls += "clearSmartHomeOutput:$target"
        val home = settingsFlow.value.smartHome
        settingsFlow.value =
            settingsFlow.value.copy(
                smartHome =
                    when (target) {
                        SmartHomeTarget.WEBHOOK -> home.copy(webhookUrl = null)
                        SmartHomeTarget.MQTT -> home.copy(mqtt = null, mqttPasswordSaved = false)
                    }
            )
    }

    override suspend fun sendSmartHomeTestEvent(): List<SmartHomeTestOutcome> {
        calls += "sendSmartHomeTestEvent"
        return smartHomeTests
    }

    override fun trustSmartHomeCertificate(target: SmartHomeTarget, fingerprint: String) {
        calls += "trustSmartHomeCertificate:$target:$fingerprint"
    }

    override fun extendListen() {
        calls += "extendListen"
    }

    override fun setListen(mode: ListenMode) {
        calls += "setListen:$mode"
        parentFlow.value = parentFlow.value.copy(listen = mode)
    }

    override fun requestTestAlert() {
        calls += "requestTestAlert"
    }

    override fun startPause() {
        calls += "startPause"
        parentFlow.value = parentFlow.value.copy(pause = PauseUi(untilWallMs = WALL + 10 * 60_000L))
    }

    override fun extendPause() {
        calls += "extendPause"
        val old = parentFlow.value.pause ?: return
        parentFlow.value =
            parentFlow.value.copy(pause = old.copy(untilWallMs = old.untilWallMs + 10 * 60_000L))
    }

    override fun endPause() {
        calls += "endPause"
        parentFlow.value = parentFlow.value.copy(pause = null)
    }

    override fun acknowledgeAlarm() {
        calls += "acknowledgeAlarm"
    }

    override fun goToTheChild() {
        calls += "goToTheChild"
    }

    override fun stayWithTheChild() {
        calls += "stayWithTheChild"
    }

    override fun confirmStillWithTheChild() {
        calls += "confirmStillWithTheChild"
    }

    override fun leaveTheChild() {
        calls += "leaveTheChild"
    }

    override fun alertsOn() {
        calls += "alertsOn"
    }

    override fun requestSilenceBaby() {
        calls += "requestSilenceBaby"
    }

    override fun tryReconnectNow() {
        calls += "tryReconnectNow"
    }

    override fun keepTrying() {
        calls += "keepTrying"
    }

    override fun dismissMissedEvents() {
        calls += "dismissMissedEvents"
    }

    override fun dismissRestored() {
        calls += "dismissRestored"
        parentFlow.value = parentFlow.value.copy(restoredAfterMs = null, missed = null)
    }

    override fun acknowledgePeerStopped() {
        calls += "acknowledgePeerStopped"
    }

    override fun acknowledgeRemoved() {
        calls += "acknowledgeRemoved"
        parentFlow.value = parentFlow.value.copy(removed = false)
        appFlow.value = appFlow.value.copy(monitoring = false)
    }

    override fun requestManagePlaces() {
        calls += "requestManagePlaces"
    }

    override fun undoNoiseGate() {
        calls += "undoNoiseGate"
    }

    override fun gateWarning(
        threshold: Double,
        holdMs: Long,
    ): org.guardedsleep.app.ui.model.GateWarningUi =
        org.guardedsleep.app.ui.model.GateWarningUi.NONE

    override fun requestInvite() {
        calls += "requestInvite"
    }

    override fun cancelInvite() {
        calls += "cancelInvite"
    }

    override fun addParentDevice() {
        calls += "addParentDevice"
    }

    override fun answerBabyInvite(accept: Boolean) {
        calls += "answerBabyInvite $accept"
    }

    override fun cancelBabyInvite() {
        calls += "cancelBabyInvite"
    }

    override fun babyInviteInFront(front: Boolean) {
        calls += "babyInviteInFront $front"
    }

    override fun confirmInvite(accept: Boolean) {
        calls += "confirmInvite $accept"
    }

    override fun removeParentDevice(id: Long) {
        calls += "removeParentDevice $id"
    }

    override fun acknowledgeRemovalNotice() {
        calls += "acknowledgeRemovalNotice"
        parentFlow.value = parentFlow.value.copy(removalNotice = null)
        babyFlow.value = babyFlow.value.copy(removalNotice = null)
    }

    override fun acknowledgePlacesFull() {
        calls += "acknowledgePlacesFull"
        parentFlow.value = parentFlow.value.copy(placesFull = false)
        appFlow.value = appFlow.value.copy(monitoring = false)
    }

    override fun letAnotherParentJoin() {
        calls += "letAnotherParentJoin"
    }

    override fun setKioskLocked(locked: Boolean) {
        calls += "setKioskLocked:$locked"
        babyFlow.value = babyFlow.value.copy(kioskLocked = locked)
    }

    override fun dismissSilenceRestoredNotice() {
        calls += "dismissSilenceRestoredNotice"
    }

    override fun dismissQuietSend() {
        calls += "dismissQuietSend"
        babyFlow.value = babyFlow.value.copy(quietSendMegabytes = null)
    }

    override fun reportTestResult(heardAndFelt: Boolean) {
        calls += "reportTestResult:$heardAndFelt"
    }

    override fun keepBluetooth() {
        calls += "keepBluetooth"
    }

    override fun setTalk(pressed: Boolean) {
        calls += "setTalk:$pressed"
    }

    override fun interruptTalk() {
        calls += "interruptTalk"
    }

    override fun talkPermissionResult(granted: Boolean) {
        calls += "talkPermissionResult:$granted"
    }

    override fun dismissTalkPermission() {
        calls += "dismissTalkPermission"
    }

    override fun dismissTalkCoach() {
        calls += "dismissTalkCoach"
    }

    override fun playTalkChimeSample() {
        calls += "playTalkChimeSample"
    }

    override fun talkSettingsOpened() {
        calls += "talkSettingsOpened"
    }

    /**
     * The wall clock the fake resolves night mode against (the shared test clock, UTC; the real
     * window logic runs).
     */
    var nightNowWallMs: Long = WALL

    override val nightActive: Flow<Boolean>
        get() = settingsFlow.map { NightSchedule.isActive(it, LocalInstant(nightNowWallMs, 0L)) }

    val playbackFlow = MutableStateFlow<AlarmTonePlayback>(AlarmTonePlayback.Idle)

    val flashFlow = MutableStateFlow(false)

    override val flashLit: StateFlow<Boolean>
        get() = flashFlow

    override val alarmTonePlayback: StateFlow<AlarmTonePlayback>
        get() = playbackFlow

    override fun setAdaptStartVolume(enabled: Boolean) {
        updateSettings { it.copy(adaptStartVolume = enabled) }
    }

    override fun closeTestSheet() {}

    override fun previewAlarmTone(id: AlarmToneId) {
        calls += "previewAlarmTone:$id"
        playbackFlow.value = AlarmTonePlayback.Preview(id)
    }

    override fun testAlarmTone(id: AlarmToneId) {
        calls += "testAlarmTone:$id"
        playbackFlow.value = AlarmTonePlayback.Test(id)
    }

    override fun stopAlarmTone() {
        calls += "stopAlarmTone"
        playbackFlow.value = AlarmTonePlayback.Idle
    }
}

private fun AppState.hasRoomFor(role: Role): Boolean =
    connectionsOf(role).size < connectionCap(role)
