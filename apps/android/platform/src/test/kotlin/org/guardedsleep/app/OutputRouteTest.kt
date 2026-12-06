package org.guardedsleep.app

import android.media.AudioDeviceInfo
import android.util.Log
import org.guardedsleep.app.media.NamedOutput
import org.guardedsleep.app.media.OutputRoute
import org.guardedsleep.app.media.OutputRoutes
import org.guardedsleep.app.media.RouteFallback
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/**
 * The alert output is named from the `AudioDeviceInfo` type only (`parent-alerts` "Alert output
 * follows the system route"). The line text itself is copy (7.1); these tests pin the route.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class OutputRouteTest {
    private val speaker = NamedOutput(AudioDeviceInfo.TYPE_BUILTIN_SPEAKER, "Speaker")

    @Test
    fun headphonesAreTheOutput() {
        // spec: parent-alerts/headphones-are-the-output
        for (type in
            listOf(AudioDeviceInfo.TYPE_WIRED_HEADSET, AudioDeviceInfo.TYPE_WIRED_HEADPHONES)) {
            assertEquals(
                OutputRoute.Headphones,
                OutputRoutes.of(listOf(speaker, NamedOutput(type, "x"))),
            )
        }
    }

    @Test
    fun aBluetoothSpeakerIsNamedAndNeverCalledHeadphones() {
        // spec: parent-alerts/bluetooth-speaker-is-named-not-called-headphones
        val route =
            OutputRoutes.of(
                listOf(speaker, NamedOutput(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, "Kitchen Box"))
            )
        assertEquals(OutputRoute.Bluetooth("Kitchen Box"), route)
        assertFalse(route == OutputRoute.Headphones)
    }

    @Test
    fun usbAudioIsTheOutput() {
        // spec: parent-alerts/usb-audio-is-the-output
        val usb = NamedOutput(AudioDeviceInfo.TYPE_USB_DEVICE, "DAC")
        assertEquals(OutputRoute.UsbAudio, OutputRoutes.of(listOf(speaker, usb)))
    }

    @Test
    fun thePhoneIsTheOutputWithoutAnExternalDevice() {
        assertEquals(OutputRoute.Phone, OutputRoutes.of(listOf(speaker)))
    }

    @Test
    fun whenHeadphonesDisconnectTheHintNamesHeadphones() {
        // spec: parent-alerts/headphones-disconnect
        assertEquals(
            RouteFallback.HEADPHONES,
            OutputRoutes.fallback(OutputRoute.Headphones, OutputRoute.Phone),
        )
        assertEquals(OutputRoute.Phone, OutputRoutes.of(listOf(speaker)))
    }

    @Test
    fun whenBluetoothDisconnectsTheHintNamesBluetooth() {
        // spec: parent-alerts/bluetooth-disconnects
        assertEquals(
            RouteFallback.BLUETOOTH,
            OutputRoutes.fallback(OutputRoute.Bluetooth("Kitchen Box"), OutputRoute.Phone),
        )
        assertNull(OutputRoutes.fallback(OutputRoute.Phone, OutputRoute.Phone))
    }

    @Test
    fun theDeviceNameStaysOutOfLogsAndMessages() {
        // spec: parent-alerts/device-name-stays-out-of-logs-and-messages
        ShadowLog.clear()
        val route =
            OutputRoutes.of(listOf(NamedOutput(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, "Kitchen Box")))
        // Whatever formats the route into a log line or a message goes through toString.
        assertFalse("name in toString: $route", route.toString().contains("Kitchen Box"))
        Log.d("route", route.toString())
        val logged = ShadowLog.getLogs().joinToString("\n") { it.msg }
        assertFalse("name in a log: $logged", logged.contains("Kitchen Box"))
        assertFalse(RouteFallback.BLUETOOTH.name.contains("Kitchen Box"))
        assertEquals(OutputRoute.Bluetooth::class, route::class)
    }

    @Test
    fun anUnnamedBluetoothDeviceHasNoName() {
        // No scenario: the requirement text only; the UI shows a generic label for a null name.
        val blank = OutputRoutes.of(listOf(NamedOutput(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, "  ")))
        val missing =
            OutputRoutes.of(listOf(NamedOutput(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, null)))
        assertEquals(OutputRoute.Bluetooth(null), blank)
        assertEquals(OutputRoute.Bluetooth(null), missing)
    }
}
