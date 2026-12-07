package org.guardedsleep.app

import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * Slice e of `multi-parent-pairings` (tasks 5.1): the other-parent line of a parent and the parent
 * count of the baby unit's touch-wake, from the real core hub's status over the fake relay.
 */
class OtherParentStatusTest : LinkHarness() {
    private val one = ConnectionId("1")
    private val two = ConnectionId("2")

    private fun psk(n: Int) = PairingPayload.b64(ByteArray(32) { n.toByte() })

    private fun saved(n: Int) =
        StoredPairing(
            psk(n),
            listOf("wss://fake.example"),
            true,
            parentSecretB64url = PairingPayload.b64(ByteArray(32) { (100 + n).toByte() }),
            mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
        )

    private fun parentUnit(name: String, n: Int): Unit2 =
        unit(name, Role.PARENT).also {
            it.pairings.store(Role.PARENT, one).save(saved(n))
            it.controller.chooseRole(Role.PARENT)
        }

    private fun babyUnit(pairings: Int): Unit2 =
        unit("baby-hub", Role.BABY).also { baby ->
            baby.pairings.store(Role.BABY, one).save(saved(1))
            if (pairings > 1) baby.pairings.store(Role.BABY, two).save(saved(2))
            baby.controller.chooseRole(Role.BABY)
        }

    private fun Unit2.otherParent() = controller.parent.value.otherParent

    private fun Unit2.connected() = controller.parent.value.link.phase == LinkPhase.CONNECTED

    /** A baby unit with one pairing and its parent, connected and settled. */
    private fun singlePairingConnected(): Pair<Unit2, Unit2> {
        val baby = babyUnit(1)
        val a = parentUnit("parent-a", 1)
        listOf(baby, a).forEach { it.controller.startMonitoring() }
        await("parent connected") { a.connected() }
        scheduler.advanceBy(30_000)
        return baby to a
    }

    private fun bothConnected(): Triple<Unit2, Unit2, Unit2> {
        val baby = babyUnit(2)
        val a = parentUnit("parent-a", 1)
        val b = parentUnit("parent-b", 2)
        listOf(baby, a, b).forEach { it.controller.startMonitoring() }
        await("both parents connected") { a.connected() && b.connected() }
        await("A hears that B is connected") { a.connected() && a.otherParent() != null }
        return Triple(baby, a, b)
    }

    // No scenario names this; the requirement "Other parent status" does.
    @Test
    fun aParentSeesThatTheOtherParentDeviceIsConnected() {
        val (_, a, b) = bothConnected()

        assertEquals(OtherParentUi.CONNECTED, a.otherParent())
        assertEquals(OtherParentUi.CONNECTED, b.otherParent())
    }

    // spec: connection-status/other-parent-leaves
    @Test
    fun whenTheOtherParentLeavesTheLineSaysNotConnectedAndTheBarStaysGreen() {
        val (_, a, b) = bothConnected()

        b.controller.stopMonitoring()

        await("A is told that B is gone") { a.otherParent() == OtherParentUi.ABSENT }
        val link = a.controller.parent.value.link
        assertEquals(LinkPhase.CONNECTED, link.phase)
        assertEquals(0, link.level)
        assertEquals(false, link.quality == LinkQuality.POOR)
    }

    // spec: connection-status/own-link-down
    @Test
    fun theLineIsHiddenWhileTheOwnLinkIsDownAndShownAgainWhenItIsBack() {
        val (_, a, _) = bothConnected()
        assertEquals(OtherParentUi.CONNECTED, a.otherParent())

        net.outage = true
        net.breakAll()

        await("A's own link is down") { !a.connected() }
        assertNull(a.otherParent())
        net.outage = false
        await("A is connected again with the line back", timeoutMs = 180_000) {
            a.connected() && a.otherParent() != null
        }
    }

    // No scenario names this; the requirement "Other parent status" does.
    @Test
    fun aSingleParentPairingShowsNoOtherParentLine() {
        val (_, a) = singlePairingConnected()

        assertNull(a.otherParent())
    }

    // spec: connection-status/one-of-two-connected
    @Test
    fun theBabyUnitCountsOneOfTwoParentDevicesConnected() {
        val baby = babyUnit(2)
        val a = parentUnit("parent-a", 1)
        listOf(baby, a).forEach { it.controller.startMonitoring() }
        await("parent A connected") { a.connected() }

        await("the baby names 1 of 2") {
            baby.controller.baby.value.parentDevices == ParentDevicesUi(1, 2)
        }
    }

    // spec: connection-status/one-of-two-connected
    @Test
    fun theBabyUnitCountsTwoOfTwoWhenBothParentsAreConnected() {
        val (baby, _, _) = bothConnected()

        await("the baby names 2 of 2") {
            baby.controller.baby.value.parentDevices == ParentDevicesUi(2, 2)
        }
    }

    // No scenario names this; the requirement "Baby unit status on touch-wake" does.
    @Test
    fun aBabyUnitWithOneParentPairingNamesNoCount() {
        val (baby, _) = singlePairingConnected()

        assertNull(baby.controller.baby.value.parentDevices)
    }
}
