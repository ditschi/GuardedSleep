package org.guardedsleep.app

import android.app.Application
import android.media.AudioDeviceInfo
import android.media.AudioManager
import android.os.Looper
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.media.NamedOutput
import org.guardedsleep.app.media.OutputRoute
import org.guardedsleep.app.media.OutputRoutes
import org.guardedsleep.app.media.OutputWatcher
import org.guardedsleep.app.media.RouteFallback
import org.guardedsleep.app.ui.model.OutputRouteUi
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.RouteFallbackUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.AudioDeviceInfoBuilder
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

    private fun watch(type: Int, name: String): Pair<MutableList<OutputUi>, Runnable> {
        val audio =
            ApplicationProvider.getApplicationContext<Application>()
                .getSystemService(AudioManager::class.java)
        val shown = mutableListOf<OutputUi>()
        val plugged = device(type, name)
        OutputWatcher(audio) { shown += it }.start()
        shadowOf(audio).addOutputDevice(plugged, true)
        shadowOf(Looper.getMainLooper()).idle()
        return shown to
            Runnable {
                shadowOf(audio).removeOutputDevice(plugged, true)
                shadowOf(Looper.getMainLooper()).idle()
            }
    }

    @Test
    fun whenHeadphonesDisconnectTheHintNamesHeadphones() {
        // spec: parent-alerts/headphones-disconnect
        val (shown, unplug) = watch(AudioDeviceInfo.TYPE_WIRED_HEADSET, "x")
        assertEquals(OutputRouteUi.Headphones, shown.last().route)
        unplug.run()
        assertEquals(OutputRouteUi.Phone, shown.last().route)
        assertEquals(RouteFallbackUi.HEADPHONES, shown.last().fallback)
    }

    @Test
    fun whenBluetoothDisconnectsTheHintNamesBluetooth() {
        // spec: parent-alerts/bluetooth-disconnects
        val (shown, unplug) = watch(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, "Kitchen Box")
        unplug.run()
        assertEquals(OutputRouteUi.Phone, shown.last().route)
        assertEquals(RouteFallbackUi.BLUETOOTH, shown.last().fallback)
        assertNull(OutputRoutes.fallback(OutputRoute.Phone, OutputRoute.Phone))
    }

    // Robolectric's builder sets a type only; the product name lives in the device's port.
    private fun device(type: Int, name: String): AudioDeviceInfo {
        val info = AudioDeviceInfoBuilder.newBuilder().setType(type).build()
        val port =
            AudioDeviceInfo::class.java.getDeclaredField("mPort").apply { isAccessible = true }
        val portObject = port.get(info)
        var cls: Class<*>? = portObject.javaClass
        while (cls != null && cls.declaredFields.none { it.name == "mName" }) cls = cls.superclass
        cls!!.getDeclaredField("mName").apply { isAccessible = true }.set(portObject, name)
        return info
    }

    @Test
    fun theDeviceNameStaysOutOfLogsAndMessages() {
        // spec: parent-alerts/device-name-stays-out-of-logs-and-messages
        val app = ApplicationProvider.getApplicationContext<Application>()
        val audio = app.getSystemService(AudioManager::class.java)
        val shadow = shadowOf(audio)
        val shown = mutableListOf<OutputUi>()
        ShadowLog.clear()
        val watcher = OutputWatcher(audio) { shown += it }
        watcher.start()
        // The real code path: the system adds the speaker, the watcher reads it and reports it.
        shadow.addOutputDevice(device(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, "Kitchen Box"), true)
        shadowOf(Looper.getMainLooper()).idle()
        assertTrue("the route change reached the screen", shown.size >= 2)
        // The screen gets the name; anything that formats the model gets none.
        assertEquals(OutputRouteUi.Bluetooth("Kitchen Box"), shown.last().route)
        assertFalse(
            "name in toString: ${shown.last()}",
            shown.last().toString().contains("Kitchen Box"),
        )
        val logged = ShadowLog.getLogs().joinToString("\n") { "${it.tag} ${it.msg}" }
        assertFalse("name in a log: $logged", logged.contains("Kitchen Box"))
        assertFalse(RouteFallback.BLUETOOTH.name.contains("Kitchen Box"))
        assertFalse(OutputRoute.Bluetooth("Kitchen Box").toString().contains("Kitchen Box"))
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
