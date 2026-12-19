package org.guardedsleep.app.link

import org.guardedsleep.app.config.AlertPolicy
import org.guardedsleep.app.ui.model.ListenMode

/**
 * The parent's listen mode and when it started. The core opens and closes the listen after a talk
 * (`ListenChanged`); this only follows it, and ends a user's "Listen" at the core's limit value.
 * Not thread-safe: the [ParentModel] calls it under its lock.
 */
internal class ListenState(private val effects: ParentEffects) {
    var mode = ListenMode.OFF
        private set

    private var since = ElapsedMs.ZERO

    val listening: Boolean
        get() = mode != ListenMode.OFF

    fun set(next: ListenMode, now: ElapsedMs) {
        if (next == ListenMode.ON && mode != ListenMode.ON) since = now
        mode = next
    }

    /** The core closed the listen after a talk. */
    fun onChanged(enabled: Boolean) {
        if (!enabled && listening) stop()
    }

    /** True when the limit ended the listen now. */
    fun endAtLimit(now: ElapsedMs): Boolean {
        if (mode != ListenMode.ON || now - since < AlertPolicy.LISTEN_MAX_MS) return false
        stop()
        return true
    }

    fun reset() {
        mode = ListenMode.OFF
    }

    private fun stop() {
        mode = ListenMode.OFF
        effects.listenStopped()
    }
}
