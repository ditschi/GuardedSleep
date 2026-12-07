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

/** The Wi-Fi and multicast locks that keep the radio awake for an open listener. */
interface LanLocks {
    fun acquire()

    fun release()

    object None : LanLocks {
        override fun acquire() = Unit

        override fun release() = Unit
    }
}
