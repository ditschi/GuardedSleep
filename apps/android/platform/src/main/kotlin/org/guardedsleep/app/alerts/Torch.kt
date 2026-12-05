package org.guardedsleep.app.alerts

/** The camera flash as the alert layer sees it; the Android `CameraManager` glue implements it. */
interface Torch {
    fun set(on: Boolean)

    /** Stub: does nothing until the flash is built. */
    object None : Torch {
        override fun set(on: Boolean) {}
    }
}
