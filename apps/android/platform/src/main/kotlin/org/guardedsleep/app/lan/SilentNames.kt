package org.guardedsleep.app.lan

/** The advertised name of a service, chosen by whoever advertises it. */
@JvmInline internal value class ServiceName(val value: String)

/**
 * The service names whose resolve got no answer in time, for the life of the process. A stale name
 * stays advertised for long, and on Android 10 every unanswered resolve of it costs a client (see
 * [RenewableClient]), so such a name is tried less and after the others. It is never left out: it
 * may be the real baby unit. Bounded, the oldest goes first; kept in memory only and never logged.
 */
internal class SilentNames {
    // Timeouts per name, in the order of the last one.
    private val timeouts = LinkedHashMap<ServiceName, Int>()

    @Synchronized
    fun record(name: ServiceName) {
        val count = (timeouts.remove(name) ?: 0) + 1
        timeouts[name] = count
        if (timeouts.size > MAX_NAMES) timeouts.remove(timeouts.keys.first())
    }

    /** [name] answered, so it is like any other again. */
    @Synchronized
    fun forget(name: ServiceName) {
        timeouts.remove(name)
    }

    @Synchronized fun timedOut(name: ServiceName): Boolean = name in timeouts

    /**
     * True once [name] has timed out as often as a resolve may be tried: every later browse then
     * gives it one attempt.
     */
    @Synchronized
    fun usedUp(name: ServiceName): Boolean =
        (timeouts[name] ?: 0) >= ResolveQueue.MAX_ATTEMPTS

    companion object {
        const val MAX_NAMES = 64
    }
}
