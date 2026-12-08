package org.guardedsleep.app.lan

/** A private LAN address and port, as shown in an invite or found by discovery. */
data class LanAddress(val host: String, val port: Int)

/**
 * The phone's side of the offline LAN (`add-offline-lan` 2.1 and 2.3): the baby listener and the
 * parent's discovery. It does no timing that decides anything; the core owns retries and proof.
 */
interface LanHost {
    /**
     * Baby: binds the listener (default port, else fallback) and advertises it; null without a
     * private address.
     */
    fun open(): LanAddress?

    /** Baby: admits joiners that answer the challenge with the key of [psk]. */
    fun register(handle: String, psk: ByteArray)

    /** Baby: stops admitting joiners under [handle] (a forgotten pairing). */
    fun unregister(handle: String) = Unit

    /** Baby: closes the listener, withdraws the advertisement, releases the locks. */
    fun close()

    /** Parent: browses for baby listeners and reports each one found. */
    fun browse(onFound: (LanAddress) -> Unit, onFailed: () -> Unit)

    /** Parent: stops browsing and releases the multicast lock. */
    fun stopBrowse()

    object None : LanHost {
        override fun open(): LanAddress? = null

        override fun register(handle: String, psk: ByteArray) = Unit

        override fun close() = Unit

        override fun browse(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) = Unit

        override fun stopBrowse() = Unit
    }
}
