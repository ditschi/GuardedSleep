package org.guardedsleep.app.link

/**
 * Decides when the wall clock goes to the core: at start, every 60 s, and when it jumps (more than
 * 2 s off the elapsed monotonic time since the last report), which covers a changed device time or
 * time zone. The core compares it with the peer's clock, never for liveness.
 */
internal class WallClockReporter {
    private var lastWallMs = -1L
    private var lastElapsed = ElapsedMs.ZERO

    /** The next call reports unconditionally. */
    fun reset() {
        lastWallMs = -1L
    }

    /** True (and remembered as reported) when [wallMs] at [elapsed] is due. */
    fun takeIfDue(wallMs: Long, elapsed: ElapsedMs): Boolean {
        val sinceMs = elapsed - lastElapsed
        if (lastWallMs >= 0) {
            val jumpMs = kotlin.math.abs(wallMs - lastWallMs - sinceMs)
            if (sinceMs < EVERY_MS && jumpMs <= JUMP_MS) return false
        }
        lastWallMs = wallMs
        lastElapsed = elapsed
        return true
    }

    private companion object {
        /** The wall clock is reported this often (the core needs minute resolution). */
        const val EVERY_MS = 60_000L

        /** A wall clock this far off the monotonic time since the last report is a time change. */
        const val JUMP_MS = 2_000L
    }
}
