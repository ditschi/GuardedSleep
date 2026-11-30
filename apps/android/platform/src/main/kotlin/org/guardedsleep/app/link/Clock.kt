package org.guardedsleep.app.link

import android.os.SystemClock

/**
 * Two clocks, never mixed: the core and all durations use the monotonic [elapsedMs] (it keeps
 * running in deep sleep); only user-visible clock times use [wallMs].
 */
interface Clock {
    fun elapsedMs(): Long

    fun wallMs(): Long
}

object SystemClockSource : Clock {
    override fun elapsedMs(): Long = SystemClock.elapsedRealtime()

    override fun wallMs(): Long = System.currentTimeMillis()
}

/**
 * An instant on the monotonic clock ([Clock.elapsedMs]), so it is never mixed with wall time or a
 * raw duration: subtracting two instants gives a duration in ms, adding a duration gives an
 * instant.
 */
@JvmInline
value class ElapsedMs(val value: Long) {
    /** Milliseconds from [earlier] to this instant. */
    operator fun minus(earlier: ElapsedMs): Long = value - earlier.value

    operator fun plus(durationMs: Long): ElapsedMs = ElapsedMs(value + durationMs)

    operator fun compareTo(other: ElapsedMs): Int = value.compareTo(other.value)

    companion object {
        val ZERO = ElapsedMs(0)

        /** "Never happened": every real instant is later. */
        val NEVER = ElapsedMs(Long.MIN_VALUE)
    }
}
