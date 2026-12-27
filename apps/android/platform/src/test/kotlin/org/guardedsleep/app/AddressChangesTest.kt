package org.guardedsleep.app

import java.net.InetAddress
import org.guardedsleep.app.service.AddressChanges
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Route, DNS and lifetime reports of a network must not reach the LAN listener. */
class AddressChangesTest {
    private val changes = AddressChanges()

    private fun set(vararg hosts: String) = hosts.map { InetAddress.getByName(it) }.toSet()

    @Test
    fun theFirstReportOfANetworkAndEveryOtherSetAreChanges() {
        assertTrue(changes.changed("wifi", set("192.168.1.20")))
        assertTrue(changes.changed("wifi", set("192.168.1.20", "fd00::1")))
        assertTrue(changes.changed("wifi", set()))
    }

    @Test
    fun theSameSetAgainIsNoChange() {
        changes.changed("wifi", set("192.168.1.20", "fd00::1"))
        assertFalse(changes.changed("wifi", set("fd00::1", "192.168.1.20")))
    }

    @Test
    fun anotherNetworkWithTheSameSetIsAChange() {
        changes.changed("wifi", set("192.168.1.20"))
        assertTrue(changes.changed("other", set("192.168.1.20")))
    }
}
