package org.guardedsleep.app.net

import java.net.Inet6Address
import java.net.InetAddress
import org.junit.Assert.assertEquals
import org.junit.Test

/** Table test of the D2 address classes, on the raw bytes of an address. */
class AddressClassifierTest {
    private fun cls(literal: String) = AddressClassifier.classify(InetAddress.getByName(literal))

    private fun scoped(literal: String): InetAddress =
        Inet6Address.getByAddress(null, InetAddress.getByName(literal).address, 3)

    @Test
    fun ipv4_ranges_are_classified_by_bytes() {
        assertEquals(HostClass.Private, cls("10.0.0.1"))
        assertEquals(HostClass.Private, cls("172.16.0.1"))
        assertEquals(HostClass.Private, cls("172.31.255.254"))
        assertEquals(HostClass.Internet, cls("172.32.0.1"))
        assertEquals(HostClass.Private, cls("192.168.1.20"))
        assertEquals(HostClass.Shared, cls("100.64.0.1"))
        assertEquals(HostClass.Shared, cls("100.127.255.254"))
        assertEquals(HostClass.Internet, cls("100.128.0.1"))
        assertEquals(HostClass.LinkLocal, cls("169.254.10.10"))
        assertEquals(HostClass.Internet, cls("8.8.8.8"))
    }

    @Test
    fun ipv4_unspecified_loopback_multicast_reserved_and_broadcast_are_refused() {
        for (a in
            listOf(
                "0.0.0.0",
                "0.1.2.3",
                "127.0.0.1",
                "127.255.0.9",
                "224.0.0.1",
                "239.1.1.1",
            )) assertEquals(a, HostClass.Refused, cls(a))
        for (a in listOf("240.0.0.1", "255.255.255.255")) assertEquals(
            a,
            HostClass.Refused,
            cls(a),
        )
    }

    @Test
    fun documentation_ranges_are_internet() {
        for (a in listOf("192.0.2.1", "198.51.100.1", "203.0.113.1")) assertEquals(
            a,
            HostClass.Internet,
            cls(a),
        )
    }

    @Test
    fun ipv6_classes() {
        assertEquals(HostClass.Ula, cls("fd12:3456::10"))
        assertEquals(HostClass.Ula, cls("fc00::1"))
        assertEquals(HostClass.Refused, cls("::"))
        assertEquals(HostClass.Refused, cls("::1"))
        assertEquals(HostClass.Refused, cls("ff02::1"))
        assertEquals(HostClass.Refused, cls("fec0::1"))
        assertEquals(HostClass.Internet, cls("2606:4700::1111"))
    }

    @Test
    fun ipv6_link_local_needs_a_scope_id() {
        assertEquals(HostClass.LinkLocal, AddressClassifier.classify(scoped("fe80::1")))
        assertEquals(HostClass.Refused, cls("fe80::1"))
    }

    @Test
    fun ipv4_mapped_addresses_take_the_class_of_the_ipv4_address() {
        assertEquals(HostClass.Private, AddressClassifier.classify(mapped(192, 168, 1, 20)))
        assertEquals(HostClass.Refused, AddressClassifier.classify(mapped(127, 0, 0, 1)))
        assertEquals(HostClass.Internet, AddressClassifier.classify(mapped(8, 8, 8, 8)))
    }

    @Test
    fun translation_and_tunnel_prefixes_are_internet() {
        for (a in
            listOf(
                "64:ff9b::c0a8:0114",
                "64:ff9b:1::1",
                "2002:c0a8:0114::1",
                "2001:0:4136:e378::1",
            )) assertEquals(a, HostClass.Internet, cls(a))
    }

    private fun mapped(a: Int, b: Int, c: Int, d: Int): InetAddress {
        val bytes = ByteArray(16)
        bytes[10] = -1
        bytes[11] = -1
        bytes[12] = a.toByte()
        bytes[13] = b.toByte()
        bytes[14] = c.toByte()
        bytes[15] = d.toByte()
        // Inet6Address.getByAddress keeps the 16 bytes, unlike getByName, which collapses to IPv4.
        return Inet6Address.getByAddress(null, bytes, -1)
    }
}
