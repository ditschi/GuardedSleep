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
import org.guardedsleep.app.readiness.AndroidReadinessEnv
import org.guardedsleep.app.ui.model.OutputRouteUi
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.RouteFallbackUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.Shadows.shadowOf
import org.robolectric.annotation.Config
import org.robolectric.shadows.AudioDeviceInfoBuilder

/**
 * Every Bluetooth output type counts as Bluetooth and is named by its system name
 * (`add-watch-and-assistive-alerts` design D5, `parent-alerts` "Bluetooth output named by its
 * device name"). The Bluetooth types are fakes: `AudioDeviceInfo` carries the type and the name.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class BluetoothOutputsTest {
    private val context = ApplicationProvider.getApplicationContext<Application>()
    private val audio = context.getSystemService(AudioManager::class.java)

    private val bluetoothTypes =
        mapOf(
            "TYPE_HEARING_AID" to AudioDeviceInfo.TYPE_HEARING_AID,
            "TYPE_BLE_HEADSET" to AudioDeviceInfo.TYPE_BLE_HEADSET,
            "TYPE_BLE_SPEAKER" to AudioDeviceInfo.TYPE_BLE_SPEAKER,
            "TYPE_BLE_BROADCAST" to AudioDeviceInfo.TYPE_BLE_BROADCAST,
            "TYPE_BLUETOOTH_A2DP" to AudioDeviceInfo.TYPE_BLUETOOTH_A2DP,
        )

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

    private fun shownAfterConnecting(vararg devices: AudioDeviceInfo): MutableList<OutputUi> {
        val shown = mutableListOf<OutputUi>()
        OutputWatcher(audio) { shown += it }.start()
        for (d in devices) shadowOf(audio).addOutputDevice(d, true)
        shadowOf(Looper.getMainLooper()).idle()
        return shown
    }

    @Test
    fun everyBluetoothTypeIsBluetoothForTheRouteRules() {
        // spec: parent-alerts/hearing-aids-shown-by-their-name
        for ((label, type) in bluetoothTypes) {
            assertEquals(
                "$label is Bluetooth",
                OutputRoute.Bluetooth("Phonak Audéo"),
                OutputRoutes.of(listOf(NamedOutput(type, "Phonak Audéo"))),
            )
        }
    }

    @Test
    fun twoHearingAidsWithOneNameAreOneRouteNamedByTheirName() {
        // spec: parent-alerts/hearing-aids-shown-by-their-name
        val shown =
            shownAfterConnecting(
                device(AudioDeviceInfo.TYPE_HEARING_AID, "Phonak Audéo"),
                device(AudioDeviceInfo.TYPE_HEARING_AID, "Phonak Audéo"),
            )
        assertEquals(OutputRouteUi.Bluetooth("Phonak Audéo"), shown.last().route)
    }

    @Test
    fun aBluetoothOutputWithABlankNameHasNoName() {
        // spec: parent-alerts/bluetooth-device-without-a-name
        val shown = shownAfterConnecting(device(AudioDeviceInfo.TYPE_BLUETOOTH_A2DP, " "))
        assertEquals(OutputRouteUi.Bluetooth(null), shown.last().route)
    }

    @Test
    fun aWiredHeadsetStaysHeadphones() {
        // Guard: the new types must not take the wired headset over.
        val shown = shownAfterConnecting(device(AudioDeviceInfo.TYPE_WIRED_HEADSET, "x"))
        assertEquals(OutputRouteUi.Headphones, shown.last().route)
    }

    @Test
    fun everyBluetoothTypeIsNotTheSpeakerSoNoMeasurementAndTheMinimumStep() {
        // spec: parent-alerts/hearing-aids-start-at-the-minimum-step
        // AdaptStartVolume sets speakerRoute only for OutputRouteUi.Phone; the ambient measurer and
        // the core's start step follow it.
        for ((label, type) in bluetoothTypes) {
            val route = OutputRoutes.of(listOf(NamedOutput(type, "Phonak Audéo")))
            assertFalse(
                "$label is not the phone speaker",
                OutputRoutes.ui(route, null).route is OutputRouteUi.Phone,
            )
        }
    }

    @Test
    fun whenTheHearingAidsDisconnectTheAlertFallsBackToTheSpeakerWithTheHint() {
        // spec: parent-alerts/hearing-aids-disconnect-during-an-alert-failure
        // The route and hint are the platform part; "continues at step 2" is the core's
        // SetSpeakerRoute rule, pinned in the core tests of the route classification.
        val aid = device(AudioDeviceInfo.TYPE_HEARING_AID, "Phonak Audéo")
        val shown = shownAfterConnecting(aid)
        shadowOf(audio).removeOutputDevice(aid, true)
        shadowOf(Looper.getMainLooper()).idle()
        assertEquals(OutputRouteUi.Phone, shown.last().route)
        assertEquals(RouteFallbackUi.BLUETOOTH, shown.last().fallback)
    }

    @Test
    fun readinessSeesHearingAidsAndLeAudioAsABluetoothOutput() {
        // spec: parent-alerts/readiness-names-the-bluetooth-output
        for ((label, type) in bluetoothTypes) {
            val d = device(type, "Phonak Audéo")
            shadowOf(audio).addOutputDevice(d, true)
            assertTrue(
                "$label is a Bluetooth output",
                AndroidReadinessEnv(context).bluetoothConnected(),
            )
            shadowOf(audio).removeOutputDevice(d, true)
        }
    }
}
