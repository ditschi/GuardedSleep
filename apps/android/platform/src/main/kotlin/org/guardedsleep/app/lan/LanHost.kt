package org.guardedsleep.app.lan

import org.guardedsleep.app.signaling.SignalingFactory

/** A private LAN address and port, as shown in an invite or found by discovery. */
data class LanAddress(val host: String, val port: Int) {
    /** The entry the core builds from this address. */
    val wsUrl: String
        get() = if (':' in host) "ws://[$host]:$port" else "ws://$host:$port"
}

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

    /**
     * The signaling factory of the baby's runners: one that also joins this listener from inside
     * the process. The parent's runners use [network] as it is.
     */
    fun babySignaling(network: SignalingFactory): SignalingFactory = network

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
