package org.guardedsleep.app

import java.net.Inet6Address
import java.net.InetAddress
import org.guardedsleep.app.outputs.AddressClass
import org.guardedsleep.app.outputs.DestinationPolicy
import org.guardedsleep.app.outputs.RefusalReason
import org.guardedsleep.app.outputs.SaveResult
import org.junit.Assert.assertEquals
import org.junit.Test

/** Table test of the D2 address classes and the save-time check of the `AlertOutput` policy. */
class AddressClassTest {
    private fun cls(literal: String) = AddressClass.of(InetAddress.getByName(literal))

    private fun scoped(literal: String): InetAddress =
        Inet6Address.getByAddress(null, InetAddress.getByName(literal).address, 3)

    private val names =
        mapOf(
            "homeassistant.local" to listOf("192.168.1.20"),
            "ha.tail1234.ts.net" to listOf("100.101.102.103"),
            "my-ha.example.org" to listOf("203.0.113.7"),
            "mixed.example.org" to listOf("192.168.1.20", "203.0.113.7"),
        )

    private val policy = DestinationPolicy { host ->
        (names[host] ?: error("no such host")).map { InetAddress.getByName(it) }
    }

    // A resolver that must not be called: literals are classified without a lookup.
    private val literalOnly = DestinationPolicy { error("literal must not be resolved") }

