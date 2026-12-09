package org.guardedsleep.app.link

/**
 * Gate evidence (debug builds): true at the first sample that is active after at least [gapMs]
 * without any active sample (or ever), so the gate can time "first packet in" and "playback start"
 * at the parent after a quiet phase. It decides nothing.
 */
internal class OnsetProbe(private val gapMs: Long) {
    private var lastActiveAt = Long.MIN_VALUE

    /** Feeds one sample taken at [nowMs]; returns true when it starts a new burst. */
    fun onSample(active: Boolean, nowMs: Long): Boolean {
        if (!active) return false
        val onset = lastActiveAt == Long.MIN_VALUE || nowMs - lastActiveAt >= gapMs
        lastActiveAt = nowMs
        return onset
    }
}
