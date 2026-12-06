package org.guardedsleep.app.ui.model

data class OutputUi(
    val route: OutputRouteUi = OutputRouteUi.Phone,
    val fallback: RouteFallbackUi? = null,
)

/** Where the alert audio goes, as the monitor names it (`parent-alerts` "Alert output"). */
sealed interface OutputRouteUi {
    data object Phone : OutputRouteUi

    data object Headphones : OutputRouteUi

    data object UsbAudio : OutputRouteUi

    /** The device name is for the screen only: `toString` leaves it out, so no log can take it. */
    class Bluetooth(val name: String?) : OutputRouteUi {
        override fun equals(other: Any?): Boolean = other is Bluetooth && other.name == name

        override fun hashCode(): Int = name.hashCode()

        override fun toString(): String = "Bluetooth"
    }
}

/** The type of the output that disconnected, for the "now on the phone speaker" hint. */
enum class RouteFallbackUi {
    HEADPHONES,
    BLUETOOTH,
}
