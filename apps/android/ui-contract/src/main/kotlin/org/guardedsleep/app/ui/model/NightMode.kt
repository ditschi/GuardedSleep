package org.guardedsleep.app.ui.model

/**
 * The window logic of Automatic night mode, pure so that both clients and the tests share the same
 * rules. Times are minutes since local midnight (0 until 1440); the platform supplies the wall
 * clock and the offset of the local zone, this object never reads a clock.
 */
/** A wall-clock instant with the offset of the local time zone at that instant. */
data class LocalInstant(val wallMs: Long, val offsetMs: Long)

/**
 * The night window from [from] (inclusive) to [to] (exclusive), in minutes since local midnight. A
 * window that ends before it starts wraps past midnight (21:00 to 07:00); equal ends make an empty
 * window, which is never on.
 */
data class NightWindow(val from: Int, val to: Int) {
    val isEmpty: Boolean
        get() = from == to

    fun contains(minuteOfDay: Int): Boolean =
        when {
            isEmpty -> false
            from < to -> minuteOfDay in from until to
            else -> minuteOfDay >= from || minuteOfDay < to
        }
}

/** The stored window of the settings. */
val SettingsState.nightWindow: NightWindow
    get() = NightWindow(nightFromMinute, nightToMinute)

object NightSchedule {
    const val MINUTES_PER_DAY = 24 * 60
    const val DEFAULT_FROM_MINUTE = 21 * 60
    const val DEFAULT_TO_MINUTE = 7 * 60

    private const val MS_PER_MINUTE = 60_000L
    private const val MS_PER_DAY = MINUTES_PER_DAY * MS_PER_MINUTE

    /**
     * A stored value outside the day becomes the default; keeps a bad file from reaching the UI.
     */
    fun normalizeMinute(minute: Int, fallback: Int): Int =
        if (minute in 0 until MINUTES_PER_DAY) minute else fallback

    private fun localMsOfDay(at: LocalInstant): Long =
        Math.floorMod(at.wallMs + at.offsetMs, MS_PER_DAY)

    /** Whether night mode is on right now, from the stored choice. */
    fun isActive(s: SettingsState, at: LocalInstant): Boolean =
        when (s.nightMode) {
            NightMode.OFF -> false
            NightMode.ON -> true
            NightMode.AUTO -> s.heldOverride(at)?.active ?: s.nightWindow.contains(at.minuteOfDay())
        }

    /** An override further away than a day was written under another clock, so it does not hold. */
    private fun SettingsState.heldOverride(at: LocalInstant): NightOverride? =
        nightOverride?.takeIf {
            at.wallMs < it.untilWallMs && it.untilWallMs - at.wallMs <= MS_PER_DAY
        }

    private fun LocalInstant.minuteOfDay(): Int = (localMsOfDay(this) / MS_PER_MINUTE).toInt()

    /**
     * The first start or end of [window] strictly after [at] as a wall-clock instant, or null for
     * an empty window. Daylight-saving changes may shift it by the change itself; the platform
     * recomputes on every clock or zone change anyway.
     */
    fun nextBoundaryWallMs(window: NightWindow, at: LocalInstant): Long? {
        if (window.isEmpty) return null
        val now = localMsOfDay(at)
        fun until(minute: Int): Long {
            val d = Math.floorMod(minute * MS_PER_MINUTE - now, MS_PER_DAY)
            return if (d == 0L) MS_PER_DAY else d
        }
        return at.wallMs + minOf(until(window.from), until(window.to))
    }

    /**
     * The settings after the night icon or the More-sheet switch is tapped: it turns night mode off
     * while on and on while off. With Automatic the choice becomes an override that lasts until the
     * next window boundary; with Off or On the mode itself flips.
     */
    fun toggled(s: SettingsState, at: LocalInstant): SettingsState {
        val target = !isActive(s, at)
        return when (s.nightMode) {
            NightMode.AUTO -> {
                val until = nextBoundaryWallMs(s.nightWindow, at)
                s.copy(
                    nightOverride = until?.let { NightOverride(target, it) },
                    // An empty window has no boundary to hold an override until: the choice becomes
                    // the mode.
                    nightMode =
                        if (until == null) (if (target) NightMode.ON else NightMode.OFF)
                        else NightMode.AUTO,
                )
            }
            else ->
                s.copy(
                    nightMode = if (target) NightMode.ON else NightMode.OFF,
                    nightOverride = null,
                )
        }
    }

    /** The settings after the user picks [mode] on the Display page: an override never survives. */
    fun withMode(s: SettingsState, mode: NightMode): SettingsState =
        s.copy(nightMode = mode, nightOverride = null)

    /** The settings after the window changes: the old boundary no longer applies. */
    fun withWindow(s: SettingsState, window: NightWindow): SettingsState =
        s.copy(nightFromMinute = window.from, nightToMinute = window.to, nightOverride = null)
}
