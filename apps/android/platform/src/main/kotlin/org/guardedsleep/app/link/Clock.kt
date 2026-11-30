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

/** An instant on the monotonic clock ([Clock.elapsedMs]), so it is never mixed with wall time. */
@JvmInline
value class ElapsedMs(val value: Long) {
    /** Milliseconds from [earlier] (a stored raw instant) to this one. */
    operator fun minus(earlier: Long): Long = value - earlier

    operator fun minus(other: ElapsedMs): Long = value - other.value

    operator fun plus(ms: Long): Long = value + ms

    operator fun compareTo(other: ElapsedMs): Int = value.compareTo(other.value)

    operator fun compareTo(other: Long): Int = value.compareTo(other)
}
