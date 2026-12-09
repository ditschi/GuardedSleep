package org.guardedsleep.app.pairing

import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role

/**
 * The numbered default name of a saved connection in the app language (`pairing` "Default name").
 * [role] is the role of this device: a parent names baby devices, a baby names parent devices. [n]
 * 1 gives the plain form ("Baby device"), 2 and up the numbered one ("Baby device 2"). The wiring
 * reads the string resources; the platform has no literal copy.
 */
fun interface DefaultNames {
    fun of(role: Role, n: Int): String
}

/**
 * The name a new pairing in slot [id] is saved under: the peer's device name (cut to
 * [ConnectionName.MAX_LENGTH] first) while no other saved connection of [role] holds it, else the
 * first free numbered default. The slot's own record does not count as used.
 */
fun RolePairings.chooseName(
    role: Role,
    id: ConnectionId,
    peerName: String?,
    defaults: DefaultNames,
): String {
    val used =
        synchronized(this) {
            savedIds(role).filter { it != id }.mapNotNull { store(role, it).load()?.connectionName }
        }
    val fromPeer = peerName?.let(ConnectionName::fromPeerDevice)
    if (fromPeer != null && fromPeer !in used) return fromPeer
    return generateSequence(1) { it + 1 }.map { defaults.of(role, it) }.first { it !in used }
}
