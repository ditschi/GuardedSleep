@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.app.Application
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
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
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.theme.AppScheme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.guardedsleep.app.ui.theme.SafetyColors
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The green parent bar (`connection-status` "Parent ambient bar", `ui-appearance` "Night mode never
 * hides safety signals"): frame and background come from the fixed safety colours in every scheme,
 * one symbol, and the state is readable without colour. The bar is found by `parent_bar` (the new
 * id) or by its former `status_bar`, so the colour checks fail on the colour, not on the id.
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
    private fun SemanticsNodeInteraction.background(): Color {
        val image = pixels()
        val counts = HashMap<Int, Int>()
        for (x in 0 until image.width) {
            for (y in 0 until image.height) counts.merge(image[x, y].toArgb(), 1, Int::plus)
        }
        return Color(counts.maxByOrNull { it.value }!!.key)
    }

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

    // spec: connection-status/normal-night
    @Test
    fun theConnectedBarHasTheGreenFrameAndBackgroundFromTheSafetyColours() = runComposeUiTest {
        showIn(Theme.DARK, null) { StatusBar(Connected, "Nursery") }
        val node = onNode(bar)
        assertEquals(argb(SafetyColors.okContainer), argb(node.background()))
        assertEquals(argb(SafetyColors.ok), argb(node.frame()))
    }

    // spec: connection-status/green-in-every-scheme
    @Test
    fun theGreenIsTheSameInDuskDayAndNightMode() {
        val schemes =
            listOf(
                Theme.DARK to AppScheme.DUSK,
                Theme.LIGHT to AppScheme.DAY,
                Theme.DARK to AppScheme.EMBER,
            )
        for ((theme, scheme) in schemes) {
            runComposeUiTest {
                showIn(theme, scheme) { StatusBar(Connected, "Nursery") }
                val node = onNode(bar)
                assertEquals("$scheme", argb(SafetyColors.okContainer), argb(node.background()))
                assertEquals("$scheme", argb(SafetyColors.ok), argb(node.frame()))
            }
        }
    }

    // spec: connection-status/normal-night
    @Test
    fun theConnectedBarShowsOneStatusSymbol() = runComposeUiTest {
        showIn(Theme.DARK, null) { StatusBar(Connected, "Nursery") }
        onAllNodes(hasTestTag("parent_bar_symbol")).assertCountEquals(1)
    }

    // spec: connection-status/colour-blind-parent-at-the-bedside
    @Test
    fun theWordsOnTheGreenReadAtLeastSevenToOne() {
        assertTrue(contrast(SafetyColors.ok, SafetyColors.okContainer) >= 7.0)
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
