package org.guardedsleep.app.journey

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `parent-adjusts-sensitivity`: a real parent phone changes its own gate and the baby phone lists
 * it (real controllers and cores, [TestPhones]). Writes `BabyMonitorState.parentGates` and
 * `thresholdIsDefault` for the writer check.
 */
class ParentGateJourneyTest : JourneyHost() {
    @Test
    fun theBabyListsTheGateTheParentChangedForItself() {
        firstRunAndPair()

        phones.parent.requestNoiseGate(0.2, 4_000L)
        stepUntil("the baby lists the parent's own gate", timeoutMs = 30_000) {
            phones.baby.baby.value.parentGates.isNotEmpty()
        }

        val gate = phones.baby.baby.value.parentGates.single()
        assertTrue("the parent set it itself", gate.ownSetting)
        assertEquals(4, gate.values.holdSeconds)
    }
}
