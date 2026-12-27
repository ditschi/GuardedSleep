@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.app.Application
import androidx.compose.foundation.background
import androidx.compose.foundation.layout.Box
import androidx.compose.material3.MaterialTheme
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.Modifier
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertCountEquals
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.runComposeUiTest
import androidx.test.core.app.ApplicationProvider
import kotlin.math.max
import kotlin.math.min
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.StatusBar
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.AppScheme
import org.guardedsleep.app.ui.theme.DayScheme
import org.guardedsleep.app.ui.theme.DuskScheme
import org.guardedsleep.app.ui.theme.EmberScheme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.guardedsleep.app.ui.theme.SafetyColors
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The parent bar (`connection-status` "Parent ambient bar", `ui-appearance` "Night mode never hides
 * safety signals"): connected it is a line on the scheme surface with the fixed green on its one
 * symbol; every other state keeps its filled safety colour. In every state the state is readable
 * without colour. The bar is found by `parent_bar` or by its former `status_bar`.
 */
class ParentBarTests : ShotBase() {
    private val bar = hasTestTag("parent_bar") or hasTestTag("status_bar")

    private fun ComposeUiTest.showIn(
        theme: Theme,
        scheme: AppScheme?,
        content: @Composable () -> Unit,
    ) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(theme, scheme = scheme, content = content)
        }
    }

    private fun SemanticsNodeInteraction.pixels() = captureToImage().toPixelMap()

    /** The background: the colour most pixels of the bar have (words and symbol are few). */
    private fun SemanticsNodeInteraction.background(): Color = dominantColor()

    /** The frame: a pixel on the left edge at half height, inside the 2 dp stroke. */
    private fun SemanticsNodeInteraction.frame(): Color {
        val image = pixels()
        return image[1, image.height / 2]
    }

    private fun argb(c: Color) = c.toArgb().toUInt().toString(16)

    private fun luminance(c: Color): Double {
        fun lin(v: Float) = if (v <= 0.03928f) v / 12.92 else Math.pow((v + 0.055) / 1.055, 2.4)
        return 0.2126 * lin(c.red) + 0.7152 * lin(c.green) + 0.0722 * lin(c.blue)
    }

    private fun contrast(a: Color, b: Color): Double {
        val hi = max(luminance(a), luminance(b))
        val lo = min(luminance(a), luminance(b))
        return (hi + 0.05) / (lo + 0.05)
    }

    /** The bar on the scheme surface, as the monitor shows it. */
    private fun ComposeUiTest.showOnSurface(
        theme: Theme,
        scheme: AppScheme?,
        surface: (Color) -> Unit = {},
        state: LinkUi = Connected,
    ) =
        showIn(theme, scheme) {
            val color = MaterialTheme.colorScheme.background
            surface(color)
            Box(Modifier.background(color)) { StatusBar(state, "Nursery") }
        }

    /** No frame, no fill, and the fixed green on the symbol. */
    private fun assertLineOnSurface(theme: Theme, scheme: AppScheme?) = runComposeUiTest {
        var surface = Color.Unspecified
        showOnSurface(theme, scheme, { surface = it })
        val node = onNode(bar)
        assertEquals("$scheme fill", argb(surface), argb(node.background()))
        assertEquals("$scheme frame", argb(surface), argb(node.frame()))
        assertTrue(
            "$scheme symbol",
            onNode(hasTestTag("parent_bar_symbol"), useUnmergedTree = true)
                .hasPixel(SafetyColors.ok),
        )
    }

    // spec: connection-status/normal-night
    @Test
    fun theConnectedBarIsALineOnTheSurfaceWithAGreenSymbol() = assertLineOnSurface(Theme.DARK, null)

    // spec: connection-status/green-in-every-scheme
    @Test
    fun theGreenSymbolIsTheSameInDuskAndDay() {
        assertLineOnSurface(Theme.DARK, AppScheme.DUSK)
        assertLineOnSurface(Theme.LIGHT, AppScheme.DAY)
    }

    // spec: ui-appearance/green-bar-at-night
    @Test fun theGreenSymbolStaysInNightMode() = assertLineOnSurface(Theme.DARK, AppScheme.EMBER)

    // spec: connection-status/not-connected-keeps-the-filled-bar-failure
    @Test
    fun atLevelOneTheBarKeepsItsFilledOrangeAndFrame() = runComposeUiTest {
        showOnSurface(Theme.DARK, null, state = link(LinkPhase.RECONNECTING, 1, 25_000))
        val node = onNode(bar)
        assertEquals(argb(SafetyColors.warnContainer), argb(node.background()))
        assertEquals(argb(SafetyColors.warn), argb(node.frame()))
    }

    // spec: connection-status/normal-night
    @Test
    fun theConnectedBarShowsOneStatusSymbol() = runComposeUiTest {
        showIn(Theme.DARK, null) { StatusBar(Connected, "Nursery") }
        onAllNodes(hasTestTag("parent_bar_symbol")).assertCountEquals(1)
    }

    // spec: connection-status/colour-blind-parent-at-the-bedside
    @Test
    fun theWordsOnTheSurfaceReadAtLeastSevenToOne() {
        for (scheme in listOf(DuskScheme, DayScheme, EmberScheme)) {
            assertTrue(contrast(scheme.onBackground, scheme.background) >= 7.0)
        }
    }

    // spec: connection-status/colour-blind-parent-at-the-bedside
    @Test
    fun theBarExposesTheStateAndTheWordWithoutColour() = runComposeUiTest {
        showIn(Theme.DARK, null) { StatusBar(Connected, "Nursery") }
        val node = onNode(hasTestTag("parent_bar")).fetchSemanticsNode()
        val state = node.config.getOrNull(SemanticsProperties.StateDescription)
        val word =
            ApplicationProvider.getApplicationContext<Application>()
                .getString(R.string.native_ui_status_connected)
        assertEquals(word, state)
        onNodeWithText("Connected · Nursery").assertExists()
    }
}
