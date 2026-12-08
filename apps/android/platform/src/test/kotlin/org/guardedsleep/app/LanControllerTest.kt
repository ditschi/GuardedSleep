package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.lan.LanAddress
import org.guardedsleep.app.lan.LanHost
import org.guardedsleep.app.link.NetworkWatcher
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.PairingPayload.Companion.Result
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/** A recording [LanHost]: what the controller asked of the listener and the discovery. */
internal class FakeLan(@Volatile var address: LanAddress? = LanAddress("192.168.1.20", 47800)) :
    LanHost {
    val calls = CopyOnWriteArrayList<String>()
    @Volatile var found: ((LanAddress) -> Unit)? = null
    @Volatile var failed: (() -> Unit)? = null

    override fun open(): LanAddress? {
        calls += "open"
        return address
    }

    override fun register(handle: String, psk: ByteArray) {
        calls += "register"
    }

    override fun unregister(handle: String) {
        calls += "unregister"
    }

    override fun close() {
        calls += "close"
    }

    override fun browse(onFound: (LanAddress) -> Unit, onFailed: () -> Unit) {
        calls += "browse"
        found = onFound
        failed = onFailed
    }

    override fun stopBrowse() {
        calls += "stopBrowse"
    }
}

/** A [NetworkWatcher] the test fires by hand. */
internal class FakeNetwork : NetworkWatcher {
    @Volatile private var onAvailable: () -> Unit = {}

    override fun start(onAvailable: () -> Unit) {
        this.onAvailable = onAvailable
    }

    override fun stop() = Unit

    fun changed() = onAvailable()
}

/** The controller's use of the LAN host (`add-offline-lan` 2.1 and 2.3). */
class LanControllerTest : LinkHarness() {
    private fun inviteUrls(baby: Unit2): List<String> {
        val code = baby.controller.pairing.value!!.codePayload!!
        val ok = PairingPayload.parse(code, scheduler.wallMs()) as Result.Ok
        return ok.payload.signalingUrls
    }

    /** The baby shows its invite, the parent submits it, and both reach the paired state. */
    private fun pairUp(baby: Unit2, parent: Unit2) {
        baby.controller.startPairing()
        parent.controller.submitPairingCode(baby.controller.pairing.value!!.codePayload!!)
        await("both paired", 8_000) {
            baby.controller.pairing.value?.phase == PairingPhase.PAIRED &&
                parent.controller.pairing.value?.phase == PairingPhase.PAIRED
        }
    }

    // spec: offline-lan/invite-shown
    @Test
    fun theInviteShownByTheBabyCarriesTheListenersLanAddress() {
        val lan = FakeLan()
        val baby = unit("lan-baby", Role.BABY, UnitOptions(lan = lan))
        baby.controller.startPairing()
        assertEquals(PairingPhase.SHOWING_CODE, baby.controller.pairing.value?.phase)
        assertTrue("the listener opened", "open" in lan.calls)
        assertTrue(
            "the invite names the LAN address: ${inviteUrls(baby)}",
            "ws://192.168.1.20:47800" in inviteUrls(baby),
        )
        assertTrue("the new pairing's key is registered", "register" in lan.calls)
    }

    // spec: offline-lan/invite-shown
    @Test
    fun aBabyWithoutAPrivateAddressShowsAnInviteWithoutALanEntry() {
        val baby = unit("lan-none", Role.BABY, UnitOptions(lan = FakeLan(address = null)))
        baby.controller.startPairing()
        assertEquals(emptyList<String>(), inviteUrls(baby).filter { it.startsWith("ws://") })
    }

    // spec: offline-lan/monitoring-stops
    @Test
    fun cancellingTheInviteClosesTheListener() {
        val lan = FakeLan()
        val baby = unit("lan-cancel", Role.BABY, UnitOptions(lan = lan))
        baby.controller.startPairing()
        baby.controller.cancelPairing()
        scheduler.runUntilIdle()
        assertEquals("close", lan.calls.last())
    }

    @Test
    fun cancellingTheInviteFreesItsAdmissionKey() {
        val lan = FakeLan()
        val baby = unit("lan-unreg", Role.BABY, UnitOptions(lan = lan))
        baby.controller.startPairing()
        assertTrue("registered: ${lan.calls}", "register" in lan.calls)
        baby.controller.cancelPairing()
        scheduler.runUntilIdle()
        assertTrue("unregistered: ${lan.calls}", "unregister" in lan.calls)
    }

    // spec: offline-lan/monitoring-stops
    @Test
    fun theBabyListensWhileMonitoringAndClosesWhenItStops() {
        val babyLan = FakeLan()
        val taps = CopyOnWriteArrayList<LinkInput>()
        val baby =
            unit("lan-mon-baby", Role.BABY, UnitOptions(lan = babyLan, inputTap = { taps += it }))
        val parent = unit("lan-mon-parent", Role.PARENT)
        pairUp(baby, parent)
        baby.controller.startMonitoring()
        await("monitoring") { baby.controller.app.value.monitoring }
        assertTrue(
            "the core is told the baby's own address: $taps",
            taps.any { it is LinkInput.LanListener },
        )
        baby.controller.stopMonitoring()
        scheduler.runUntilIdle()
        assertEquals("close", babyLan.calls.last())
        assertTrue(taps.any { it is LinkInput.LanListenerStopped })
    }

    // spec: offline-lan/address-change-while-verified
    @Test
    fun aChangedAddressReachesTheCoreAndALostOneStopsTheListener() {
        val lan = FakeLan()
        val net = FakeNetwork()
        val taps = CopyOnWriteArrayList<LinkInput>()
        val baby =
            unit(
                "lan-net-baby",
                Role.BABY,
                UnitOptions(lan = lan, network = net, inputTap = { taps += it }),
            )
        pairUp(baby, unit("lan-net-parent", Role.PARENT))
        baby.controller.startMonitoring()
        await("monitoring") { baby.controller.app.value.monitoring }
        lan.address = LanAddress("192.168.1.77", 47800)
        net.changed()
        scheduler.runUntilIdle()
        assertTrue(
            "the core learns the new host: $taps",
            taps.any { it is LinkInput.LanListener && it.host == "192.168.1.77" },
        )
        lan.address = null
        net.changed()
        scheduler.runUntilIdle()
        assertTrue(
            "the core hears the address is gone: $taps",
            taps.any { it is LinkInput.LanListenerStopped },
        )
    }

    // spec: offline-lan/router-restart-offline
    @Test
    fun theParentBrowsesWhileItRunsAndFeedsWhatItFindsToTheCore() {
        val lan = FakeLan()
        val taps = CopyOnWriteArrayList<LinkInput>()
        val baby = unit("lan-p-baby", Role.BABY)
        val parent =
            unit("lan-p-parent", Role.PARENT, UnitOptions(lan = lan, inputTap = { taps += it }))
        pairUp(baby, parent)
        parent.controller.startMonitoring()
        await("parent running") { parent.controller.app.value.monitoring }
        assertTrue("browse started: ${lan.calls}", "browse" in lan.calls)
        lan.found?.invoke(LanAddress("192.168.1.20", 47800))
        scheduler.runUntilIdle()
        assertTrue(
            "the core got the candidate: $taps",
            taps.any { it is LinkInput.LanCandidate },
        )
        parent.controller.stopMonitoring()
        scheduler.runUntilIdle()
        assertEquals("stopBrowse", lan.calls.last())
    }
}
