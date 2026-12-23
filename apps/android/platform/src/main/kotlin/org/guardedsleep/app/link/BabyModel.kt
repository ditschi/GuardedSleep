package org.guardedsleep.app.link

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.pairing.StoredOwnGate
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ConnectedNames
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.GateValuesUi
import org.guardedsleep.app.ui.model.LastTalkUi
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.ParentChipUi
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.guardedsleep.app.ui.model.ParentGateUi
import uniffi.guardedsleep_core.GateSource
import uniffi.guardedsleep_core.GateWarning
import uniffi.guardedsleep_core.HubEvent
import uniffi.guardedsleep_core.HubLinkState
import uniffi.guardedsleep_core.HubStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.gateWarning

/** Maps the core's status onto [BabyMonitorState]. The baby never alerts, so there is no sink. */
class BabyModel(
    private val clock: Clock,
    /** The saved parent pairings by id with their names; a parent that is gone shows nothing. */
    private val savedParents: () -> Map<ConnectionId, String> = { emptyMap() },
) {
    private val _state = MutableStateFlow(BabyMonitorState())
    val state: StateFlow<BabyMonitorState> = _state

    private var last: LinkStatus? = null

    /** Trusted seats of the baby hub; null for a run of one link (the run's own status rules). */
    private var trustedSeats: Int? = null
    private var micLevel = 0f
    private var zeroSince: ElapsedMs? = null
    private var hints: Set<LinkHint> = emptySet()
    private val notes = LinkNotes()
    private var parentName: String? = null

    /** The pairings of the connected parent devices, in the order they connected in this run. */
    private var connectedOrder: List<ConnectionId> = emptyList()
    private var security = false
    private var firstContact: ElapsedMs? = null

    /**
     * Removals a manager made in this run; the kiosk notice counts them (`parent-manager-role`).
     */
    private var manageChanges = 0

    /** The parents with their own gate values, in the order they first changed them. */
    private val gates = LinkedHashMap<ConnectionId, ParentGateEntry>()

    @Synchronized
    fun reset(keepNotice: Boolean = true) {
        last = null
        trustedSeats = null
        micLevel = 0f
        zeroSince = null
        hints = emptySet()
        notes.reset()
        parentName = null
        connectedOrder = emptyList()
        security = false
        firstContact = null
        manageChanges = 0
        gates.clear()
        _state.value =
            BabyMonitorState(
                threshold = _state.value.threshold,
                holdSeconds = _state.value.holdSeconds,
                dndAccess = _state.value.dndAccess,
                kioskLocked = false,
                silenceRestoredNotice = keepNotice && _state.value.silenceRestoredNotice,
                // "Last talk" is local to the baby device and outlives a link, not the process.
                lastTalk = _state.value.lastTalk,
            )
    }

    @Synchronized
    fun onStatus(status: LinkStatus, now: ElapsedMs) {
        last = status
        publish()
    }

    @Synchronized
    fun onEvent(event: LinkEvent, now: ElapsedMs) {
        // Only the parent's heartbeat proves the parent is there; nothing else on the baby does.
        when (event) {
            is LinkEvent.NoiseGateChanged -> onNoiseGateChanged(event)
            // The parent's listen intent (and its reset when the link is lost) reaches the baby as
            // this event; the screen shows it only when someone wakes the display.
            is LinkEvent.ListenChanged ->
                _state.value = _state.value.copy(parentListening = event.enabled)
            is LinkEvent.ParentConnected -> onParentConnected(event, now)
            is LinkEvent.TalkActive -> onTalkActive(event)
            is LinkEvent.SecurityWarning -> {
                security = true
                publish()
            }
            is LinkEvent.Hint -> onHint(event)
            is LinkEvent.QuietSendLeak ->
                _state.value = _state.value.copy(quietSendMegabytes = event.mbPerNight.toInt())
            is LinkEvent.Failed -> {
                notes.onEvent(event)
                publish()
            }
            else -> Unit
        }
    }

    /** A parent's own-link request (`source` parent) leaves the baby's own settings alone. */
    private fun onNoiseGateChanged(event: LinkEvent.NoiseGateChanged) {
        if (event.source == GateSource.LOCAL) {
            setSettings(event.threshold.toFloat(), (event.holdMs / 1000u).toInt())
        }
    }

    /**
     * The parent of [id] runs on its own [gate] values. The line shows the step from what that link
     * ran before (the baby's default for a first change) until a control of the baby is touched.
     */
    @Synchronized
    fun onParentGate(id: ConnectionId, gate: StoredOwnGate) {
        val s = _state.value
        val before = gates[id]?.values ?: GateValuesUi(s.threshold, s.holdSeconds)
        putGate(id, gate) { now -> before to now }
    }

    /** A stored gate came back after a start: the chip shows, no line. */
    @Synchronized
    fun onParentGateRestored(id: ConnectionId, gate: StoredOwnGate) {
        putGate(id, gate) { null }
    }

    private fun putGate(
        id: ConnectionId,
        gate: StoredOwnGate,
        line: (GateValuesUi) -> Pair<GateValuesUi, GateValuesUi>?,
    ) {
        val now = GateValuesUi.of(gate.threshold, gate.holdMs, gate.windowMs)
        val risky = gateWarning(gate.threshold, gate.holdMs.toULong()) != GateWarning.NONE
        gates[id] = ParentGateEntry(now, line(now), risky)
        publishGates()
    }

    /** A control of the baby was touched: every line ends, the chips stay. */
    @Synchronized
    fun endGateLines() {
        if (gates.values.none { it.line != null }) return
        gates.replaceAll { _, e -> e.copy(line = null) }
        publishGates()
    }

    /** "Reset all parents": every link follows the default again, no chip is left. */
    @Synchronized
    fun clearParentGates() {
        gates.clear()
        publishGates()
    }

    /** Shows what the saved parents allow: a forgotten parent's entry goes for good. */
    @Synchronized
    fun refreshParentGates() {
        val saved = savedParents()
        if (gates.keys.retainAll(saved.keys)) publishGates()
        publishConnectedNames()
    }

    /** The names are the baby unit's saved ones (the list's source), so a rename shows at once. */
    private fun publishConnectedNames() {
        val saved = savedParents()
        val names = ConnectedNames(connectedOrder.map { saved[it].orEmpty() })
        if (_state.value.connectedNames != names) {
            _state.value = _state.value.copy(connectedNames = names)
        }
    }

    private fun publishGates() {
        val saved = savedParents()
        val list = gates.mapNotNull { (id, e) ->
            saved[id]?.let { ParentGateUi(id, it, e.values, e.line, ownSetting = true, e.risky) }
        }
        _state.value = _state.value.copy(parentGates = list, thresholdIsDefault = list.isNotEmpty())
    }

    /** A manager removed a parent device: the kiosk shows how many changes were made tonight. */
    @Synchronized
    fun onManageChange() {
        manageChanges += 1
        _state.value = _state.value.copy(removalNotice = manageChanges)
    }

    /** The baby unit's own invite moved on (`baby-unit-invite`); the core decides every step. */
    @Synchronized
    fun onLocalInvite(event: HubEvent) {
        _state.value = _state.value.copy(invite = LocalInviteView.after(event, clock.elapsedMs()))
    }

    /** The screen dismissed the baby unit's invite (or its refusal). */
    @Synchronized
    fun clearInvite() {
        _state.value = _state.value.copy(invite = null)
    }

    /** OK on the kiosk notice; it returns with the next change. */
    @Synchronized
    fun acknowledgeRemovalNotice() {
        _state.value = _state.value.copy(removalNotice = null)
    }

    /** The user closed the quiet-send notice; it returns only if the core reports a leak again. */
    @Synchronized
    fun dismissQuietSend() {
        _state.value = _state.value.copy(quietSendMegabytes = null)
    }

    /**
     * The hub's trusted seats (`baby-hub-five-parents` design section 6). They decide "connected":
     * the status of one run, which may be a forgotten or a recovering link, never undoes them. The
     * count is out of the 2 places, not the saved parents, and shows while two or more exist.
     */
    @Synchronized
    fun onParentDevices(status: HubStatus, slotOf: (Int) -> ConnectionId? = { null }) {
        trustedSeats = status.connected.toInt()
        val now =
            status.links
                .filter { it.state == HubLinkState.CONNECTED }
                .mapNotNull { slotOf(it.link.toInt()) }
        connectedOrder = connectedOrder.filter { it in now } + now.filter { it !in connectedOrder }
        publishConnectedNames()
        val devices =
            if (status.total >= 2u) ParentDevicesUi(status.connected.toInt(), PLACES) else null
        _state.value = _state.value.copy(parentDevices = devices)
        publish()
    }

    private fun onParentConnected(event: LinkEvent.ParentConnected, now: ElapsedMs) {
        parentName = event.name
        // The parent's first verified heartbeat starts the kiosk's set-up confirmation.
        if (firstContact == null) firstContact = now
        publish()
    }

    private fun onTalkActive(event: LinkEvent.TalkActive) {
        val talk = _state.value
        if (event.active) {
            _state.value = talk.copy(parentTalking = true)
            return
        }
        _state.value =
            talk.copy(
                parentTalking = false,
                lastTalk =
                    LastTalkUi(
                        parentName.orEmpty(),
                        // The talk's start, like the web client.
                        clock.wallMs() - event.durationMs.toLong(),
                        event.durationMs.toLong(),
                    ),
            )
    }

    private fun onHint(event: LinkEvent.Hint) {
        LinkMapping.linkHint(event.key)?.let { hint ->
            hints = if (event.active) hints + hint else hints - hint
        }
        publish()
    }

    @Synchronized
    fun onMicLevel(rms: Double, now: ElapsedMs) {
        micLevel = rms.coerceIn(0.0, 1.0).toFloat()
        if (rms == 0.0) zeroSince = zeroSince ?: now else zeroSince = null
        publish(now)
    }

    /** The platform's reading of this device's own battery; `plugged` is `EXTRA_PLUGGED != 0`. */
    @Synchronized
    fun onOwnBattery(battery: OwnBattery) {
        val (pct, plugged) = battery
        val s = _state.value
        _state.value =
            s.copy(
                ownBatteryPct = pct.coerceIn(0, 100),
                ownPlugged = plugged,
                chargerSeen = s.chargerSeen || plugged,
            )
    }

    @Synchronized
    fun setSettings(threshold: Float, holdSeconds: Int) {
        _state.value = _state.value.copy(threshold = threshold, holdSeconds = holdSeconds)
    }

    @Synchronized
    fun setSilence(applied: Boolean?, dndAccess: Boolean, byParent: Boolean? = null) {
        val s = _state.value
        // The parent is named only while quiet mode is on; `null` keeps the current answer.
        val named = applied == true && (byParent ?: s.silenceByParent)
        _state.value =
            s.copy(silenceApplied = applied, dndAccess = dndAccess, silenceByParent = named)
    }

    @Synchronized
    fun setKioskLocked(locked: Boolean) {
        _state.value = _state.value.copy(kioskLocked = locked)
    }

    @Synchronized
    fun setSilenceRestoredNotice(show: Boolean) {
        _state.value = _state.value.copy(silenceRestoredNotice = show)
    }

    private fun publish(now: ElapsedMs = ElapsedMs(clock.elapsedMs())) {
        val s = last?.let(::seenThroughHub)
        val silent = zeroSince?.let { now - it >= MIC_SILENT_MS } == true
        _state.value =
            _state.value.copy(
                link = notes.linkUi(s, LinkQuality.UNKNOWN, hints),
                parentChip = parentChip(s),
                micLevel = micLevel,
                micSilent = silent,
                // The name belongs to the attempt that is connected right now.
                parentName =
                    parentName.takeIf {
                        s?.let { LinkMapping.phase(it.state) } == LinkPhase.CONNECTED
                    },
                securityWarning = security,
                firstContactElapsedMs = firstContact?.value,
            )
    }

    /**
     * The parent chip, from the core's link states alone (`connection-status` "Baby status line"):
     * a connected link is green; a deliberate stop, or a link lost (level 2 up) after the parent
     * was there once, is orange; anything else (never arrived, reconnecting below level 2) is grey.
     * No platform timer decides it.
     */
    private fun parentChip(status: LinkStatus?): ParentChipUi {
        val phase = status?.let { LinkMapping.phase(it.state) }
        return when {
            phase == LinkPhase.CONNECTED -> ParentChipUi.MONITORING
            phase == LinkPhase.PEER_STOPPED -> ParentChipUi.NOT_MONITORING
            firstContact != null && (status?.level ?: 0u) >= 2u -> ParentChipUi.NOT_MONITORING
            else -> ParentChipUi.WAITING
        }
    }

    /** With a trusted seat the baby is connected, whatever the reporting run says. */
    private fun seenThroughHub(status: LinkStatus): LinkStatus =
        if (trustedSeats.let { it != null && it > 0 } && status.state != LinkState.CONNECTED)
            status.copy(state = LinkState.CONNECTED, level = 0u, key = null, cause = null)
        else status

    private data class ParentGateEntry(
        val values: GateValuesUi,
        val line: Pair<GateValuesUi, GateValuesUi>?,
        val risky: Boolean,
    )

    private companion object {
        /** The places of a baby hub: parent devices connected at once (design section 6). */
        const val PLACES = 2
        /** Same window as the core's `mic_silent` (30 s of digital silence). */
        const val MIC_SILENT_MS = 30_000L
    }
}
