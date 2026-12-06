package org.guardedsleep.app.ui

import kotlin.math.hypot
import org.guardedsleep.app.ui.common.GearGeometry
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** `fix-field-test-audio` group 6: the gear numbers, without rendering. */
class GearGeometryTest {
    private val centre = GearGeometry.GRID / 2

    private fun radii() = GearGeometry.outline().map { (x, y) -> hypot(x - centre, y - centre) }

    // spec: ui-appearance/gear-is-not-the-sun
    @Test
    fun theGearHasEightTeethOnA24Grid() {
        assertEquals(24f, GearGeometry.GRID, 0f)
        assertEquals(8, GearGeometry.TEETH)
        assertEquals(8 * 4, GearGeometry.outline().size)
    }

    // spec: ui-appearance/gear-is-not-the-sun
    @Test
    fun teethRiseFromTheRingAndTheHubHoleIsRadius3() {
        val r = radii()
        assertEquals(GearGeometry.OUTER_RADIUS, r.max(), 0.01f)
        assertEquals(GearGeometry.INNER_RADIUS, r.min(), 0.01f)
        assertEquals(3f, GearGeometry.HUB_RADIUS, 0f)
        assertTrue("hub hole inside the ring", GearGeometry.HUB_RADIUS < GearGeometry.INNER_RADIUS)
        assertTrue("outline stays on the grid", r.max() <= GearGeometry.GRID / 2)
    }
}
