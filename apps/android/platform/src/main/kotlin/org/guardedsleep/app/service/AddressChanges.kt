package org.guardedsleep.app.service

import java.net.InetAddress

/** Whether a link-properties report changed the addresses of a network. Nothing is logged. */
internal class AddressChanges {
    private var last: Pair<Any, Set<InetAddress>>? = null

    fun changed(network: Any, addresses: Set<InetAddress>): Boolean {
        val report = network to addresses
        return (report != last).also { last = report }
    }
}
