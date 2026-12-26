package org.guardedsleep.app.lan

/** What a registration reports. */
internal interface WatchEvents {
    /** The system did not take the registration. */
    fun failed()

    /** True if the answer is to be reported: once per item, never after [WatchSet.clear]. */
    fun answered(): Boolean
}

/**
 * The registrations that listen for the peer's answer (API 34 and newer). One that is taken has no
 * time limit: it reports when the peer answers and holds up no other. One that fails is made again
 * after [ResolveQueue.RETRY_DELAY_MS], [ResolveQueue.MAX_ATTEMPTS] times in total.
 *
 * [register] returns how to take the registration back and may throw.
 */
internal class WatchSet<T>(
    private val delayer: Delayer,
    private val register: (T, WatchEvents) -> () -> Unit,
) {
    private class Watch<T>(val item: T) {
        var attempts = 0

        // The events of the running attempt; null while none runs.
        var live: Any? = null

        // Takes back the registration, or the pending retry.
        var cancel: () -> Unit = {}
    }

    private val watches = HashSet<Watch<T>>()

    @Synchronized
    fun watch(item: T) {
        val watch = Watch(item)
        watches.add(watch)
        start(watch)
    }

    @Synchronized
    fun clear() {
        watches.forEach {
            it.live = null
            runCatching(it.cancel)
        }
        watches.clear()
    }

    private fun start(watch: Watch<T>) {
        watch.attempts++
        val events =
            object : WatchEvents {
                override fun failed() = failed(watch, this)

                override fun answered(): Boolean = answered(watch, this)
            }
        watch.live = events
        runCatching { register(watch.item, events) }
            .onSuccess { if (watch.live === events) watch.cancel = it }
            .onFailure { failed(watch, events) }
    }

    @Synchronized
    private fun failed(watch: Watch<T>, events: Any) {
        if (watch.live !== events) return
        watch.live = null
        if (watch.attempts >= ResolveQueue.MAX_ATTEMPTS) {
            watches.remove(watch)
            return
        }
        watch.cancel =
            delayer.after(ResolveQueue.RETRY_DELAY_MS) {
                synchronized(this) { if (watch in watches) start(watch) }
            }
    }

    @Synchronized
    private fun answered(watch: Watch<T>, events: Any): Boolean {
        if (watch.live !== events) return false
        watch.live = null
        watches.remove(watch)
        runCatching(watch.cancel)
        return true
    }
}
