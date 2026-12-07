package org.guardedsleep.app.net

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The one address rule of cleartext (add-offline-lan design "Android cleartext"). It mirrors the
 * invite grammar of the core (`crates/guardedsleep-core/src/invite/address.rs`):
 * `Ipv4Addr::is_private` and the IPv6 unique-local range `fc00::/7`, strict literal syntax, nothing
 * resolved.
 */
class PrivateAddressCheckTest {
    private fun admits(vararg hosts: String) = hosts.forEach {
        assertTrue("should admit $it", PrivateAddressCheck.isPrivateLiteral(it))
    }

    private fun refuses(vararg hosts: String) = hosts.forEach {
        assertFalse("should refuse $it", PrivateAddressCheck.isPrivateLiteral(it))
    }

    @Test
    fun admitsRfc1918() {
        admits("10.0.0.1", "10.255.255.255", "172.16.0.1", "172.31.255.254", "192.168.1.20")
    }

    @Test
    fun refusesAddressesNextToRfc1918() {
        refuses("9.255.255.255", "11.0.0.1", "172.15.255.255", "172.32.0.1", "192.167.1.1")
        refuses("192.169.0.1", "8.8.8.8", "1.1.1.1")
    }

    @Test
    fun refusesLinkLocalCgnatLoopbackAndUnspecified() {
        refuses("169.254.1.1", "100.64.0.1", "100.127.255.254", "127.0.0.1", "127.255.255.254")
        refuses("0.0.0.0", "255.255.255.255", "[::1]", "::1", "::")
        refuses("fe80::1", "[fe80::1]", "febf::1")
    }

    // The Rust rule is fc00::/7: both the fc00::/8 and the fd00::/8 half are admitted.
    @Test
    fun admitsBothHalvesOfUniqueLocal() {
        admits("fd00::1", "fc00::1", "fdff:ffff::1", "[fd12:3456:789a::1]", "FD00::1")
        refuses("fb00::1", "fe00::1", "fc::1", "2001:db8::1")
    }

    // The Rust rule reads the first segment only, so an IPv4-mapped address is never unique-local.
    @Test
    fun refusesIpv4MappedEvenWhenThePrivateAddressIsEmbedded() {
        refuses("::ffff:8.8.8.8", "::ffff:10.0.0.1", "::ffff:192.168.1.1", "::10.0.0.1")
    }

    @Test
    fun refusesNat64() {
        refuses("64:ff9b::8.8.8.8", "64:ff9b::a00:1", "64:ff9b::10.0.0.1")
    }

    @Test
    fun refusesNonCanonicalIpv4Forms() {
        refuses("167772161", "012.0.0.1", "0x0a.0.0.1", "10.1", "10.0.1", "10.0.0.1.1")
        refuses("10.0.0.256", "10.0.0.-1", "10.0.0.+1", "010.0.0.1", "10.0.0.01", "1e1.0.0.1")
        refuses("0xc0.0xa8.0x01.0x01", "3232235777", "10.0.0.1.", ".10.0.0.1")
    }

    @Test
    fun refusesZoneIdsAndMalformedIpv6() {
        refuses("fd00::1%wlan0", "fd00::1%1", "[fd00::1%wlan0]")
        refuses(":::", "fd00:::1", "fd00::1::2", "fd00:1:2:3:4:5:6:7:8", "fd00::12345")
        refuses("fd00::g", "[fd00::1", "fd00::1]", "[[fd00::1]]", "fd00::1:")
        refuses("fd00:1:2:3:4:5:6", "fd00::1.2.3", "fd00::1.2.3.4.5", "fd00::01.2.3.4")
    }

    @Test
    fun refusesHostNamesWithoutResolvingThem() {
        refuses("localhost", "router.local", "example.com", "192.168.1.1.nip.io", "fd00")
        refuses("", " ", "10.0.0.1 ", " 10.0.0.1", "10.0.0.1\n", "a@10.0.0.1", "10.0.0.1:80")
    }
}
