package org.guardedsleep.app

import java.util.concurrent.ConcurrentHashMap
import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.lan.LanAddress
import org.guardedsleep.app.lan.LanHost
import org.guardedsleep.app.link.NetworkWatcher
import org.guardedsleep.app.signaling.SignalingFactory
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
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
    @Volatile private var onAddressesChanged: () -> Unit = {}

    override fun start(onAvailable: () -> Unit, onAddressesChanged: () -> Unit) {
        this.onAvailable = onAvailable
        this.onAddressesChanged = onAddressesChanged
    }

    override fun stop() = Unit

    fun changed() = onAvailable()

    fun addressesChanged() = onAddressesChanged()
}

/** The rigs the LAN tests share. */
abstract class LanHarness : LinkHarness() {
    /** A baby unit whose address a test can move, with the inputs of its core. */
    internal inner class RoamingBaby(
        name: String,
        address: LanAddress? = LanAddress("192.168.1.20", 47800),
    ) {
        val lan = FakeLan(address)
        val net = FakeNetwork()
        val taps = CopyOnWriteArrayList<LinkInput>()
        val unit =
            unit(name, Role.BABY, UnitOptions(lan = lan, network = net, inputTap = { taps += it }))

        fun moveTo(host: String?) {
            lan.address = host?.let { LanAddress(it, 47800) }
            net.changed()
            scheduler.runUntilIdle()
        }

        /** The address comes or goes without a new default network. */
        fun addressesChangeTo(host: String?) {
            lan.address = host?.let { LanAddress(it, 47800) }
            net.addressesChanged()
            scheduler.runUntilIdle()
        }
    }

    internal fun CopyOnWriteArrayList<LinkInput>.listeners() =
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

    /** A monitoring baby unit with two saved parent devices, whose address a test can move. */
    internal inner class MonitoringHub(address: LanAddress?) {
        val lan = FakeLan(address)
        private val net = FakeNetwork()
        val baby: Unit2
        val taps = CopyOnWriteArrayList<LinkInput>()

        init {
            baby = babyWithTwoPairings(lan, net, taps)
            baby.controller.startMonitoring()
            await("monitoring") { baby.controller.app.value.monitoring }
            scheduler.runUntilIdle()
        }

        fun moveTo(host: String?) {
            lan.address = host?.let { LanAddress(it, 47800) }
            net.changed()
            scheduler.runUntilIdle()
        }

        fun registrations() = lan.calls.count { it == "register" }

        fun joinedAt(host: String) = taps.listeners().count { it.host == host && it.join }
    }
}
