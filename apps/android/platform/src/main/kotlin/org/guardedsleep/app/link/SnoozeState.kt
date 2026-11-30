package org.guardedsleep.app.link

/** The parent's snooze, as a wall-clock end for the UI and a monotonic end for the core. */
internal class SnoozeState {
    var untilWall: Long? = null
        private set

    var untilElapsed: Long? = null
        private set

    /**
     * Restores a snooze that survived a restart; the wall end is converted to the monotonic clock.
     */
    fun restore(untilWallMs: Long?, now: Long, wall: Long) {
        if (untilWallMs == null || untilWallMs <= wall) {
            cancel()
            return
        }
        untilWall = untilWallMs
        untilElapsed = now + (untilWallMs - wall)
    }

    /** Starts a snooze of [minutes] and returns its wall-clock end. */
    fun start(minutes: Int, now: Long, wall: Long): Long {
        val length = minutes * 60_000L
        untilElapsed = now + length
        untilWall = wall + length
        return wall + length
    }

    fun cancel() {
        untilElapsed = null
        untilWall = null
    }

    fun isActive(now: Long): Boolean = untilElapsed?.let { now < it } == true

    /** True once, when the snooze just ended. */
    fun endIfDue(now: Long): Boolean {
        val end = untilElapsed ?: return false
        if (now < end) return false
        cancel()
        return true
    }
}
