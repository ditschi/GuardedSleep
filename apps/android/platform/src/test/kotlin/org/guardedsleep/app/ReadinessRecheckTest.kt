package org.guardedsleep.app

import org.guardedsleep.app.link.ReadinessProvider
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Test

/** Task 6.8: changing "Alert output" re-runs the parent readiness check at once. */
class ReadinessRecheckTest : LinkHarness() {
    @Test
    fun changingTheAlertOutputRechecksReadinessAtOnce() {
        lateinit var current: () -> AlertOutput
        val provider = ReadinessProvider {
            // Headphones are plugged in; the rule reports them only for the system default.
            if (current() == AlertOutput.DEFAULT) listOf(ReadinessIssue.HEADPHONES_CONNECTED)
            else emptyList()
        }
        val parent = unit("recheck", Role.PARENT, UnitOptions(readiness = provider))
        current = { parent.controller.settings.value.alertOutput }
        parent.controller.refreshReadiness()
        assertEquals(
            listOf(ReadinessIssue.HEADPHONES_CONNECTED),
            parent.controller.parent.value.readiness,
        )
        parent.controller.updateSettings { it.copy(alertOutput = AlertOutput.SPEAKER_ONLY) }
        assertEquals(emptyList<ReadinessIssue>(), parent.controller.parent.value.readiness)
    }
}
