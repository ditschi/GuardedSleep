package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.link.ConnectedFlagKeeper
import org.guardedsleep.app.link.Run
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import uniffi.guardedsleep_core.LinkResume

/** The baby hub's two resume bits survive a restart and end with a user start or stop. */
class HubResumeBitsTest {
    @get:Rule val tmp = TemporaryFolder()

    private val pairings by lazy {
        RolePairings(
            Role.entries.associateWith { role ->
                (0 until RolePairings.capOf(role)).map {
                    PairingStore(File(tmp.root, "p-${role.name}-$it.bin"), FakeCipher())
                }
            }
        )
    }
    private val one = ConnectionId("1")
    private val two = ConnectionId("2")
    private var current: Run? = null
    private val keeper by lazy { ConnectedFlagKeeper({ it.run() }, pairings) { current } }

    private fun save(id: ConnectionId) =
        pairings
            .store(Role.BABY, id)
            .save(StoredPairing("psk-${id.value}", listOf("wss://h"), true))

    private fun run(id: ConnectionId) = Run(1, Role.BABY, id, null, true, pairings)

    private fun bits(id: ConnectionId) =
        pairings.store(Role.BABY, id).load()!!.let { it.resumeInGrace to it.trustedInSession }

    private fun persisted() {
        save(one)
        save(two)
        val r = run(one)
        current = r
        keeper.persistResume(
            listOf(r, run(two)),
            listOf(LinkResume(true, true), LinkResume(false, true)),
        )
    }

    @Test
    fun the_hubs_bits_are_stored_per_pairing() {
        persisted()
        assertEquals(true to true, bits(one))
        assertEquals(false to true, bits(two))
    }

    @Test
    fun a_late_event_of_an_ended_run_does_not_write() {
        save(one)
        save(two)
        val r = run(one)
        current = null
        keeper.persistResume(
            listOf(r, run(two)),
            listOf(LinkResume(true, true), LinkResume(true, true)),
        )
        assertEquals(false to false, bits(one))
    }

    @Test
    fun a_resume_keeps_the_bits_and_says_so() {
        persisted()
        val stored = keeper.resumed(Role.BABY, one, pairings.store(Role.BABY, one).load()!!)
        assertTrue(keeper.resuming)
        assertEquals(true, stored.resumeInGrace)
        assertEquals(true to true, bits(one))
    }

    @Test
    fun a_user_start_clears_the_bits_of_every_pairing() {
        persisted()
        keeper.userStarts(runExists = false)
        val stored = keeper.resumed(Role.BABY, one, pairings.store(Role.BABY, one).load()!!)
        assertFalse(keeper.resuming)
        assertEquals(false to false, stored.resumeInGrace to stored.trustedInSession)
        assertEquals(false to false, bits(one))
        assertEquals(false to false, bits(two))
    }

    @Test
    fun a_user_stop_clears_the_bits_of_every_pairing() {
        persisted()
        keeper.userStops(Role.BABY to one)
        assertEquals(false to false, bits(one))
        assertEquals(false to false, bits(two))
    }
}
