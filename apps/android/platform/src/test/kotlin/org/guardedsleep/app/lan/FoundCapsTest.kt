package org.guardedsleep.app.lan

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** The limits on a rogue advertiser's discovery answers (`add-offline-lan` 2.3). */
class FoundCapsTest {
    // spec: offline-lan/fake-responder-floods-discovery
    @Test
    fun aServiceNameIsResolvedOncePerBrowse() {
        val caps = FoundCaps()
        assertTrue(caps.firstSighting("a"))
        assertFalse(caps.firstSighting("a"))
        caps.reset()
        assertTrue(caps.firstSighting("a"))
    }

    // spec: offline-lan/fake-responder-floods-discovery
    @Test
    fun theQueueAndTheAddressesPerServiceAreBounded() {
        val caps = FoundCaps()
        assertTrue(caps.hasQueueRoom(FoundCaps.MAX_PENDING - 1))
        assertFalse(caps.hasQueueRoom(FoundCaps.MAX_PENDING))
        assertEquals(listOf(1, 2, 3, 4), caps.addresses((1..40).toList()))
    }
}
