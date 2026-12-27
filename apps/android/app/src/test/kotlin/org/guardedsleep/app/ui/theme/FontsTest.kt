package org.guardedsleep.app.ui.theme

import org.guardedsleep.app.R
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Test

class FontsTest {
    // spec: ui-appearance/headline-and-running-text
    @Test
    fun bundlesTheTwoTypefacesAndNoOther() {
        val bundled = R.font::class.java.fields.map { it.name }.toSet()
        assertEquals(
            setOf(
                "atkinson_hyperlegible_next_regular",
                "atkinson_hyperlegible_next_medium",
                "atkinson_hyperlegible_next_semibold",
                "atkinson_hyperlegible_next_bold",
                "bricolage_grotesque_bold",
                "bricolage_grotesque_extrabold",
            ),
            bundled,
        )
    }

    // spec: ui-appearance/headline-and-running-text
    @Test
    fun headlinesAndCountersUseTheHeadlineFaceRunningTextTheBodyFace() {
        val type = appTypography()
        val headline = type.headlineMedium.fontFamily
        val body = type.bodyLarge.fontFamily
        assertNotEquals(body, headline)
        listOf(type.displayMedium, type.displaySmall, type.headlineSmall, type.titleLarge).forEach {
            assertEquals(headline, it.fontFamily)
        }
        listOf(type.titleMedium, type.bodyMedium, type.bodySmall, type.labelSmall).forEach {
            assertEquals(body, it.fontFamily)
        }
        assertEquals("tnum", type.displayMedium.fontFeatureSettings)
    }
}
