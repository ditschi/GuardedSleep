package org.guardedsleep.app.link

import org.guardedsleep.app.readiness.DeviceCheckResult

/**
 * The bookkeeping of the baby's device check: the generation, the published result (null = still
 * unknown) and whether a check of the current generation is in flight. Every access takes one lock,
 * so an invalidation can never be overwritten by a late result.
 */
internal class DeviceCheckState(private val clock: Clock) {
    private val lock = Any()
    private var generation = 0
    private var result: DeviceCheckResult? = null
    private var inFlight = false
    private var publishedAtMs = 0L

    fun result(): DeviceCheckResult? = synchronized(lock) { result }

    /** Drops a running check and its result (role, pairing or run changed). */
    fun invalidate() =
        synchronized(lock) {
            generation++
            result = null
            inFlight = false
        }

    /**
     * Starts a check and returns its generation, or null when the last result is still fresh or a
     * check is already running (resuming the screen must not restart a check or flicker
     * "Checking...") and [force] is off.
     */
    fun begin(force: Boolean): Int? =
        synchronized(lock) {
            if (!force && isBusyOrFresh()) return null
            generation++
            result = null
            inFlight = true
            generation
        }

    fun isStale(gen: Int): Boolean = synchronized(lock) { generation != gen }

    /** Compare and publish under one lock; false when the check was invalidated meanwhile. */
    fun publish(gen: Int, checked: DeviceCheckResult): Boolean =
        synchronized(lock) {
            (generation == gen).also {
                if (it) {
                    result = checked
                    publishedAtMs = clock.elapsedMs()
                    inFlight = false
                }
            }
        }

    private fun isBusyOrFresh() = inFlight || isFresh()

    private fun isFresh() = result != null && clock.elapsedMs() - publishedAtMs < REUSE_MS

    private companion object {
        /** A device check result this young is shown again instead of probing anew. */
        const val REUSE_MS = 60_000L
    }
}
