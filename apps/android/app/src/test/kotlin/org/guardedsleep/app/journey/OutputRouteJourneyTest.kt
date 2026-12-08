package org.guardedsleep.app.journey

import org.guardedsleep.app.ui.model.OutputRouteUi
import org.guardedsleep.app.ui.model.OutputUi
import org.guardedsleep.app.ui.model.RouteFallbackUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * Where the parent's alerts play (`rework-noise-alerting` 5.3, `parent-alerts` "Alert output
 * follows the system route"): the parent controller gets the route the way the route watcher
 * reports it ([onOutputChanged][org.guardedsleep.app.link.LinkController.onOutputChanged]) and the
 * real monitor screen names it. Nodes are selected by test id.
 */
class OutputRouteJourneyTest : JourneyHost() {
    @Test
    fun theMonitorNamesTheRouteAndHintsAtTheFallbackAfterADisconnect() {
        firstRunAndPair()
        assertNotShown(Device.PARENT, "alert_output_line")
        assertNotShown(Device.PARENT, "alert_output_fallback_hint")

        outputChanges(OutputUi(OutputRouteUi.Headphones))
        assertShown(Device.PARENT, "alert_output_line")
        assertNotShown(Device.PARENT, "alert_output_fallback_hint")

        outputChanges(OutputUi(OutputRouteUi.Bluetooth("Kitchen Box")))
        assertShown(Device.PARENT, "alert_output_line")
        // The name is on the screen, and only there.
        assertTrue(text(Device.PARENT, "alert_output_line").contains("Kitchen Box"))

        outputChanges(OutputUi(OutputRouteUi.Phone, RouteFallbackUi.BLUETOOTH))
        assertNotShown(Device.PARENT, "alert_output_line")
        assertShown(Device.PARENT, "alert_output_fallback_hint")
    }

    @Test
    fun anUnnamedBluetoothDeviceShowsAGenericLabel() {
        firstRunAndPair()

        outputChanges(OutputUi(OutputRouteUi.Bluetooth(null)))

        assertShown(Device.PARENT, "alert_output_line")
        val shown = text(Device.PARENT, "alert_output_line")
        // spec: parent-alerts/bluetooth-device-without-a-name
        assertEquals("Alerts on Bluetooth: Bluetooth device", shown)
    }

    private fun outputChanges(output: OutputUi) {
        phones.parentOutputChanged(output)
        step(0)
    }
}