    @Test
    fun ipv4_ranges_are_classified_by_bytes() {
        assertEquals(AddressClass.Private, cls("10.0.0.1"))
        assertEquals(AddressClass.Private, cls("172.16.0.1"))
        assertEquals(AddressClass.Private, cls("172.31.255.254"))
        assertEquals(AddressClass.Internet, cls("172.32.0.1"))
        assertEquals(AddressClass.Private, cls("192.168.1.20"))
        assertEquals(AddressClass.Shared, cls("100.64.0.1"))
        assertEquals(AddressClass.Shared, cls("100.127.255.254"))
        assertEquals(AddressClass.Internet, cls("100.128.0.1"))
        assertEquals(AddressClass.LinkLocal, cls("169.254.10.10"))
        assertEquals(AddressClass.Internet, cls("8.8.8.8"))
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
            )) assertEquals(a, AddressClass.Refused, cls(a))
        for (a in listOf("240.0.0.1", "255.255.255.255")) assertEquals(
            a,
            AddressClass.Refused,
            cls(a),
        )
    }

    @Test
    fun documentation_ranges_are_internet() {
        for (a in listOf("192.0.2.1", "198.51.100.1", "203.0.113.1")) assertEquals(
            a,
            AddressClass.Internet,
            cls(a),
        )
    }

    @Test
    fun ipv6_classes() {
        assertEquals(AddressClass.Ula, cls("fd12:3456::10"))
        assertEquals(AddressClass.Ula, cls("fc00::1"))
        assertEquals(AddressClass.Refused, cls("::"))
        assertEquals(AddressClass.Refused, cls("::1"))
        assertEquals(AddressClass.Refused, cls("ff02::1"))
        assertEquals(AddressClass.Refused, cls("fec0::1"))
        assertEquals(AddressClass.Internet, cls("2606:4700::1111"))
    }

    @Test
    fun ipv6_link_local_needs_a_scope_id() {
        assertEquals(AddressClass.LinkLocal, AddressClass.of(scoped("fe80::1")))
        assertEquals(AddressClass.Refused, cls("fe80::1"))
    }

    @Test
    fun ipv4_mapped_addresses_take_the_class_of_the_ipv4_address() {
        assertEquals(AddressClass.Private, AddressClass.of(mapped(192, 168, 1, 20)))
        assertEquals(AddressClass.Refused, AddressClass.of(mapped(127, 0, 0, 1)))
        assertEquals(AddressClass.Internet, AddressClass.of(mapped(8, 8, 8, 8)))
    }

    @Test
    fun translation_and_tunnel_prefixes_are_internet() {
        for (a in
            listOf(
                "64:ff9b::c0a8:0114",
                "64:ff9b:1::1",
                "2002:c0a8:0114::1",
                "2001:0:4136:e378::1",
            )) assertEquals(a, AddressClass.Internet, cls(a))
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

    @Test
    fun private_address_allowed_in_clear() {
        // spec: alert-outputs/private-address-allowed-in-clear
        assertEquals(SaveResult.Saved, literalOnly.check("http://192.168.1.20:8123/api/webhook/gs"))
    }

    @Test
    fun local_host_name_allowed_in_clear() {
        // spec: alert-outputs/local-host-name-allowed-in-clear
        assertEquals(
            SaveResult.Saved,
            policy.check("http://homeassistant.local:8123/api/webhook/gs"),
        )
    }

    @Test
    fun ula_broker_allowed_in_clear() {
        // spec: alert-outputs/ula-broker-allowed-in-clear
        assertEquals(SaveResult.Saved, literalOnly.check("mqtt://[fd12:3456::10]:1883"))
    }

    @Test
    fun tailscale_address_counts_as_local() {
        // spec: alert-outputs/tailscale-address-counts-as-local
        assertEquals(
            SaveResult.Saved,
            literalOnly.check("http://100.101.102.103:8123/api/webhook/gs"),
        )
    }

    @Test
    fun tailscale_name_counts_as_local() {
        // spec: alert-outputs/tailscale-name-counts-as-local
        assertEquals(
            SaveResult.Saved,
            policy.check("http://ha.tail1234.ts.net:8123/api/webhook/gs"),
        )
    }

    @Test
    fun internet_destination_over_https_after_the_warning() {
        // spec: alert-outputs/internet-destination-over-https-after-the-warning
        val url = "https://my-ha.example.org/api/webhook/gs"
        assertEquals(SaveResult.NeedsWarning("my-ha.example.org"), policy.check(url))
        assertEquals(SaveResult.Saved, policy.check(url, setOf("my-ha.example.org")))
    }

    @Test
    fun internet_destination_in_clear_refused() {
        // spec: alert-outputs/internet-destination-in-clear-refused-failure
        assertEquals(
            SaveResult.Refused(RefusalReason.InternetInClear),
            policy.check("http://my-ha.example.org/api/webhook/gs"),
        )
        assertEquals(
            SaveResult.Refused(RefusalReason.InternetInClear),
            policy.check("mqtt://my-ha.example.org:1883"),
        )
    }

    @Test
    fun loopback_refused() {
        // spec: alert-outputs/loopback-refused-failure
        assertEquals(
            SaveResult.Refused(RefusalReason.Loopback),
            literalOnly.check("http://127.0.0.1:8080/hook"),
        )
        assertEquals(
            SaveResult.Refused(RefusalReason.Loopback),
            literalOnly.check("https://[::1]:8443/hook"),
        )
    }

    @Test
    fun a_name_is_local_only_when_every_address_is_local() {
        assertEquals(
            SaveResult.Refused(RefusalReason.InternetInClear),
            policy.check("http://mixed.example.org/hook"),
        )
    }

    @Test
    fun an_unresolvable_name_is_not_reachable() {
        assertEquals(
            SaveResult.Refused(RefusalReason.NotReachable),
            policy.check("http://nowhere.example.org/hook"),
        )
    }

    @Test
    fun the_url_parser_rejects_userinfo_backslashes_and_bad_ports() {
        for (u in
            listOf(
                "http://192.168.1.20@evil.com/hook",
                "http://someone@192.168.1.20/hook",
                "http://192.168.1.20\\@evil.com/hook",
                "http://192.168.1.20:80a/hook",
                "http://192.168.1.20:99999/hook",
                "http://2130706433/hook",
                "http://0x7f.1/hook",
                "ftp://192.168.1.20/hook",
                "192.168.1.20",
            )) assertEquals(u, SaveResult.Refused(RefusalReason.InvalidUrl), literalOnly.check(u))
    }
}
