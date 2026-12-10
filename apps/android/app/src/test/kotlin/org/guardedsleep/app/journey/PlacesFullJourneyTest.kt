package org.guardedsleep.app.journey

import org.guardedsleep.app.fixtures.TestPhonesDriver
import org.guardedsleep.app.ui.model.LinkPhase
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * `baby-hub-five-parents`, places full: mum and dad listen, mum opens a rejoin window and grandma's
 * phone, the one on screen, is told that she is not listening. Three parent phones, one baby; the
 * screens are found by test tag.
 */
class PlacesFullJourneyTest : JourneyHost() {
    override val parentCount = 3

    // spec: connection-status/grandma-is-told-she-is-not-listening
    // spec: connection-status/after-ok
    @Test
    fun grandmaIsToldShesNotListeningAndOkReturnsHome() {
        TestPhonesDriver(phones).pairAndConnectAll()
        val (mum, dad, grandma) = phones.parents
        grandma.stopMonitoring()
        phones.baby.stopMonitoring()
        phones.baby.startMonitoring()
        listOf(mum, dad).forEach {
            it.stopMonitoring()
            it.startMonitoring()
        }
        stepUntil("mum and dad connected", timeoutMs = 120_000, stepMs = 500) {
            mum.parent.value.link.phase == LinkPhase.CONNECTED &&
                dad.parent.value.link.phase == LinkPhase.CONNECTED
        }
        // The join window is over.
        step(5 * 60_000L)
        mum.letAnotherParentJoin()
        showParent(2)

        grandma.startMonitoring()
        awaitShown(Device.PARENT, "parent_places_full_screen")
        assertTrue(grandma.parent.value.placesFull)
        assertNotShown(Device.PARENT, "parent_monitor")

        tap(Device.PARENT, "parent_places_full_ok")
        awaitGone(Device.PARENT, "parent_places_full_screen")
        assertFalse(grandma.parent.value.placesFull)
        assertShown(Device.PARENT, "home")
    }
}
