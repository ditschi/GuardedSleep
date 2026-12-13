package org.guardedsleep.app.ui

import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.noiseSettingsView
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The noise part of the Settings list as a model (`audio-monitoring` hold hint and tail). */
class NoiseSettingsViewTest {
    // spec: audio-monitoring/hold-of-1-second-shows-a-hint
    @Test
    fun theHintShowsAtOneSecondAndBelowAndForNoLongerHold() {
        fun hint(hold: Int) =
            noiseSettingsView(Role.BABY, SettingsState(holdSeconds = hold)).moreAlertsHint
        assertTrue(hint(0))
        assertTrue(hint(1))
        assertFalse(hint(2))
    }

    // spec: device-setup/audio-tail-in-the-settings-list
    @Test
    fun theParentGetsNoTailChoices() {
        val view = noiseSettingsView(Role.PARENT, SettingsState())
        assertNull(view.tailChoices)
        assertNull(view.tailSelected)
        assertEquals(listOf(1, 2, 3, 5, 10, 15), view.holdChoices)
    }
}
