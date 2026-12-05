package org.guardedsleep.app.ui.common

import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.sin

/**
 * The settings gear on the 24-unit glyph grid (`ui-appearance`, "the gear is not the sun"): a ring
 * with [TEETH] teeth around a hub hole. Pure, so a JVM test pins the numbers without rendering.
 */
object GearGeometry {
    const val GRID = 24f
    const val TEETH = 8
    const val OUTER_RADIUS = 10f
    const val INNER_RADIUS = 7.5f
    const val HUB_RADIUS = 3f

    /** Half the width of a tooth at its root and at its tip, in degrees. */
    private const val ROOT_HALF_DEG = 12.0
    private const val TIP_HALF_DEG = 7.0

    /** The outline of ring and teeth as grid points around the centre, one tooth after another. */
    fun outline(): List<Pair<Float, Float>> {
        val centre = GRID / 2
        val points = ArrayList<Pair<Float, Float>>(TEETH * 4)
        for (k in 0 until TEETH) {
            val mid = 360.0 / TEETH * k
            for ((offset, radius) in
                listOf(
                    -ROOT_HALF_DEG to INNER_RADIUS,
                    -TIP_HALF_DEG to OUTER_RADIUS,
                    TIP_HALF_DEG to OUTER_RADIUS,
                    ROOT_HALF_DEG to INNER_RADIUS,
                )) {
                val a = (mid + offset) * PI / 180
                points +=
                    (centre + radius * cos(a)).toFloat() to (centre + radius * sin(a)).toFloat()
            }
        }
        return points
    }
}
