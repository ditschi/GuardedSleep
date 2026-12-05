package org.guardedsleep.app.media

/** The part of an `AudioDeviceInfo` the route naming needs: its type and the system name. */
internal data class NamedOutput(val type: Int, val name: String?)

/** Where the alert audio goes now, named from the `AudioDeviceInfo` type only. */
sealed interface OutputRoute {
    data object Phone : OutputRoute

    data object Headphones : OutputRoute

    data object UsbAudio : OutputRoute

    /** The device name is for the screen only: it stays out of `toString`, logs and messages. */
    data class Bluetooth(val name: String) : OutputRoute
}

/** The hint that names the type of an output that disconnected. */
enum class RouteFallback {
    HEADPHONES,
    BLUETOOTH,
}

/**
 * Names the alert output (`parent-alerts` "Alert output follows the system route"). Platform scope
 * only: no safety logic, and the audio route itself stays with the system.
 */
internal object OutputRoutes {
    /** The route of the connected outputs; the phone when no external output is connected. */
    fun of(outputs: List<NamedOutput>): OutputRoute = OutputRoute.Phone // stub (5.3 red)

    /** The hint for a route that fell back to the phone, or null when nothing was lost. */
    fun fallback(before: OutputRoute, after: OutputRoute): RouteFallback? = null // stub (5.3 red)
}
