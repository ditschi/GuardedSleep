package org.guardedsleep.app.pairing

import org.junit.Assert.assertEquals
import org.junit.Test
import uniffi.guardedsleep_core.maxSavedParentLinks

class BabyCapTest {
    // spec: pairing/babysitter-as-fifth-parent-device
    @Test
    fun theBabyCapIsTheCoresMaximumOfSavedParentLinks() {
        assertEquals(
            "the baby cap of RolePairings.CAPS must equal the core's MAX_SAVED_PARENT_LINKS",
            maxSavedParentLinks().toInt(),
            RolePairings.CAPS.baby.count,
        )
    }
}
