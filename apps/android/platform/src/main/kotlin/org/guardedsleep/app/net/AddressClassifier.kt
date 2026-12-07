package org.guardedsleep.app.net

import java.net.Inet6Address
import java.net.InetAddress

/** Class of an address for the two policies that share this classifier. */
enum class HostClass {
    Private,
    Shared,
    LinkLocal,
    Ula,
    Internet,
    Refused;

    /** "Home network" under the `AlertOutput` policy (add-local-alert-outputs D2). */
    val isLocal: Boolean
        get() = this == Private || this == Shared || this == LinkLocal || this == Ula

    /** What `LanOnly` accepts in clear text: RFC 1918 and unique-local only. */
    val isLanOnly: Boolean
        get() = this == Private || this == Ula
}

/** The raw bytes of an address, 4 for IPv4 and 16 for IPv6, as unsigned values. */
private class RawAddress(val bytes: List<Int>) {
    /** The first 16-bit segment of an IPv6 address. */
    val first16: Int
        get() = (bytes[0] shl BYTE_BITS) or bytes[1]

    val isMappedV4: Boolean
        get() = bytes.take(MAPPED_PREFIX).all { it == 0 } && bytes[10] == BYTE && bytes[11] == BYTE

    /** `::`, `::1` and the deprecated IPv4-compatible `::a.b.c.d`, or multicast `ff00::/8`. */
    val isUnusableV6: Boolean
        get() = bytes.take(V6_PREFIX).all { it == 0 } || bytes[0] == BYTE

    fun tail(): RawAddress = RawAddress(bytes.drop(V6_PREFIX))

    private companion object {
        const val BYTE = 0xff
        const val BYTE_BITS = 8
        const val MAPPED_PREFIX = 10
        const val V6_PREFIX = 12
    }
}

/**
 * Classifies an address by its raw bytes, never by a string (add-local-alert-outputs D2). The two
 * range predicates are shared with the strict literal parser of [PrivateAddressCheck] (add-offline-
 * lan), so `LanOnly` and `AlertOutput` use one rule for RFC 1918 and unique-local addresses.
 */
object AddressClassifier {
    fun classify(address: InetAddress): HostClass {
        val raw = RawAddress(address.address.map { it.toInt() and BYTE_MASK })
        return when (raw.bytes.size) {
            IPV4_BYTES -> classifyV4(raw)
            IPV6_BYTES -> classifyV6(raw, address)
            else -> HostClass.Refused
        }
    }

    internal fun isRfc1918(a: Int, b: Int) =
        a == 10 || (a == 172 && b in 16..31) || (a == 192 && b == 168)

    internal fun isUniqueLocal(first16: Int) = first16 and ULA_MASK == ULA_BITS

    private fun classifyV4(raw: RawAddress): HostClass {
        val (a, b) = raw.bytes
        return when {
            a !in 1 until MULTICAST_A || a == LOOPBACK_A -> HostClass.Refused
            isRfc1918(a, b) -> HostClass.Private
            a == 100 && (b and CGNAT_MASK) == CGNAT_BITS -> HostClass.Shared
            a == 169 && b == 254 -> HostClass.LinkLocal
            else -> HostClass.Internet
        }
    }

    private fun classifyV6(raw: RawAddress, address: InetAddress): HostClass {
        val first = raw.first16
        return when {
            raw.isMappedV4 -> classifyV4(raw.tail())
            raw.isUnusableV6 -> HostClass.Refused
            first and PREFIX_10 == LINK_LOCAL_V6 -> scopedLinkLocal(address)
            first and PREFIX_10 == SITE_LOCAL_V6 -> HostClass.Refused
            isUniqueLocal(first) -> HostClass.Ula
            else -> HostClass.Internet
        }
    }

    // Link-local is usable only with a scope id: it names the interface.
    private fun scopedLinkLocal(address: InetAddress): HostClass =
        if (address is Inet6Address && address.scopeId > 0) HostClass.LinkLocal
        else HostClass.Refused

    private const val IPV4_BYTES = 4
    private const val IPV6_BYTES = 16
    private const val BYTE_MASK = 0xff
    private const val LOOPBACK_A = 127
    private const val MULTICAST_A = 224
    private const val CGNAT_MASK = 0xC0
    private const val CGNAT_BITS = 64
    private const val ULA_MASK = 0xfe00
    private const val ULA_BITS = 0xfc00
    private const val PREFIX_10 = 0xffc0
    private const val LINK_LOCAL_V6 = 0xfe80
    private const val SITE_LOCAL_V6 = 0xfec0
}
