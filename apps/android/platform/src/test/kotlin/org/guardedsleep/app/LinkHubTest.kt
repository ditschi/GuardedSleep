package org.guardedsleep.app

import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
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
    private val LOUD_RMS = 0.5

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

    private fun awaitBothConnected(a: Unit2, b: Unit2) {
        await("both parents connected") {
            a.controller.parent.value.link.phase == LinkPhase.CONNECTED &&
                b.controller.parent.value.link.phase == LinkPhase.CONNECTED
        }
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
        awaitBothConnected(a, b)
        assertEquals(
            "one capture engine on the baby, never one per pairing",
            1,
            net.medias.count { it.baby },
        )
    }

    // spec: audio-monitoring/parent-a-listens
    @Test
    fun onlyTheListeningParentsLinkSendsAudioInAQuietRoom() {
        val (baby, a, b) = babyAndTwoParents()
        baby.controller.startMonitoring()
        a.controller.startMonitoring()
        await("parent A connected") { a.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        val linkOfA = net.liveAttempts.single { it.baby && it.peer != null }
        b.controller.startMonitoring()
        await("parent B connected") { b.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        await("both baby attempts have a peer") {
            net.liveAttempts.count { it.baby && it.peer != null } == 2
        }

        a.controller.setListen(ListenMode.ON)

        await("A's sender opens") { linkOfA.sending.lastOrNull() == true }
        val linkOfB = net.liveAttempts.single { it.baby && it !== linkOfA }
        assertEquals("B's sender stays closed", false, linkOfB.sending.lastOrNull())
    }

    // spec: audio-monitoring/reconnect-during-noise
    @Test
    fun aReconnectingLinkStartsSilentEvenWhileTheRoomIsLoud() {
        val (_, a, b) = monitoringTrio()
        awaitBothConnected(a, b)
        net.medias.filter { it.baby }.forEach { it.micRms = LOUD_RMS }
        val before = net.liveAttempts.filter { it.baby }.toSet()
        await("both links follow the noise gate") {
            before.all { it.sending.lastOrNull() == true }
        }

        net.breakAll()

        await("both links reconnect with new attempts") {
            net.liveAttempts.count { it.baby && it !in before } == 2
        }
        val fresh = net.liveAttempts.filter { it.baby && it !in before }
        fresh.forEach {
            assertEquals("a new attempt starts with its sender closed", false, it.sending.first())
        }
        await("the trusted new attempts follow the noise gate") {
            fresh.all { it.sending.lastOrNull() == true }
        }
    }

    // Guard for the platform wiring: a link's audio is its own sender, never the shared track.
    @Test
    fun everyBabyAttemptStartsWithItsOwnSenderClosed() {
        val (_, a, b) = monitoringTrio()
        awaitBothConnected(a, b)
        val babyAttempts = net.liveAttempts.filter { it.baby }
        assertEquals(2, babyAttempts.size)
        babyAttempts.forEach { assertEquals(false, it.sending.firstOrNull()) }
    }
}
