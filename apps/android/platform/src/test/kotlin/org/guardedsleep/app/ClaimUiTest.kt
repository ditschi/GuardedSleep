package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ClaimResultUi
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.LinkInput

/**
 * Slice g of `multi-parent-pairings` (tasks 7.1 and 7.3): the going-to-the-baby claim on the parent
 * phones, from the contract flag to the sink, through real [LinkController]s and the real core hub
 * over the fake relay.
 */
class ClaimUiTest : LinkHarness() {
    private val one = ConnectionId("1")
    private val two = ConnectionId("2")
    private val loudRms = 0.5

    private fun psk(n: Int) = PairingPayload.b64(ByteArray(32) { n.toByte() })

    private fun saved(n: Int) =
        StoredPairing(
            psk(n),
            listOf("wss://fake.example"),
            true,
            parentSecretB64url = PairingPayload.b64(ByteArray(32) { (100 + n).toByte() }),
            mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
        )

    private val sentByA = CopyOnWriteArrayList<LinkInput>()

    private fun parentUnit(name: String, n: Int, tap: (LinkInput) -> Unit = {}): Unit2 =
        unit(name, Role.PARENT, UnitOptions(inputTap = tap)).also {
            it.pairings.store(Role.PARENT, one).save(saved(n))
            it.controller.chooseRole(Role.PARENT)
        }

    private fun babyUnit(pairings: Int): Unit2 =
        unit("baby-hub", Role.BABY).also { baby ->
            baby.pairings.store(Role.BABY, one).save(saved(1))
            if (pairings > 1) baby.pairings.store(Role.BABY, two).save(saved(2))
            baby.controller.chooseRole(Role.BABY)
        }

    private fun Unit2.parentState() = controller.parent.value

    private fun Unit2.connected() = parentState().link.phase == LinkPhase.CONNECTED

    private fun makeLoud() = net.medias.filter { it.baby }.forEach { it.micRms = loudRms }

    /** A baby with two pairings and both parents connected, each aware of the other. */
    private fun bothConnected(): Triple<Unit2, Unit2, Unit2> {
        val baby = babyUnit(2)
        val a = parentUnit("parent-a", 1, tap = { sentByA += it })
        val b = parentUnit("parent-b", 2)
        listOf(baby, a, b).forEach { it.controller.startMonitoring() }
        await("both parents connected") { a.connected() && b.connected() }
        await("each parent hears of the other") {
            a.parentState().otherParent == OtherParentUi.CONNECTED &&
                b.parentState().otherParent == OtherParentUi.CONNECTED
        }
        return Triple(baby, a, b)
    }

    /** Both parents connected and ringing for the same running noise event. */
    private fun bothRinging(): Triple<Unit2, Unit2, Unit2> {
        val trio = bothConnected()
        makeLoud()
        await("both phones alert") {
            trio.second.parentState().noiseAlertActive && trio.third.parentState().noiseAlertActive
        }
        return trio
    }

    private fun claims() = sentByA.count { it == LinkInput.ClaimNoise }

    // Guard: the claim is not offered while nothing is loud, even with two parents.
    // spec: parent-alerts/claim-during-an-alert
    @Test
    fun noClaimIsOfferedWhileTheRoomIsQuiet() {
        val (_, a, _) = bothConnected()

        assertFalse(a.parentState().claimOffered)
    }

    // spec: parent-alerts/claim-during-an-alert
    @Test
    fun theClaimIsOfferedDuringARunningAlertWhileASecondParentIsConnected() {
        val (_, a, b) = bothRinging()

        assertTrue(a.parentState().claimOffered)
        assertTrue(b.parentState().claimOffered)
        assertTrue("the notification is told too", a.sink.claimOffers.last())
    }

    // spec: parent-alerts/single-parent-connected
    @Test
    fun noClaimIsOfferedWhileOnlyOneParentIsConnected() {
        val baby = babyUnit(2)
        val a = parentUnit("parent-a", 1)
        listOf(baby, a).forEach { it.controller.startMonitoring() }
        await("parent A connected") { a.connected() }
        makeLoud()
        await("A alerts") { a.parentState().noiseAlertActive }

        assertFalse(a.parentState().claimOffered)
        assertTrue("never offered on the notification", a.sink.claimOffers.none { it })
    }

