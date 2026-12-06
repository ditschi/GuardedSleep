package org.guardedsleep.app.outputs

import java.net.Inet6Address
import java.net.InetAddress

/**
 * Class of a destination address (`add-local-alert-outputs` D2). Works on the raw address bytes,
 * never on a parsed string. Standalone in `platform` for now; `add-offline-lan` adopts it later for
 * its `LanOnly` policy (provisional decision, for owner review).
 */
enum class AddressClass {
    Private,
    Shared,
    LinkLocal,
    Ula,
    Internet,
    Refused;

    /** True for the classes that count as "home network" under the `AlertOutput` policy. */
    val isLocal: Boolean
        get() = this == Private || this == Shared || this == LinkLocal || this == Ula

    companion object {
        fun of(address: InetAddress): AddressClass {
            val b = address.address.map { it.toInt() and 0xff }
            return when (b.size) {
                4 -> ofIpv4(b)
                16 -> ofIpv6(b, address)
                else -> Refused
            }
        }

        private fun ofIpv4(b: List<Int>): AddressClass {
            val (a, c) = b[0] to b[1]
            return when {
                a == 0 || a == 127 || a >= 224 -> Refused
                a == 10 -> Private
                a == 172 && c in 16..31 -> Private
                a == 192 && c == 168 -> Private
                a == 100 && (c and 0xC0) == 64 -> Shared
                a == 169 && c == 254 -> LinkLocal
                else -> Internet
            }
        }

        private fun ofIpv6(b: List<Int>, address: InetAddress): AddressClass {
            val mapped = b.take(10).all { it == 0 } && b[10] == 0xff && b[11] == 0xff
            return when {
                mapped -> ofIpv4(b.drop(12))
                // ::, ::1 and the deprecated IPv4-compatible ::a.b.c.d.
                b.take(12).all { it == 0 } -> Refused
                b[0] == 0xff -> Refused
                b[0] == 0xfe && (b[1] and 0xC0) == 0x80 ->
                    // Link-local is usable only with a scope id: it names the interface.
                    if (address is Inet6Address && address.scopeId > 0) LinkLocal else Refused
                b[0] == 0xfe && (b[1] and 0xC0) == 0xC0 -> Refused
                (b[0] and 0xfe) == 0xfc -> Ula
                else -> Internet
            }
        }
    }
}
