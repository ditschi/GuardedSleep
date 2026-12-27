// aihealth: disable=primitive_obsession -- a port is the socket layer's integer
package org.guardedsleep.app.lan

import java.net.InetAddress
import org.guardedsleep.app.net.PrivateAddressCheck

/**
 * A listener address by value: Android writes every group of an IPv6 address, the core writes the
 * short form.
 */
internal data class LanEndpoint(val address: InetAddress, val port: Int) {
    companion object {
        private const val OCTET = "(?:25[0-5]|2[0-4][0-9]|1[0-9][0-9]|[1-9]?[0-9])"
        private val WS = Regex("ws://(?:\\[([^\\]]*)\\]|((?:$OCTET\\.){3}$OCTET)):([0-9]{1,5})")

        /**
         * Null for anything but `ws://<ip literal>:<port>`. Only checked literals are parsed, so
         * this never asks a resolver.
         */
        fun of(wsUrl: String): LanEndpoint? {
            val (v6, v4, port) = WS.matchEntire(wsUrl)?.destructured ?: return null
            val literal = v4.ifEmpty { v6.takeIf(PrivateAddressCheck::isPrivateLiteral) }
            return literal?.let { LanEndpoint(InetAddress.getByName(it), port.toInt()) }
        }
    }
}
