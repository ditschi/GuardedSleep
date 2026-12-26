package org.guardedsleep.app

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.lan.LanAddress
import org.guardedsleep.app.lan.LanHost
import org.guardedsleep.app.link.NetworkWatcher
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.PairingPayload.Companion.Result
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.ui.model.ConnectionId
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
    @Volatile private var bound = false

    /** The handles the open listener admits; like [LanListener], a closed one keeps none. */
    val admitted: MutableSet<String> = ConcurrentHashMap.newKeySet()

    override fun open(): LanAddress? {
        calls += "open"
        if (address != null) bound = true
        return address
    }

    override fun register(handle: String, psk: ByteArray) {
        calls += "register"
        if (bound) admitted += handle
    }

    override fun unregister(handle: String) {
        calls += "unregister"
        admitted -= handle
    }

    override fun babySignaling(network: SignalingFactory): SignalingFactory {
        calls += "own"
        return network
    }

    override fun close() {
        calls += "close"
        bound = false
        admitted.clear()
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
        val roaming = RoamingBaby("lan-net-baby")
        val baby = roaming.unit
        val taps = roaming.taps
        pairUp(baby, unit("lan-net-parent", Role.PARENT))
        baby.controller.startMonitoring()
        await("monitoring") { baby.controller.app.value.monitoring }
        roaming.moveTo("192.168.1.77")
        assertTrue(
            "the core learns the new host: $taps",
            taps.any { it is LinkInput.LanListener && it.host == "192.168.1.77" },
        )
        roaming.moveTo(null)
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

    // A phone that was a baby before may meet another baby on an address it once had.
    @Test
    fun onlyABabyRunJoinsTheOwnListener() {
        val lan = FakeLan()
        val parent = unit("lan-own-parent", Role.PARENT, UnitOptions(lan = lan))
        parent.controller.chooseRole(Role.PARENT)
        parent.pairings.store(Role.PARENT, ConnectionId("1")).save(savedPairing(1, "Baby", true))
        parent.controller.startMonitoring()
        await("parent running") { parent.controller.app.value.monitoring }
        scheduler.runUntilIdle()
        assertTrue("the parent takes the network factory: ${lan.calls}", "own" !in lan.calls)
        parent.controller.stopMonitoring()
        val baby = unit("lan-own-baby", Role.BABY, UnitOptions(lan = lan))
        baby.controller.startPairing()
        scheduler.runUntilIdle()
        assertTrue("the baby takes the own one: ${lan.calls}", "own" in lan.calls)
    }

    /** A baby unit whose address a test can move, with the inputs of its core. */
    private inner class RoamingBaby(
        name: String,
        address: LanAddress? = LanAddress("192.168.1.20", 47800),
    ) {
        val lan = FakeLan(address)
        private val net = FakeNetwork()
        val taps = CopyOnWriteArrayList<LinkInput>()
        val unit =
            unit(name, Role.BABY, UnitOptions(lan = lan, network = net, inputTap = { taps += it }))

        fun moveTo(host: String?) {
            lan.address = host?.let { LanAddress(it, 47800) }
            net.changed()
            scheduler.runUntilIdle()
        }
    }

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
        roaming.unit.controller.startPairing()
        scheduler.runUntilIdle()
        roaming.moveTo("192.168.1.77")
        assertEquals("the invite's key: ${roaming.lan.calls}", 1, roaming.lan.admitted.size)
        assertTrue(roaming.taps.listeners().any { it.host == "192.168.1.77" && it.join })
    }

    // spec: offline-lan/address-appears-after-the-session-ended
    @Test
    fun anAddressThatAppearsAfterMonitoringStoppedOpensNothing() {
        val roaming = RoamingBaby("lan-late-stop", address = null)
        val baby = roaming.unit
        baby.pairings.store(Role.BABY, ConnectionId("1")).save(savedPairing(1, "Parent", true))
        baby.controller.chooseRole(Role.BABY)
        baby.controller.startMonitoring()
        await("monitoring") { baby.controller.app.value.monitoring }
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

    private fun CopyOnWriteArrayList<LinkInput>.listeners() =
        filterIsInstance<LinkInput.LanListener>()

    /** A baby unit with two saved parent devices, so a monitoring run has two links. */
    private fun babyWithTwoPairings(lan: FakeLan, net: FakeNetwork, taps: MutableList<LinkInput>) =
        unit("lan-hub", Role.BABY, UnitOptions(lan = lan, network = net, inputTap = { taps += it }))
            .also { baby ->
                (1..2).forEach {
                    baby.pairings
                        .store(Role.BABY, ConnectionId("$it"))
                        .save(savedPairing(it, "Parent $it", manager = it == 1))
                }
                baby.controller.chooseRole(Role.BABY)
            }

    // spec: offline-lan/pairing-by-qr-code-without-internet
    @Test
    fun theFirstInviteRunTellsTheCoreToWaitOnItsOwnListener() {
        val taps = CopyOnWriteArrayList<LinkInput>()
        val baby =
            unit(
                "lan-invite",
                Role.BABY,
                UnitOptions(lan = FakeLan(), inputTap = { taps += it }),
            )
        baby.controller.startPairing()
        scheduler.runUntilIdle()
        val told = taps.listeners()
        assertEquals("the invite run is told once: $taps", 1, told.size)
        assertEquals("192.168.1.20", told.single().host)
        assertTrue("the core is asked to join", told.single().join)
    }

    // spec: offline-lan/own-listener-moves-to-a-new-address
    @Test
    fun anAddressChangeWhileTheInviteShowsReachesItsRun() {
        val roaming = RoamingBaby("lan-invite-move")
        val taps = roaming.taps
        roaming.unit.controller.startPairing()
        scheduler.runUntilIdle()
        roaming.moveTo("192.168.1.77")
        assertTrue(
            "the invite run learns the new host: $taps",
            taps.listeners().any { it.host == "192.168.1.77" && it.join },
        )
    }

    // spec: offline-lan/both-units-meet-on-the-baby-s-listener
    @Test
    fun everyLinkOfTheHubIsToldToWaitOnTheListenerAndAboutANewAddress() {
        val hub = MonitoringHub(LanAddress("192.168.1.20", 47800))
        assertEquals("one per link: ${hub.taps}", 2, hub.taps.listeners().size)
        assertTrue("each asks to join", hub.taps.listeners().all { it.join })
        hub.moveTo("192.168.1.77")
        assertEquals(
            "each link learns the new address: ${hub.taps}",
            2,
            hub.joinedAt("192.168.1.77"),
        )
    }

    /** A monitoring baby unit with two saved parent devices, whose address a test can move. */
    private inner class MonitoringHub(address: LanAddress?) {
        val lan = FakeLan(address)
        private val net = FakeNetwork()
        val taps = CopyOnWriteArrayList<LinkInput>()

        init {
            val baby = babyWithTwoPairings(lan, net, taps)
            baby.controller.startMonitoring()
            await("monitoring") { baby.controller.app.value.monitoring }
            scheduler.runUntilIdle()
        }

        fun moveTo(host: String) {
            lan.address = LanAddress(host, 47800)
            net.changed()
            scheduler.runUntilIdle()
        }

        fun joinedAt(host: String) = taps.listeners().count { it.host == host && it.join }
    }
}
