package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RemovedMarker
import org.guardedsleep.app.pairing.SealedTombstoneStore
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TombstoneStore
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** `parent-manager-role` slice 4: the baby's sealed tombstone records and the parent's marker. */
class TombstoneStoreTest {
    @get:Rule val tmp = TemporaryFolder()

    private fun store(dir: File = tmp.root) =
        SealedTombstoneStore(
            (0 until TombstoneStore.CAP).map { PairingStore(File(dir, "t$it.bin"), FakeCipher()) }
        )

    private fun pairing(n: Int) =
        StoredPairing(
            "psk-$n",
            listOf("wss://fake.example"),
            true,
            parentSecretB64url = "secret-$n",
            connectionName = "Mum's phone",
            manager = true,
            lastUsedDay = 20_000,
            connectedSinceStart = true,
        )

    // spec: pairing/tombstone-is-purged
    @Test
    fun aTombstoneKeepsTheKeyMaterialAndNothingElseUntilItIsPurged() {
        val s = store()
        val slot = checkNotNull(s.keep(pairing(1), 1_700_000_000L))
        val (_, kept) = s.list().single()
        assertEquals(1_700_000_000L, kept.removedAtS)
        assertEquals("secret-1", kept.parentSecretB64url)
        assertEquals("psk-1", kept.pskB64url)
        assertNull(kept.connectionName)
        assertFalse(kept.manager)
        assertNull(kept.lastUsedDay)
        assertFalse(kept.hasSessionState)
        assertFalse(kept.toString().contains("secret-1"))

        s.purge(slot)
        assertTrue(s.list().isEmpty())
        assertTrue(File(tmp.root, "t$slot.bin").exists().not())
    }

    @Test
    fun aKeptTombstoneIsReadAgainByANewStoreAndTheCapHolds() {
        val s = store()
        repeat(TombstoneStore.CAP) { assertEquals(it, s.keep(pairing(it), 100L + it)) }
        assertNull(s.keep(pairing(99), 1L))
        assertEquals(TombstoneStore.CAP, store().list().size)
        s.purge(3)
        assertEquals(3, s.keep(pairing(50), 5L))
    }

    @Test
    fun theParentMarkerIsABareFlagThatSurvivesAnotherInstance() {
        val m = RemovedMarker.Files(tmp.root)
        assertFalse(m.isSet())
        m.set()
        assertTrue(RemovedMarker.Files(tmp.root).isSet())
        assertEquals(listOf("removed-notice"), tmp.root.list()!!.toList())
        assertEquals(0L, File(tmp.root, "removed-notice").length())
        m.clear()
        assertFalse(RemovedMarker.Files(tmp.root).isSet())
    }
}
