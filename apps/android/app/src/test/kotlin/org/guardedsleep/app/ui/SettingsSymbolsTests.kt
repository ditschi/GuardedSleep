@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsMatcher
import androidx.compose.ui.test.assert
import androidx.compose.ui.test.assertHeightIsAtLeast
import androidx.compose.ui.test.assertWidthIsAtLeast
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.screens.SymbolGlyph
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * `redesign-horizon-ui` slice 9 (`ui-appearance`): every row of the Settings list starts with a
 * decorative symbol of at least 20 dp; the order of the rows does not change.
 */
class SettingsSymbolsTests : ShotBase() {
    private val parentRows =
        listOf(
            "settings_row_alerts",
            "settings_row_display",
            "settings_row_open_at_start",
            "settings_row_check_setup",
            "settings_row_language",
            "settings_row_about",
            "settings_row_advanced",
            "settings_device_name",
        )
    private val babyRows =
        listOf(
            "settings_row_detection",
            "settings_row_silence",
            "settings_row_talk",
            "settings_row_open_at_start",
            "settings_row_check_setup",
            "settings_row_language",
            "settings_row_about",
            "settings_row_advanced",
            "settings_device_name",
        )

    private fun AndroidComposeUiTest<ComponentActivity>.openSettings(c: FakeAppController) {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
        }
        waitForIdle()
        onNodeWithTag("settings_gear").performClick()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.assertSymbols(rows: List<String>) {
        var lastTop = (-1).dp
        rows.forEach { row ->
            onNodeWithTag(row).performScrollTo()
            onNodeWithTag("${row}_symbol", useUnmergedTree = true)
                .assertWidthIsAtLeast(20.dp)
                .assertHeightIsAtLeast(20.dp)
                // Decorative: no description that would be read out with the row.
                .assert(
                    SemanticsMatcher("has no content description") {
                        SemanticsProperties.ContentDescription !in it.config
                    }
                )
        }
        // The language row shows a globe, not the "more" dots.
        onNodeWithTag("settings_row_language_symbol", useUnmergedTree = true)
            .assert(SemanticsMatcher.expectValue(SymbolGlyph, Glyph.GLOBE))
        // Order, read after all rows were visited: unscrolled bounds are relative to the root.
        rows.forEach { row ->
            val top = onNodeWithTag(row).getUnclippedBoundsInRoot().top
            assertEquals("$row is below the row before it", true, top > lastTop)
            lastTop = top
        }
    }

    // spec: ui-appearance/parent-settings-list
    @Test
    fun everyParentRowStartsWithASymbol() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = twoConnectionsApp))
            assertSymbols(parentRows)
        }

    // spec: ui-appearance/parent-settings-list
    @Test
    fun everyBabyRowStartsWithASymbol() =
        runAndroidComposeUiTest<ComponentActivity> {
            openSettings(FakeAppController(app = BabyApp.copy(permissionsIntroDone = true)))
            assertSymbols(babyRows)
        }
}