    // spec: parent-alerts/claim-during-an-alert
    @Test
    fun claimingSendsTheClaimAndStopsOfferingIt() {
        val (_, a, _) = bothRinging()

        a.controller.claimNoise()

        await("the claim goes to the core") { claims() == 1 }
        assertFalse("no second tap while the answer is pending", a.parentState().claimOffered)
    }

    // spec: parent-alerts/claim-delivered
    @Test
    fun theClaimerSeesDeliveredWhenTheOtherPhoneGotTheClaim() {
        val (_, a, _) = bothRinging()

        a.controller.claimNoise()

        await("A sees delivered") { a.parentState().claimResult == ClaimResultUi.DELIVERED }
    }

    // spec: parent-alerts/claim-not-delivered
    @Test
    fun theClaimerSeesNotDeliveredWhenNoOtherPhoneIsOpen() {
        val (_, a, b) = bothRinging()
        // B leaves; A's screen still offers the claim until the baby's next status reaches it.
        b.controller.stopMonitoring()

        a.controller.claimNoise()

        await("A sees not delivered") {
            a.parentState().claimResult == ClaimResultUi.NOT_DELIVERED
        }
    }

    // spec: parent-alerts/other-phone-goes-quiet
    @Test
    fun theOtherPhoneShowsWhoIsGoingToTheBabyAndStopsToneAndVibration() {
        val (_, a, b) = bothRinging()
        val before = a.sink.claimSilences.size

        a.controller.claimNoise()

        await("B shows the claim") { b.parentState().claimedElsewhere != null }
        val shown = b.parentState().claimedElsewhere!!
        assertNull("no pairing name on the wire: the UI shows the default name", shown.name)
        assertTrue(shown.sinceWallMs > 0)
        assertEquals(listOf(true), b.sink.claimSilences)
        assertEquals(
            "the claimer is not silenced as the other phone",
            before,
            a.sink.claimSilences.size,
        )
        assertTrue("B's alert screen and escalation continue", b.parentState().noiseAlertActive)
    }

    // spec: parent-alerts/claimer-link-drops
    @Test
    fun theOtherPhoneResumesWhenTheClaimerStopsAndTheClaimLapses() {
        val (_, a, b) = bothRinging()
        a.controller.claimNoise()
        await("B shows the claim") { b.parentState().claimedElsewhere != null }

        a.controller.stopMonitoring()

        await("B's alert resumes") { b.parentState().claimedElsewhere == null }
        assertEquals(listOf(true, false), b.sink.claimSilences)
        assertTrue(b.parentState().noiseAlertActive)
    }

    // spec: parent-alerts/claim-expires-while-still-loud
    @Test
    fun theOtherPhoneResumesWhenTheClaimExpiresWhileTheRoomIsStillLoud() {
        val (_, a, b) = bothRinging()
        a.controller.claimNoise()
        await("B shows the claim") { b.parentState().claimedElsewhere != null }

        scheduler.advanceBy(CLAIM_TTL_MS + 1_000)

        await("B's claim line goes") { b.parentState().claimedElsewhere == null }
        assertEquals(listOf(true, false), b.sink.claimSilences)
    }

    // spec: parent-alerts/listen-is-not-a-claim
    @Test
    fun listenIsNotAClaim() {
        val (_, a, b) = bothRinging()

        a.controller.setListen(ListenMode.ON)
        scheduler.advanceBy(2_000)

        assertEquals(0, claims())
        assertNull(b.parentState().claimedElsewhere)
        assertTrue(b.sink.claimSilences.isEmpty())
    }

    // spec: parent-alerts/pause-is-not-shared
    @Test
    fun pauseIsNotAClaim() {
        val (_, a, b) = bothRinging()

        a.controller.startPause(10, false)
        scheduler.advanceBy(2_000)

        assertEquals(0, claims())
        assertNull(b.parentState().claimedElsewhere)
        assertTrue(b.parentState().noiseAlertActive)
    }

    private companion object {
        /** `CLAIM_TTL_MS` of the hub (design 2, Claim). */
        const val CLAIM_TTL_MS = 180_000L
    }
}
