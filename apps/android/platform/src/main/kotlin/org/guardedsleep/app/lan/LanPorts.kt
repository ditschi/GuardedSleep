package org.guardedsleep.app.lan

/**
 * Makes the listener findable on the LAN (`_guardedsleep._tcp`); the name carries nothing secret.
 */
interface LanAdvertiser {
    fun start(name: String, port: Int)

    fun stop()

    object None : LanAdvertiser {
        override fun start(name: String, port: Int) = Unit

        override fun stop() = Unit
    }
}

/** Parent: finds baby listeners (`_guardedsleep._tcp`); reports resolved addresses, no retries. */
interface LanBrowser {
    fun start(onFound: (LanAddress) -> Unit, onFailed: () -> Unit)

    fun stop()

    object None : LanBrowser {
        override fun start(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) = Unit

        override fun stop() = Unit
    }
}

/** The Wi-Fi and multicast locks that keep the radio awake for an open listener or a browse. */
interface LanLocks {
    fun acquire()

    fun release()

    /** The multicast lock alone, held while the parent browses. */
    fun acquireMulticast() = Unit

    fun releaseMulticast() = Unit

    object None : LanLocks {
        override fun acquire() = Unit

        override fun release() = Unit
    }
}
