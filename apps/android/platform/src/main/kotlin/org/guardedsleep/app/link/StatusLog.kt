package org.guardedsleep.app.link

import org.guardedsleep.app.diag.PocLog
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.LinkStatus

/** The gate's evidence of a link's state changes: one line per change of shape, never repeats. */
internal class StatusLog {
    private var lastState: LinkState? = null
    private var lastShape: Triple<LinkState, UByte, String?>? = null

    fun log(s: LinkStatus) {
        val shape = Triple(s.state, s.level, s.cause)
        if (shape == lastShape) return
        PocLog.event(
            "state",
            "state" to s.state.name.lowercase(),
            "level" to s.level,
            "cause" to s.cause,
        )
        if (s.state == LinkState.CONNECTED && lastState != LinkState.CONNECTED) {
            PocLog.event("pairing_verified")
        }
        if (s.state == LinkState.FAILED_NEEDS_USER && lastState != s.state) {
            PocLog.event("failed", "reason" to (s.key ?: "failed_needs_user"))
        }
        lastShape = shape
        lastState = s.state
    }
}
