package org.guardedsleep.app.link

import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.StateFlow
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LastTalkUi
import org.guardedsleep.app.ui.model.LinkHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentDeviceState
import org.guardedsleep.app.ui.model.ParentDeviceUi
import uniffi.guardedsleep_core.HubLinkState
import uniffi.guardedsleep_core.HubStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkStatus

/**
 * Maps the core's status onto [BabyMonitorState]. The baby never alerts, so there is no sink. With
 * a hub run every saved parent pairing reports on its own link number; the parent devices' states
 * come from the hub status, never from a link's own (a released link's own status stays frozen, and
 * a baby-side loss of a recovering or released link is not an alarm).
 */
class BabyModel(private val clock: Clock) {
    private val _state = MutableStateFlow(BabyMonitorState())
    val state: StateFlow<BabyMonitorState> = _state

    private val statuses = HashMap<Int, LinkStatus>()
    private var hub: HubStatus? = null
    private var names: List<String?> = emptyList()
    private val parentNames = HashMap<Int, String>()
    private val listening = HashSet<Int>()
    private val talking = HashSet<Int>()
    private var micLevel = 0f
    private var zeroSince: Long? = null
    private var hints: Set<LinkHint> = emptySet()
    private var security = false

    @Synchronized
    fun reset(keepNotice: Boolean = true) {
        statuses.clear()
        hub = null
        parentNames.clear()
        listening.clear()
        talking.clear()
        micLevel = 0f
        zeroSince = null
        hints = emptySet()
        security = false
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
    fun onStatus(link: Int, status: LinkStatus, now: Long) {
        statuses[link] = status
        publish()
    }

    /** A plain (single) link. */
    fun onStatus(status: LinkStatus, now: Long) = onStatus(0, status, now)

    /** A plain (single) link. */
    fun onEvent(event: LinkEvent, now: Long) = onEvent(0, event, now)

    /** The hub's count and per-pairing states; [names] are the connection names in lane order. */
    @Synchronized
    fun onHubStatus(status: HubStatus, names: List<String?>) {
        hub = status
        this.names = names
        publish()
    }

    @Synchronized
    fun setConnectionNames(names: List<String?>) {
        this.names = names
        publish()
    }

    @Synchronized
    fun onEvent(link: Int, event: LinkEvent, now: Long) {
        // Only the parent's heartbeat proves the parent is there; nothing else on the baby does.
        when (event) {
            is LinkEvent.NoiseGateChanged ->
                setSettings(event.threshold.toFloat(), (event.holdMs / 1000u).toInt())
            // The parent's listen intent (and its reset when the link is lost) reaches the baby as
            // this event; the screen shows it only when someone wakes the display.
            is LinkEvent.ListenChanged -> {
                if (event.enabled) listening += link else listening -= link
                _state.value = _state.value.copy(parentListening = listening.isNotEmpty())
            }
            is LinkEvent.ParentConnected -> {
                parentNames[link] = event.name
                publish()
            }
            is LinkEvent.TalkActive -> {
                if (event.active) talking += link else talking -= link
                val talk = _state.value
                _state.value =
                    if (event.active) talk.copy(parentTalking = true)
                    else
                        talk.copy(
                            parentTalking = talking.isNotEmpty(),
                            lastTalk =
                                LastTalkUi(
                                    parentNames[link].orEmpty(),
                                    // The talk's start, like the web client.
                                    clock.wallMs() - event.durationMs.toLong(),
                                    event.durationMs.toLong(),
                                ),
                        )
            }
            is LinkEvent.SecurityWarning -> {
                security = true
                publish()
            }
            is LinkEvent.Hint -> {
                LinkMapping.linkHint(event.key)?.let { hint ->
                    hints = if (event.active) hints + hint else hints - hint
                }
                publish()
            }
            else -> Unit
        }
    }

    @Synchronized
    fun onMicLevel(rms: Double, now: Long) {
        micLevel = rms.coerceIn(0.0, 1.0).toFloat()
        if (rms == 0.0) zeroSince = zeroSince ?: now else zeroSince = null
        publish(now)
    }

    @Synchronized
    fun setSettings(threshold: Float, holdSeconds: Int) {
        _state.value = _state.value.copy(threshold = threshold, holdSeconds = holdSeconds)
    }

    @Synchronized
    fun setSilence(applied: Boolean?, dndAccess: Boolean) {
        _state.value = _state.value.copy(silenceApplied = applied, dndAccess = dndAccess)
    }

    @Synchronized
    fun setKioskLocked(locked: Boolean) {
        _state.value = _state.value.copy(kioskLocked = locked)
    }

    @Synchronized
    fun setSilenceRestoredNotice(show: Boolean) {
        _state.value = _state.value.copy(silenceRestoredNotice = show)
    }

    /** The link whose status stands for the unit: a connected one, else the busiest. */
    private fun representative(): LinkStatus? {
        val h = hub ?: return statuses[0] ?: statuses.values.firstOrNull()
        val best = h.links.minByOrNull { PRIORITY.indexOf(it.state) }
        return best?.let { statuses[it.link.toInt()] } ?: statuses.values.firstOrNull()
    }

    private fun devices(): List<ParentDeviceUi> =
        hub?.links?.map {
            ParentDeviceUi(names.getOrNull(it.link.toInt()), deviceState(it.state))
        } ?: emptyList()

    private fun deviceState(s: HubLinkState) =
        when (s) {
            HubLinkState.CONNECTED -> ParentDeviceState.CONNECTED
            HubLinkState.RECOVERING -> ParentDeviceState.RECONNECTING
            HubLinkState.PEER_STOPPED -> ParentDeviceState.STOPPED
            HubLinkState.RELEASED -> ParentDeviceState.RELEASED
            HubLinkState.WAITING,
            HubLinkState.STOPPED -> ParentDeviceState.WAITING
        }

    private fun connectedName(): String? {
        val h = hub ?: return parentNames[0]
        val link = h.links.firstOrNull { it.state == HubLinkState.CONNECTED }?.link?.toInt()
        return link?.let { parentNames[it] }
    }

    private fun publish(now: Long = clock.elapsedMs()) {
        val s = representative()
        val silent = zeroSince?.let { now - it >= MIC_SILENT_MS } == true
        val connected = s?.let { LinkMapping.phase(it.state) } == LinkPhase.CONNECTED
        _state.value =
            _state.value.copy(
                link =
                    if (s == null) LinkUi(hints = hints)
                    else LinkMapping.linkUi(s, LinkQuality.UNKNOWN, hints),
                micLevel = micLevel,
                micSilent = silent,
                // The name belongs to the attempt that is connected right now.
                parentName = connectedName().takeIf { connected },
                securityWarning = security,
                parentDevices = devices(),
                canReopenJoin = hub?.links?.any { it.state == HubLinkState.RELEASED } == true,
            )
    }

    private companion object {
        /** Same window as the core's `mic_silent` (30 s of digital silence). */
        const val MIC_SILENT_MS = 30_000L

        private val PRIORITY =
            listOf(
                HubLinkState.CONNECTED,
                HubLinkState.RECOVERING,
                HubLinkState.WAITING,
                HubLinkState.PEER_STOPPED,
                HubLinkState.RELEASED,
                HubLinkState.STOPPED,
            )
    }
}
