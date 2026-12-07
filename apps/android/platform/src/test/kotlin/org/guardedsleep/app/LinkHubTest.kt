package org.guardedsleep.app

import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * Slice 1.5 of `multi-parent-pairings`: a baby phone with two saved parent pairings runs one link
 * per pairing on one microphone, so both parents can monitor at the same time.
 */
class LinkHubTest : LinkHarness() {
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

    /**
     * A baby with parent pairings 1 and 2, and a parent phone holding the matching pairing each.
     */
    private fun babyAndTwoParents(): Triple<Unit2, Unit2, Unit2> {
        val baby = unit("baby-hub", Role.BABY)
        baby.pairings.store(Role.BABY, one).save(saved(1))
        baby.pairings.store(Role.BABY, two).save(saved(2))
        baby.controller.chooseRole(Role.BABY)
        val a = unit("parent-a", Role.PARENT)
        a.pairings.store(Role.PARENT, one).save(saved(1))
        a.controller.chooseRole(Role.PARENT)
        val b = unit("parent-b", Role.PARENT)
        b.pairings.store(Role.PARENT, one).save(saved(2))
        b.controller.chooseRole(Role.PARENT)
        return Triple(baby, a, b)
    }

    private fun monitoringTrio(): Triple<Unit2, Unit2, Unit2> {
        val trio = babyAndTwoParents()
        trio.toList().forEach { it.controller.startMonitoring() }
        return trio
    }

    // spec: link-supervision/two-parent-pairings
    @Test
    fun bothParentsOfABabyWithTwoPairingsConnectAtTheSameTime() {
        val (baby, a, b) = monitoringTrio()

        await("parent A connected") { a.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        await("parent B connected") { b.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        await("baby connected") { baby.controller.baby.value.link.phase == LinkPhase.CONNECTED }
        assertEquals("one baby attempt per parent pairing", 2, net.liveAttempts.count { it.baby })
    }

    // No scenario names the one capture engine; the requirement "Audio per parent link" does.
    @Test
    fun theBabyOpensOneMicrophoneForBothLinks() {
        val (baby, a, b) = monitoringTrio()
        await("both parents connected") {
            a.controller.parent.value.link.phase == LinkPhase.CONNECTED &&
                b.controller.parent.value.link.phase == LinkPhase.CONNECTED
        }
        assertEquals(
            "one capture engine on the baby, never one per pairing",
            1,
            net.medias.count { it.baby },
        )
    }

    // Guard for the platform wiring: a link's audio is its own sender, never the shared track.
    @Test
    fun everyBabyAttemptStartsWithItsOwnSenderClosed() {
        val (_, a, b) = monitoringTrio()
        await("both parents connected") {
            a.controller.parent.value.link.phase == LinkPhase.CONNECTED &&
                b.controller.parent.value.link.phase == LinkPhase.CONNECTED
        }
        val babyAttempts = net.liveAttempts.filter { it.baby }
        assertEquals(2, babyAttempts.size)
        babyAttempts.forEach { assertEquals(false, it.sending.firstOrNull()) }
    }
}
