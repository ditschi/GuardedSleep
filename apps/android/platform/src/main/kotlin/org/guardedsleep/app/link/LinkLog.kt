package org.guardedsleep.app.link

import org.guardedsleep.app.diag.PocLog
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.TalkState

/** Gate evidence for core events: names and numbers only, never audio, secrets or device names. */
internal object LinkLog {
    fun event(event: LinkEvent) {
        when (event) {
            is LinkEvent.NoiseAlert -> noise(event)
            is LinkEvent.TalkChanged -> talk(event.state)
            is LinkEvent.SecurityWarning -> PocLog.event("security_warning", "key" to event.key)
            is LinkEvent.LinkLost ->
                PocLog.event("alert", "kind" to "link_lost", "down_ms" to event.downMs)
            is LinkEvent.LinkRestored -> PocLog.event("link_restored", "down_ms" to event.downMs)
            is LinkEvent.Failed -> PocLog.event("failed", "reason" to event.reason)
            else -> Unit
        }
    }

    private fun noise(event: LinkEvent.NoiseAlert) {
        PocLog.event("alert", "kind" to "noise", "rms" to event.rms, "probe" to event.probe)
    }

    /** Gate evidence for the parent's talk: state names only, never audio or names. */
    private fun talk(state: TalkState) {
        when (state) {
            TalkState.Requesting -> PocLog.event("talk", "state" to "requesting")
            is TalkState.Talking -> PocLog.event("talk", "state" to "talking")
            is TalkState.Ended -> PocLog.event("talk", "state" to "ended", "reason" to state.reason)
            is TalkState.Denied -> PocLog.event("talk", "state" to "denied")
        }
    }
}
