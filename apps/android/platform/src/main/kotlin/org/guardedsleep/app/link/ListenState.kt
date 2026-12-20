package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.ListenMode

/**
 * The parent's Listen. The core owns it (one timer, the end in core milliseconds, `ListenUntil`;
 * the stop in `ListenChanged`); this only follows it, with no limit or timer of its own. Not
 * thread-safe: the [ParentModel] calls it under its lock.
 */
internal class ListenState(private val effects: ParentEffects) {
    var mode = ListenMode.OFF
        private set

    /** The core's end of the running Listen, null when none runs. */
    var until: ElapsedMs? = null
        private set

    val listening: Boolean
        get() = mode != ListenMode.OFF

    fun set(next: ListenMode) {
        mode = next
        if (next == ListenMode.OFF) until = null
    }

    /** The core started the Listen (a talk release) or ended it (expiry, Stop). */
    fun onChanged(enabled: Boolean) {
        if (enabled) mode = ListenMode.ON else if (listening) stop()
    }

    /** The core announced the end of the Listen, at its start and at every move. */
    fun endsAt(untilMs: ULong) {
        mode = ListenMode.ON
        until = ElapsedMs(untilMs.toLong())
    }

    fun reset() {
        mode = ListenMode.OFF
        until = null
    }

    private fun stop() {
        mode = ListenMode.OFF
        until = null
        effects.listenStopped()
    }
}
