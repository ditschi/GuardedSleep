package org.guardedsleep.app.ui.common

import android.content.res.Resources
import org.guardedsleep.app.contract.R

/**
 * The last-used line of a connection row (`device-setup` "Last used on every connection"): today,
 * yesterday, N days ago or never, from an epoch day relative to [today]. A day after [today] (the
 * clamp allows one) reads as today.
 */
fun lastUsedText(resources: Resources, lastUsedDay: Int?, today: Int): String {
    if (lastUsedDay == null) return resources.getString(R.string.native_ui_connections_never_used)
    val days = today - lastUsedDay
    return when {
        days <= 0 -> resources.getString(R.string.native_ui_connections_used_today)
        days == 1 -> resources.getString(R.string.native_ui_connections_used_yesterday)
        else ->
            resources.getQuantityString(R.plurals.native_ui_connections_used_days_ago, days, days)
    }
}

/** When a baby unit's parent device was added and what time it is now, in the user's zone. */
class AddedClock(val addedAtMs: Long?, val nowMs: Long, val zone: java.util.TimeZone)

/**
 * The baby unit row's add time (`baby-unit-invite` D7): "Added today at {time}" on the day of the
 * add, "Added yesterday at {time}" until 24 hours have passed, null after that (the usual last-used
 * line shows). The instants are wall-clock epoch milliseconds; [time] is the add time, formatted.
 */
fun addedText(resources: Resources, clock: AddedClock, time: String): String? {
    val addedAt = clock.addedAtMs
    if (addedAt == null || clock.nowMs - addedAt >= DAY_MS) return null
    val days = localDay(clock.nowMs, clock.zone) - localDay(addedAt, clock.zone)
    return when {
        days <= 0 -> resources.getString(R.string.native_ui_connections_added_today, time)
        else -> resources.getString(R.string.native_ui_connections_added_yesterday, time)
    }
}

private const val DAY_MS = 86_400_000L

private fun localDay(ms: Long, zone: java.util.TimeZone): Long =
    Math.floorDiv(ms + zone.getOffset(ms), DAY_MS)
