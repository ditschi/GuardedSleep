@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import kotlin.math.PI
import kotlin.math.cos
import kotlin.math.roundToInt
import kotlin.math.sin
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.GlyphIcon
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** `fix-field-test-audio` group 6: the settings gear is a gear (8 teeth, ring, hub hole 3). */
class GearGlyphTests : ShotBase() {
    // spec: ui-appearance/gear-is-not-the-sun
    @Test
    fun androidKeepsNoSunGlyph() {
        assertTrue("no sun glyph it does not show", Glyph.entries.none { it.name == "SUN" })
    }

    // spec: ui-appearance/gear-is-not-the-sun
    @Test
    fun theGearHasARingBetweenItsTeethAndAHubHole() = runComposeUiTest {
        setContent {
            Box(Modifier.background(Color.Black).testTag("gear")) {
                GlyphIcon(Glyph.GEAR, Color.White, size = 240.dp)
            }
        }
        val img = onNodeWithTag("gear").captureToImage().toPixelMap()
        val unit = img.width / 24f // the 24 grid
        val c = img.width / 2f

        fun lit(r: Float, deg: Double): Boolean {
            val a = deg * PI / 180
            val x = (c + r * unit * cos(a)).roundToInt().coerceIn(0, img.width - 1)
            val y = (c + r * unit * sin(a)).roundToInt().coerceIn(0, img.height - 1)
            return img[x, y].red > 0.5f
        }
        assertFalse("hub hole of radius 3 is empty", lit(2f, 0.0))
        // The ring body is solid between the teeth, where a sun has only empty space.
        for (k in 0 until 8) assertTrue("ring body at tooth gap $k", lit(6.2f, 22.5 + 45.0 * k))
        // Eight teeth on the outside, a gap between each pair.
        for (k in 0 until 8) {
            assertTrue("tooth $k", lit(9f, 45.0 * k))
            assertFalse("gap beside tooth $k", lit(9f, 22.5 + 45.0 * k))
        }
    }
}
