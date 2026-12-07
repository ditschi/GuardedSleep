package org.guardedsleep.app.outputs

import java.net.InetAddress
import org.junit.Assert.assertEquals
import org.junit.Test

/** The save-time check of the `AlertOutput` policy. */
class DestinationPolicyTest {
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
