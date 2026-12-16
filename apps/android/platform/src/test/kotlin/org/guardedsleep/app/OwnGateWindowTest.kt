package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.link.BabyModel
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.StoredOwnGate
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.ConnectionId
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** A parent's own window survives a restart and shows on the baby's per-parent line. */
class OwnGateWindowTest {
    @get:Rule val tmp = TemporaryFolder()

    private val store by lazy { PairingStore(File(tmp.root, "p.bin"), FakeCipher()) }

    private fun saved(gate: StoredOwnGate?) =
        StoredPairing("psk", listOf("wss://h"), true, ownGate = gate)

    // spec: audio-monitoring/values-survive-a-restart
    @Test
    fun theOwnWindowRoundTripsThroughTheSealedRecord() {
        store.save(saved(StoredOwnGate(0.0316, 10_000, 30_000)))
        assertEquals(StoredOwnGate(0.0316, 10_000, 30_000), store.load()!!.ownGate)
    }

    @Test
    fun aStoredEntryWithoutAWindowGivesTwentySeconds() {
        assertEquals(20_000L, StoredOwnGate(0.0316, 10_000).windowMs)
    }

    @Test
    fun aRestoredWindowIsRaisedToTwiceTheHoldLikeTheCoreDemands() {
        assertEquals(30_000L, StoredOwnGate(0.0316, 15_000).normalized().windowMs)
        assertEquals(30_000L, StoredOwnGate(0.0316, 5_000, 30_000).normalized().windowMs)
    }

    // spec: audio-monitoring/values-survive-a-restart
    @Test
    fun theBabysLineShowsTheParentsWindow() {
        val id = ConnectionId("dad")
        val model = BabyModel(FakeClock(), savedParents = { mapOf(id to "Dad") })
        model.onParentGateRestored(id, StoredOwnGate(0.0316, 10_000, 30_000))
        assertEquals(30, model.state.value.parentGates.single().values.windowSeconds)
    }
}
