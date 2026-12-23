package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.lan.LanAddress
import org.guardedsleep.app.lan.LanHost

/** Records which admission handles are open, as the LAN listener would hold them. */
internal class RecordingLan : LanHost {
    val open = CopyOnWriteArrayList<String>()

    override fun open(): LanAddress? = LanAddress("192.168.1.20", 47800)

    override fun register(handle: String, psk: ByteArray) {
        open += handle
    }

    override fun unregister(handle: String) {
        open -= handle
    }

    override fun close() = open.clear()

    override fun browse(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) = Unit

    override fun stopBrowse() = Unit
}
