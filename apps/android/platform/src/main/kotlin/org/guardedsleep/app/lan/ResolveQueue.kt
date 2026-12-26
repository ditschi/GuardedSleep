package org.guardedsleep.app.lan

/** Runs [run] once after [delayMs]; the returned function cancels it. */
internal fun interface Delayer {
    fun after(delayMs: Long, run: () -> Unit): () -> Unit
}

/** The outcome of one resolve attempt. */
internal interface ResolveAnswer {
    /** True if the result is to be reported: once per item, never after [ResolveQueue.clear]. */
    fun resolved(): Boolean

    /** [busy] if the call was refused because an earlier one is still pending. */
    fun failed(busy: Boolean = false)
}

/**
 * Resolves items one at a time and never waits for ever: a resolve without an answer is given up
 * after [TIMEOUT_MS], and a given-up or failed item goes to the back of the queue until it had
 * [MAX_ATTEMPTS]. A late failure is ignored. A late success is still reported, because a slow
 * network answer is as good as a quick one, but it leaves the slot to the resolve that now has it.
 *
 * [onStuck] runs before the next resolve when one timed out or was refused as busy, see
 * [RenewableClient].
 *
 * [resolve], [onStuck] and the timer of [delayer] run under the queue's lock; answers may come from
 * any thread.
 */
internal class ResolveQueue<T>(
    private val caps: FoundCaps,
    private val delayer: Delayer,
    private val onStuck: () -> Unit = {},
    private val resolve: (T, ResolveAnswer) -> Unit,
) {
    private class Entry<T>(val item: T) {
        var attempts = 0
        var reported = false
    }

    private val pending = ArrayDeque<Entry<T>>()

    // Who holds the slot: an attempt or the pause after a failure. Null when it is free.
    private var holder: Any? = null
    private var cancelTimer: () -> Unit = {}

    // Bumped by clear(): a success of an earlier browse sees another number and reports nothing.
    private var generation = 0

    @Synchronized
    fun offer(item: T) {
        if (!caps.hasQueueRoom(pending.size)) return
        pending.addLast(Entry(item))
        next()
    }

    @Synchronized
    fun clear() {
        generation++
        pending.clear()
        release()
    }

    private fun next() {
        if (holder != null) return
        val entry = pending.removeFirstOrNull() ?: return
        val token = Any()
        entry.attempts++
        hold(token, TIMEOUT_MS) {
            onStuck()
            retry(entry)
        }
        val gen = generation
        val answer =
            object : ResolveAnswer {
                override fun resolved(): Boolean = succeeded(entry, token, gen)

                override fun failed(busy: Boolean) = failed(entry, token, busy)
            }
        // Older Android refuses a call while a given-up one is still pending there.
        runCatching { resolve(entry.item, answer) }.onFailure { answer.failed() }
    }

    @Synchronized
    private fun succeeded(entry: Entry<T>, token: Any, gen: Int): Boolean {
        if (gen != generation) return false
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
    private fun failed(entry: Entry<T>, token: Any, busy: Boolean) {
        if (holder !== token) return
        release()
        if (busy) onStuck()
        hold(Any(), RETRY_DELAY_MS) { retry(entry) }
    }

    private fun retry(entry: Entry<T>) {
        if (!entry.reported && entry.attempts < MAX_ATTEMPTS) pending.addLast(entry)
    }

    /** Takes the slot for [delayMs] at most; then [expired] runs and the next item starts. */
    private fun hold(token: Any, delayMs: Long, expired: () -> Unit) {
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
    }
}
