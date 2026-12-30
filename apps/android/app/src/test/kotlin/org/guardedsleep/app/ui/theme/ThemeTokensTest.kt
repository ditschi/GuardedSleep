@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui.theme

import androidx.compose.material3.ColorScheme
import androidx.compose.material3.MaterialTheme
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.luminance
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.runComposeUiTest
import kotlin.math.abs
import org.guardedsleep.app.ui.common.Tone
import org.guardedsleep.app.ui.common.container
import org.guardedsleep.app.ui.common.onContainer
import org.guardedsleep.app.ui.model.Theme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertSame
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** Token rules of `ui-appearance`: fixed safety colours and the contrast floors per scheme. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class ThemeTokensTest {
    private fun contrast(a: Color, b: Color): Double {
        val la = a.luminance().toDouble()
        val lb = b.luminance().toDouble()
        return (maxOf(la, lb) + 0.05) / (minOf(la, lb) + 0.05)
    }

    private fun ColorScheme.surfaces() = listOf(background, surface, surfaceContainer)

    @Test
    fun everySchemeProvidesTheSameSafetyColors() {
        val primaries = mutableSetOf<Color>()
        for (scheme in AppScheme.entries) {
            var provided: SafetyColors? = null
            var infoFill: Color? = null
            var infoContent: Color? = null
            var primary: Color? = null
            runComposeUiTest {
                setContent {
                    GuardedSleepTheme(Theme.DARK, scheme = scheme) {
                        provided = LocalSafetyColors.current
                        // Components read the provided value, not the object.
                        infoFill = Tone.INFO.container()
                        infoContent = Tone.INFO.onContainer()
                        primary = MaterialTheme.colorScheme.primary
                    }
                }
                waitForIdle()
            }
            assertSame("$scheme provides SafetyColors", SafetyColors, provided)
            assertEquals("$scheme info fill", SafetyColors.info, infoFill)
            assertEquals("$scheme info content", SafetyColors.onInfo, infoContent)
            primaries += primary!!
        }
        // The scheme did change what the composition provides; only the safety colours did not.
        assertEquals(AppScheme.entries.size, primaries.size)
    }

    @Test
    fun bodyTextReachesFourPointFiveInEveryScheme() {
        for (scheme in AppScheme.entries) {
            val cs = scheme.colorScheme()
            for (surface in cs.surfaces()) {
                assertTrue("$scheme onSurface", contrast(cs.onSurface, surface) >= 4.5)
                assertTrue(
                    "$scheme onSurfaceVariant",
                    contrast(cs.onSurfaceVariant, surface) >= 4.5,
                )
            }
            assertTrue("$scheme primary", contrast(cs.primary, cs.surfaceContainer) >= 4.5)
            assertTrue("$scheme onPrimary", contrast(cs.onPrimary, cs.primary) >= 4.5)
            assertTrue(
                "$scheme onPrimaryContainer",
                contrast(cs.onPrimaryContainer, cs.primaryContainer) >= 4.5,
            )
        }
    }

    @Test
    fun monitorTextReachesSevenInEveryScheme() {
        for (scheme in AppScheme.entries) {
            val cs = scheme.colorScheme()
            for (surface in cs.surfaces()) {
                assertTrue("$scheme onSurface", contrast(cs.onSurface, surface) >= 7.0)
            }
        }
    }

    @Test
    fun alertPalettesKeepTheirSlabTextLegible() {
        val palettes =
            listOf(
                SafetyColors.noise,
                SafetyColors.noConnection,
                SafetyColors.loudAlarm,
                SafetyColors.batteryCritical,
            )
        for (p in palettes) {
            assertTrue(contrast(p.onSlab, p.slab) >= 7.0)
            assertTrue(contrast(p.onBackground, p.background) >= 7.0)
        }
    }

    // spec: ui-appearance/kiosk-tokens
    @Test
    fun theDimKioskGreenAndOrangeAreSafetyTokensUnderTheCap() {
        val cap = Color(0xFF5A1414).luminance()
        for (c in listOf(SafetyColors.kioskOk, SafetyColors.kioskWarn)) {
            assertTrue("$c is brighter than #5A1414", c.luminance() <= cap)
            // Outside the schemes: no scheme colour equals a kiosk token.
            for (scheme in AppScheme.entries) {
                assertTrue("$scheme holds $c", c !in scheme.colorScheme().surfaces())
            }
        }
    }

    @Test
    fun dayStatusColoursReachSevenOnEveryDayBackground() = runComposeUiTest {
        var colors: AppColors? = null
        setContent {
            GuardedSleepTheme(Theme.LIGHT, scheme = AppScheme.DAY) {
                colors = LocalAppColors.current
            }
        }
        waitForIdle()
        val cs = AppScheme.DAY.colorScheme()
        val backgrounds =
            listOf(
                cs.background,
                cs.surfaceContainerLow,
                cs.surfaceContainer,
                cs.surfaceContainerHighest,
            )
        val c = colors!!
        for ((name, status) in listOf("ok" to c.ok, "warn" to c.warn, "bad" to c.bad)) {
            for (background in backgrounds) {
                val ratio = contrast(status, background)
                assertTrue("$name on $background is $ratio", ratio >= 7.0)
            }
        }
    }

    @Test
    fun solidInfoFillCarriesReadableContent() {
        assertTrue(contrast(SafetyColors.onInfo, SafetyColors.info) >= 7.0)
    }

    // spec: ui-appearance/dusk-tokens
    @Test
    fun duskUsesTheHorizontTokensWithinTheContrastFloors() {
        val dusk = AppScheme.DUSK.colorScheme()
        assertEquals(Color(0xFF0D0B16), dusk.background)
        assertEquals(Color(0xFFEDEAF6), dusk.onSurface)
        assertEquals(Color(0xFFB7A6F5), dusk.primary)
        for (scheme in listOf(AppScheme.DUSK, AppScheme.DAY)) {
            val cs = scheme.colorScheme()
            val surfaces =
                listOf(
                    cs.background,
                    cs.surface,
                    cs.surfaceVariant,
                    cs.surfaceContainerLow,
                    cs.surfaceContainer,
                    cs.surfaceContainerHigh,
                    cs.surfaceContainerHighest,
                )
            for (surface in surfaces) {
                assertTrue("$scheme state words", contrast(cs.onSurface, surface) >= 7.0)
                assertTrue("$scheme body", contrast(cs.onSurfaceVariant, surface) >= 4.5)
            }
            assertTrue("$scheme tertiary", contrast(cs.onTertiary, cs.tertiary) >= 4.5)
            assertTrue(
                "$scheme tertiaryContainer",
                contrast(cs.onTertiaryContainer, cs.tertiaryContainer) >= 4.5,
            )
            assertTrue(
                "$scheme secondaryContainer",
                contrast(cs.onSecondaryContainer, cs.secondaryContainer) >= 4.5,
            )
        }
    }

    // spec: ui-appearance/horizont-hues-keep-away-from-safety-hues
    @Test
    fun noSchemeColourLiesWithinTwentyDegreesOfASafetyHue() {
        for (scheme in listOf(AppScheme.DUSK, AppScheme.DAY)) {
            assertEquals(
                "$scheme",
                emptyList<String>(),
                nearSafetyHue(scheme.colorScheme().ownRoles()),
            )
        }
    }

    // spec: ui-appearance/a-scheme-colour-near-info-blue-failure
    @Test
    fun aSchemeColourNearInfoBlueFailsTheCheck() {
        // Hue 200 degrees, 13 from info (213).
        val roles = AppScheme.DUSK.colorScheme().ownRoles() + ("added" to Color(0xFF0088CC))
        assertEquals(listOf("added: info"), nearSafetyHue(roles))
    }

    /** The colours the schemes set themselves; the error roles are safety colours. */
    private fun ColorScheme.ownRoles(): Map<String, Color> =
        mapOf(
            "primary" to primary,
            "onPrimary" to onPrimary,
            "primaryContainer" to primaryContainer,
            "onPrimaryContainer" to onPrimaryContainer,
            "secondary" to secondary,
            "onSecondary" to onSecondary,
            "secondaryContainer" to secondaryContainer,
            "onSecondaryContainer" to onSecondaryContainer,
            "tertiary" to tertiary,
            "onTertiary" to onTertiary,
            "tertiaryContainer" to tertiaryContainer,
            "onTertiaryContainer" to onTertiaryContainer,
            "background" to background,
            "onBackground" to onBackground,
            "surface" to surface,
            "onSurface" to onSurface,
            "surfaceVariant" to surfaceVariant,
            "onSurfaceVariant" to onSurfaceVariant,
            "surfaceContainerLow" to surfaceContainerLow,
            "surfaceContainer" to surfaceContainer,
            "surfaceContainerHigh" to surfaceContainerHigh,
            "surfaceContainerHighest" to surfaceContainerHighest,
            "outline" to outline,
            "outlineVariant" to outlineVariant,
            "scrim" to scrim,
        )

    /**
     * "role: safety name" for every colour within 20 degrees of a safety hue; greys have no hue.
     */
    private fun nearSafetyHue(roles: Map<String, Color>): List<String> =
        roles.flatMap { (role, c) ->
            val max = maxOf(c.red, c.green, c.blue)
            val chroma = max - minOf(c.red, c.green, c.blue)
            if (chroma < 4f / 255f) return@flatMap emptyList()
            val sector =
                when (max) {
                    c.red -> (c.green - c.blue) / chroma
                    c.green -> 2f + (c.blue - c.red) / chroma
                    else -> 4f + (c.red - c.green) / chroma
                }
            val hue = (sector * 60f + 360f) % 360f
            SAFETY_HUES.filterValues { abs((hue - it + 540f) % 360f - 180f) < 20f }
                .keys
                .map { "$role: $it" }
        }

    private companion object {
        val SAFETY_HUES =
            mapOf("info" to 213f, "warning" to 25f, "alert" to 5f, "caution" to 45f, "ok" to 146f)
    }
}
