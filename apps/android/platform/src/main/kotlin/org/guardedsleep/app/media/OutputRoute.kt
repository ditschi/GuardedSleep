package org.guardedsleep.app.media

import android.annotation.SuppressLint
import android.media.AudioDeviceInfo
import org.guardedsleep.app.ui.model.OutputRouteUi
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.RouteFallbackUi

/** The part of an `AudioDeviceInfo` the route naming needs: its type and the system name. */
internal data class NamedOutput(val type: Int, val name: String?)

/** Where the alert audio goes now, named from the `AudioDeviceInfo` type only. */
sealed interface OutputRoute {
    data object Phone : OutputRoute

    data object Headphones : OutputRoute

    data object UsbAudio : OutputRoute

    /** The device name is for the screen only: it stays out of `toString`, logs and messages. */
    class Bluetooth(val name: String?) : OutputRoute {
        override fun equals(other: Any?): Boolean = other is Bluetooth && other.name == name

        override fun hashCode(): Int = name.hashCode()

        override fun toString(): String = "Bluetooth"
    }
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
    // Every Bluetooth output type counts as Bluetooth, hearing aids and LE Audio included
    // (`parent-alerts` "Bluetooth output named by its device name"); the readiness check shares
    // this set. The BLE types (API 31, 33) are inlined ints: older systems report none.
    @SuppressLint("InlinedApi")
    val BLUETOOTH_TYPES =
        setOf(
            AudioDeviceInfo.TYPE_BLUETOOTH_A2DP,
            AudioDeviceInfo.TYPE_BLUETOOTH_SCO,
            AudioDeviceInfo.TYPE_HEARING_AID,
            AudioDeviceInfo.TYPE_BLE_HEADSET,
            AudioDeviceInfo.TYPE_BLE_SPEAKER,
            AudioDeviceInfo.TYPE_BLE_BROADCAST,
        )

    // A USB headset is USB audio: only the wired headset and headphones types say "headphones".
    private val WIRED_TYPES =
        setOf(AudioDeviceInfo.TYPE_WIRED_HEADSET, AudioDeviceInfo.TYPE_WIRED_HEADPHONES)
    private val USB_TYPES =
        setOf(
            AudioDeviceInfo.TYPE_USB_DEVICE,
            AudioDeviceInfo.TYPE_USB_HEADSET,
            AudioDeviceInfo.TYPE_USB_ACCESSORY,
        )

    /** The route of the connected outputs; the phone when no external output is connected. */
    fun of(outputs: List<NamedOutput>): OutputRoute {
        for (o in outputs) {
            when (o.type) {
                in WIRED_TYPES -> return OutputRoute.Headphones
                in USB_TYPES -> return OutputRoute.UsbAudio
            }
        }
        // Two hearing aids with one name are one route; a named device wins over an unnamed one.
        val bluetooth = outputs.filter { it.type in BLUETOOTH_TYPES }
        if (bluetooth.isEmpty()) return OutputRoute.Phone
        return OutputRoute.Bluetooth(
            bluetooth.firstNotNullOfOrNull { it.name?.takeIf(String::isNotBlank) }
        )
    }

    /** The hint for a route that fell back to the phone, or null when nothing was lost. */
    fun fallback(before: OutputRoute, after: OutputRoute): RouteFallback? =
        if (after != OutputRoute.Phone) null
        else
            when (before) {
                OutputRoute.Headphones -> RouteFallback.HEADPHONES
                is OutputRoute.Bluetooth -> RouteFallback.BLUETOOTH
                else -> null
            }

    fun ui(route: OutputRoute, fallback: RouteFallback?): OutputUi =
        OutputUi(
            when (route) {
                OutputRoute.Phone -> OutputRouteUi.Phone
                OutputRoute.Headphones -> OutputRouteUi.Headphones
                OutputRoute.UsbAudio -> OutputRouteUi.UsbAudio
                is OutputRoute.Bluetooth -> OutputRouteUi.Bluetooth(route.name)
            },
            when (fallback) {
                RouteFallback.HEADPHONES -> RouteFallbackUi.HEADPHONES
                RouteFallback.BLUETOOTH -> RouteFallbackUi.BLUETOOTH
                null -> null
            },
        )
}
