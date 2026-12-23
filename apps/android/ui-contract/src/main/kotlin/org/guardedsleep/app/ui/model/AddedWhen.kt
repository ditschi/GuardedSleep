package org.guardedsleep.app.ui.model

import java.util.TimeZone

/** When a baby unit's parent device was added and what time it is now, in the user's zone. */
class AddedClock(val addedAtMs: Long?, val nowMs: Long, val zone: TimeZone)

/** Which line the baby unit row shows for the add time (`baby-unit-invite` D7). */
enum class AddedWhen {
    Today,
    Yesterday,
    None,
}

/**
 * "Today" on the calendar day of the add, "Yesterday" on the day before while less than 24 hours
 * have passed, [AddedWhen.None] otherwise or without an add time. The instants are wall-clock epoch
 * milliseconds.
 */
fun addedWhen(clock: AddedClock): AddedWhen {
    val addedAt = clock.addedAtMs
    if (addedAt == null || clock.nowMs - addedAt >= DAY_MS) return AddedWhen.None
    val days = localDay(clock.nowMs, clock.zone) - localDay(addedAt, clock.zone)
    return if (days <= 0) AddedWhen.Today else AddedWhen.Yesterday
}

private const val DAY_MS = 86_400_000L

private fun localDay(ms: Long, zone: TimeZone): Long =
    Math.floorDiv(ms + zone.getOffset(ms), DAY_MS)
