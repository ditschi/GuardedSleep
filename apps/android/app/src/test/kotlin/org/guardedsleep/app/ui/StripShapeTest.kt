package org.guardedsleep.app.ui

import org.guardedsleep.app.ui.common.StripPoint
import org.guardedsleep.app.ui.common.stripShape
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** The path builder of the sound strip: values and threshold are 0..1 heights. */
class StripShapeTest {
    // spec: ui-appearance/sound-above-the-alarm-line
    @Test
    fun onlyThePartAboveTheLineIsAFilledShape() {
        val shape = stripShape(listOf(0.25f, 0.75f, 0.25f), 0.5f)
        assertEquals(
            listOf(StripPoint(0f, 0.25f), StripPoint(0.5f, 0.75f), StripPoint(1f, 0.25f)),
            shape.line,
        )
        assertEquals(1, shape.above.size)
        assertEquals(
            listOf(StripPoint(0.25f, 0.5f), StripPoint(0.5f, 0.75f), StripPoint(0.75f, 0.5f)),
            shape.above.single(),
        )
    }

    // spec: ui-appearance/quiet-night
    @Test
    fun quietSoundIsOnlyAnOutline() {
        assertTrue(stripShape(listOf(0.1f, 0.2f, 0.1f), 0.5f).above.isEmpty())
    }

    @Test
    fun aRunAboveAtBothEndsIsClosedOnTheLine() {
        val above = stripShape(listOf(0.9f, 0.9f), 0.5f).above.single()
        assertEquals(StripPoint(0f, 0.5f), above.first())
        assertEquals(StripPoint(1f, 0.5f), above.last())
    }
}
