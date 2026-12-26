package org.guardedsleep.app

import org.guardedsleep.app.lan.LanAddress
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/** A phone that has no private address when the session starts (`baby-joins-own-listener`). */
class LanLateAddressTest : LanHarness() {
    // spec: offline-lan/address-appears-after-the-start
    @Test
    fun monitoringStartedWithoutAnAddressOpensAndAdmitsWhenOneAppears() {
        val hub = MonitoringHub(address = null)
        assertEquals("nothing to tell yet: ${hub.taps}", 0, hub.taps.listeners().size)
        hub.moveTo("192.168.1.77")
        assertEquals(setOf("pairing-1", "pairing-2"), hub.lan.admitted.toSet())
        assertEquals("each link is told to join: ${hub.taps}", 2, hub.joinedAt("192.168.1.77"))
    }

    // spec: offline-lan/address-appears-after-the-start
    @Test
    fun anInviteShownWithoutAnAddressAdmitsItsKeyWhenOneAppears() {
        val roaming = RoamingBaby("lan-invite-late", address = null)
        roaming.unit.pairings
            .store(Role.BABY, ConnectionId("1"))
            .save(savedPairing(1, "Parent", true))
        roaming.unit.controller.startPairing()
        scheduler.runUntilIdle()
        roaming.moveTo("192.168.1.77")
        assertEquals("the invite's key: ${roaming.lan.calls}", 1, roaming.lan.admitted.size)
        assertTrue(roaming.taps.listeners().any { it.host == "192.168.1.77" && it.join })
    }

    // spec: offline-lan/address-appears-after-the-session-ended
    @Test
    fun anAddressThatAppearsAfterMonitoringStoppedOpensNothing() {
        val roaming = monitoringWithoutAnAddress("lan-late-stop")
        val baby = roaming.unit
        baby.controller.stopMonitoring()
        scheduler.runUntilIdle()
        roaming.moveTo("192.168.1.77")
        assertEquals("close", roaming.lan.calls.last())
    }

    // spec: offline-lan/address-appears-after-the-session-ended
    @Test
    fun anAddressThatAppearsAfterTheInviteWasCancelledOpensNothing() {
        val roaming = RoamingBaby("lan-late-cancel", address = null)
        roaming.unit.controller.startPairing()
        scheduler.runUntilIdle()
        roaming.unit.controller.cancelPairing()
        scheduler.runUntilIdle()
        roaming.moveTo("192.168.1.77")
        assertEquals("close", roaming.lan.calls.last())
    }

    // spec: offline-lan/address-arrives-after-the-network
    @Test
    fun anAddressThatArrivesAfterTheNetworkOpensTheListener() {
        val roaming = monitoringWithoutAnAddress("lan-dhcp")
        roaming.moveTo(null)
        val retries = roaming.taps.count { it is LinkInput.NetworkAvailable }
        roaming.addressesChangeTo("192.168.1.77")
        assertEquals(setOf("pairing-1"), roaming.lan.admitted.toSet())
        assertTrue(roaming.taps.listeners().any { it.host == "192.168.1.77" && it.join })
        assertEquals(
            "an address is no new network: ${roaming.taps}",
            retries,
            roaming.taps.count { it is LinkInput.NetworkAvailable },
        )
    }

    @Test
    fun aNewAddressOfAnOpenListenerOnlyTellsTheCore() {
        val hub = MonitoringHub(LanAddress("192.168.1.20", 47800))
        val registered = hub.registrations()
        hub.moveTo("192.168.1.77")
        assertEquals("the keys are admitted already", registered, hub.registrations())
        assertEquals(2, hub.joinedAt("192.168.1.77"))
    }

    @Test
    fun aHubInviteShownWithoutAnAddressIsAdmittedWhenOneAppears() {
        val hub = MonitoringHub(address = null)
        hub.baby.controller.addParentDevice()
        await("the code") { hub.baby.controller.baby.value.invite is InviteUi.Showing }
        hub.moveTo("192.168.1.77")
        assertEquals(
            "two saved parents and the invite: ${hub.lan.calls}",
            3,
            hub.lan.admitted.size,
        )
    }

    @Test
    fun theKeyOfAnEndedHubInviteDoesNotComeBack() {
        val hub = MonitoringHub(address = null)
        hub.baby.controller.addParentDevice()
        await("the code") { hub.baby.controller.baby.value.invite is InviteUi.Showing }
        hub.baby.controller.cancelBabyInvite()
        await("the code is gone") { hub.baby.controller.baby.value.invite == null }
        hub.moveTo("192.168.1.77")
        assertEquals(setOf("pairing-1", "pairing-2"), hub.lan.admitted.toSet())
    }

    @Test
    fun theKeyOfAForgottenPairingDoesNotComeBack() {
        val hub = MonitoringHub(address = null)
        hub.baby.controller.forgetConnection(Role.BABY, ConnectionId("2"))
        await("forgotten") { hub.baby.pairings.savedIds(Role.BABY).size == 1 }
        hub.moveTo("192.168.1.77")
        assertEquals(setOf("pairing-1"), hub.lan.admitted.toSet())
    }

    @Test
    fun anAddressLostAfterALateOpeningStopsTheListenerForTheCore() {
        val hub = MonitoringHub(address = null)
        hub.moveTo("192.168.1.77")
        hub.moveTo(null)
        assertEquals(2, hub.taps.count { it is LinkInput.LanListenerStopped })
    }

    /** A monitoring baby unit with one saved parent device and no private address yet. */
    private fun monitoringWithoutAnAddress(name: String) =
        RoamingBaby(name, address = null).also {
            val controller = it.unit.controller
            it.unit.pairings
                .store(Role.BABY, ConnectionId("1"))
                .save(savedPairing(1, "Parent", true))
            controller.chooseRole(Role.BABY)
            controller.startMonitoring()
            await("monitoring") { controller.app.value.monitoring }
        }
}
