package org.guardedsleep.app.outputs

/**
 * What the Smart home screen and the readiness list know of failed deliveries (design D6): per
 * output the wall time at which the first alert event was given up since the last delivery. It
 * lives in memory only, so a process restart clears it, and it never carries a host, URL or text.
 */
class OutputHealth {
    private val lock = Any()
    private val failures = HashMap<String, Long>()

    @Volatile private var listener: () -> Unit = {}

    /** The wall time of the most recent first failure over all outputs, or null when none fails. */
    val lastFailureWallMs: Long?
        get() = synchronized(lock) { failures.values.maxOrNull() }

    /** One listener (the controller) hears every change, on the thread that caused it. */
    fun onChange(listener: () -> Unit) {
        this.listener = listener
    }

    /** An alert event of [output] was given up at [wallMs]; the earliest time is kept. */
    fun failed(output: String, wallMs: Long) = change {
        failures.putIfAbsent(output, wallMs) == null
    }

    /** A try of [output] was delivered: its failure is cleared. */
    fun delivered(output: String) = change { failures.remove(output) != null }

    private fun change(block: () -> Boolean) {
        if (synchronized(lock, block)) listener()
    }
}
