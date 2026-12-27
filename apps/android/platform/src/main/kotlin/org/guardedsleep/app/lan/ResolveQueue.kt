package org.guardedsleep.app.lan

/** Runs [run] once after [delayMs]; the returned function cancels it. */
internal fun interface Delayer {
    fun after(delayMs: Long, run: () -> Unit): () -> Unit
}

/** Why a resolve failed. */
internal enum class ResolveFailure {
    /** Refused because an earlier call is still pending. */
    BUSY,
    OTHER,
}

/** The outcome of one resolve attempt. */
internal interface ResolveAnswer {
    /** True if the result is to be reported: once per item, never after [ResolveQueue.clear]. */
    fun resolved(): Boolean

    fun failed(failure: ResolveFailure = ResolveFailure.OTHER)
}

/**
 * Resolves items one at a time and never waits for ever: a resolve without an answer is given up
 * after [TIMEOUT_MS], and a given-up or failed item goes to the back of the queue until it had
 * [MAX_ATTEMPTS]; a name in [silent] waits behind the others and may get fewer. It does not wait
 * for ever, because a browse lasts as long as the parent run and new names can keep coming: after
 * [MAX_PASSED_OVER] picks in a row that passed over a waiting silent name, the oldest one goes
 * next. A late failure is ignored. A late success is still reported, because a slow network answer
 * is as good as a quick one, but it leaves the slot to the resolve that now has it.
 *
 * [onStuck] runs when a resolve timed out or was refused as busy, see [RenewableClient]. The next
 * resolve waits until it calls `done`, for [TIMEOUT_MS] at most.
 *
 * [resolve], [onStuck] and the timer of [delayer] run under the queue's lock; answers may come from
 * any thread.
 */
internal class ResolveQueue<T>(
    private val caps: FoundCaps,
    private val delayer: Delayer,
    private val onStuck: (done: () -> Unit) -> Unit = { it() },
    private val silent: SilentNames = SilentNames(),
    private val resolve: (T, ResolveAnswer) -> Unit,
) {
    private class Entry<T>(val item: T, val name: ServiceName) {
        var attempts = 0
        var reported = false
    }

    private val pending = ArrayDeque<Entry<T>>()

    // Picks in a row that left a silent name waiting.
    private var passedOver = 0

    // Who holds the slot: an attempt or the pause after a failure. Null when it is free.
    private class Slot

    private var holder: Slot? = null
    private var cancelTimer: () -> Unit = {}

    // Replaced by clear(): a success of an earlier browse sees another one and reports nothing.
    private class Browse

    private var browse = Browse()

    /**
     * [name] is what [silent] knows the item by; the default suits tests, whose items are names.
     */
    @Synchronized
    fun offer(item: T, name: ServiceName = ServiceName(item.toString())) {
        if (!caps.hasQueueRoom(pending.size)) return
        pending.addLast(Entry(item, name))
        next()
    }

    @Synchronized
    fun clear() {
        browse = Browse()
        pending.clear()
        passedOver = 0
        release()
    }

    private fun next() {
        if (holder != null) return
        if (pending.isEmpty()) return
        val entry = take()
        val token = Slot()
        entry.attempts++
        hold(token, TIMEOUT_MS) {
            silent.record(entry.name)
            afterStuck { retry(entry) }
        }
        val of = browse
        val answer =
            object : ResolveAnswer {
                override fun resolved(): Boolean = succeeded(entry, token, of)

                override fun failed(failure: ResolveFailure) = failed(entry, token, failure)
            }
        // Older Android refuses a call while a given-up one is still pending there.
        runCatching { resolve(entry.item, answer) }.onFailure { answer.failed() }
    }

    /** Removes the entry that goes next from [pending], which is not empty. */
    private fun take(): Entry<T> {
        val silentOne = pending.indexOfFirst { silent.timedOut(it.name) }
        val other = pending.indexOfFirst { !silent.timedOut(it.name) }
        val passes = silentOne >= 0 && other >= 0 && passedOver < MAX_PASSED_OVER
        passedOver = if (passes) passedOver + 1 else 0
        val index =
            when {
                passes || silentOne < 0 -> other
                else -> silentOne
            }
        return pending.removeAt(index)
    }

    @Synchronized
    private fun succeeded(entry: Entry<T>, token: Slot, of: Browse): Boolean {
        silent.forget(entry.name)
        if (of !== browse) return false
        // A retry of an already reported item still has to give its slot back.
        val first = !entry.reported
        entry.reported = true
        pending.remove(entry)
        if (holder === token) {
            release()
            next()
        }
        return first
    }

    // The pause keeps a system that refuses calls ("already active") from being asked in a loop.
    @Synchronized
    private fun failed(entry: Entry<T>, token: Slot, failure: ResolveFailure) {
        if (holder !== token) return
        release()
        val pause = { hold(Slot(), RETRY_DELAY_MS) { retry(entry) } }
        if (failure == ResolveFailure.BUSY) afterStuck(pause) else pause()
    }

    private fun retry(entry: Entry<T>) {
        val spent = entry.attempts >= MAX_ATTEMPTS || silent.usedUp(entry.name)
        if (!entry.reported && !spent) pending.addLast(entry)
    }

    /** Holds the slot until [onStuck] is done, then runs [proceed] and starts what is next. */
    private fun afterStuck(proceed: () -> Unit) {
        val token = Slot()
        hold(token, TIMEOUT_MS, proceed)
        onStuck {
            synchronized(this) {
                // Not if the client took too long or the browse was cleared meanwhile.
                if (holder === token) {
                    release()
                    proceed()
                    next()
                }
            }
        }
    }

    /** Takes the slot for [delayMs] at most; then [expired] runs and the next item starts. */
    private fun hold(token: Slot, delayMs: Long, expired: () -> Unit) {
        holder = token
        cancelTimer =
            delayer.after(delayMs) {
                synchronized(this) {
                    // A timer that fired while it was cancelled no longer holds the slot.
                    if (holder === token) {
                        release()
                        expired()
                        next()
                    }
                }
            }
    }

    private fun release() {
        cancelTimer()
        cancelTimer = {}
        holder = null
    }

    companion object {
        // mDNS answers within a second; 8 s still covers its repeated queries (1, 2, 4 s).
        const val TIMEOUT_MS = 8_000L
        const val RETRY_DELAY_MS = 3_000L
        const val MAX_ATTEMPTS = 3
        const val MAX_PASSED_OVER = 3
    }
}
