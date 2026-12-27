package org.guardedsleep.app.ui.common

/** A point of the strip, both from 0 to 1: x left to right, y the height above the floor. */
data class StripPoint(val x: Float, val y: Float)

/** The outline of the last minute and the pieces of it above the alert line. */
data class StripShape(val line: List<StripPoint>, val above: List<List<StripPoint>>)

/** [values] (oldest first) and [threshold] are heights from 0 to 1. */
internal fun stripShape(values: List<Float>, threshold: Float): StripShape {
    val last = (values.size - 1).coerceAtLeast(1)
    val line = values.mapIndexed { i, v -> StripPoint(i.toFloat() / last, v) }
    val above = mutableListOf<List<StripPoint>>()
    var run = mutableListOf<StripPoint>()
    line.forEachIndexed { i, point ->
        val before = line.getOrNull(i - 1)
        if (point.y > threshold) {
            if (run.isEmpty()) {
                run.add(before?.let { crossing(it, point, threshold) } ?: point.copy(y = threshold))
            }
            run.add(point)
        } else if (run.isNotEmpty() && before != null) {
            run.add(crossing(before, point, threshold))
            above.add(run)
            run = mutableListOf()
        }
    }
    if (run.isNotEmpty()) {
        run.add(run.last().copy(y = threshold))
        above.add(run)
    }
    return StripShape(line, above)
}

/** Where the segment from [a] to [b] meets the height [y]. */
private fun crossing(a: StripPoint, b: StripPoint, y: Float): StripPoint =
    StripPoint(a.x + (b.x - a.x) * (y - a.y) / (b.y - a.y), y)
