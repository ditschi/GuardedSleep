package org.guardedsleep.app.lan

import org.guardedsleep.app.net.GuardedConnections

/** The real baby listener (stub until 2.1 is implemented). */
class LanListener(
    private val connections: GuardedConnections,
    val defaultPort: Int,
    val fallbackPort: Int,
    val peerAllowed: (String) -> Boolean,
    val hostAddress: () -> String?,
) : LanHost {
    override fun open(): LanAddress? = null

    override fun register(handle: String, psk: ByteArray) = Unit

    override fun close() = Unit

    override fun browse(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) = Unit

    override fun stopBrowse() = Unit
}
