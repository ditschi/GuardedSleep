@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.foundation.layout.Box
import androidx.compose.foundation.layout.width
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.platform.LocalDensity
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.getBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.Density
import androidx.compose.ui.unit.dp
import androidx.compose.ui.unit.height
import androidx.compose.ui.unit.width
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ChoiceRow
import org.guardedsleep.app.ui.screens.SecondsChoices
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Owner report: on a 390 dp German phone the last setting chips ("15 s", "30 s") were squeezed one
 * letter per line. Chips keep one line at their natural width and the row wraps instead.
 */
class SettingsChipWrapTest : ShotBase() {
    @Test
    fun chipsStayOnOneLineAndTheRowWrapsAtNarrowWidthAndLargeFont() = runComposeUiTest {
        val tags = listOf(1, 2, 3, 5, 10, 15).map { "settings_hold_$it" }
        setContent {
            val base = LocalDensity.current
            CompositionLocalProvider(
                LocalDensity provides Density(base.density, fontScale = 1.3f)
            ) {
                GuardedSleepTheme(Theme.LIGHT) {
                    Box(Modifier.width(360.dp)) {
                        ChoiceRow(
                            SecondsChoices(listOf(1, 2, 3, 5, 10, 15), 1, "settings_hold_"),
                            { "$it s" },
                        ) {}
                    }
                }
            }
        }
        val bounds = tags.map { onNodeWithTag(it).getBoundsInRoot() }
        // One line: the chip is no taller than a 48 dp touch target plus a little, never a column.
        bounds.forEach { assertTrue("chip squeezed: $it", it.height < 64.dp && it.width > 40.dp) }
        // Wrapped: more than one distinct row, and nothing wider than the 360 dp container.
        assertTrue("row did not wrap", bounds.map { it.top }.distinct().size > 1)
        bounds.forEach { assertTrue("chip overflows: $it", it.right <= 360.dp) }
    }
}
