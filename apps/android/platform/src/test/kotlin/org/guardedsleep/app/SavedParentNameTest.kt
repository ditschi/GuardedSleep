package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.PendingPairing
import org.guardedsleep.app.link.RunSpec
import org.guardedsleep.app.link.buildLinkConfig
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * The baby unit's own name for a parent device reaches the core at every start, and only when the
 * user set it (`one-quiet-rule`, "The baby unit's saved name wins"): a name that is merely a copy
 * of the announced one stays out, so a parent that renames its own device still updates an
 * untouched row.
 */
class SavedParentNameTest {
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

    private fun savedWithPeerName() =
        pairings.store(Role.BABY, one).save(savedPairing(1, "Pixel 8"))

    private fun coreSavedNameAtStart(): String {
        val stored = pairings.store(Role.BABY, one).load()!!
        val spec =
            RunSpec(
                Role.BABY,
                one,
                PendingPairing.forStored(stored, ElapsedMs(0)),
                pairedBefore = true,
                monitoring = true,
                isPending = false,
            )
        return buildLinkConfig(spec, SettingsState(), "Baby", ByteArray(32)).savedName
    }

    // spec: link-supervision/the-baby-unit-s-saved-name-wins
    @Test
    fun aNameThatIsOnlyTheAnnouncedOneIsNotHandedToTheCore() {
        savedWithPeerName()
        assertEquals("", coreSavedNameAtStart())
    }

    // spec: link-supervision/the-baby-unit-s-saved-name-wins
    @Test
    fun aNameTheUserGaveIsHandedToTheCoreAtStart() {
        savedWithPeerName()
        assertTrue(pairings.rename(Role.BABY, one, "Mum"))
        assertEquals("Mum", coreSavedNameAtStart())
    }

    // spec: link-supervision/the-baby-unit-s-saved-name-wins
    @Test
    fun theAutomaticNameFromThePeerNeverMarksTheNameAsTheUsers() {
        savedWithPeerName()
        assertTrue(pairings.rename(Role.BABY, one, "Pixel 9", byUser = false))
        assertFalse(pairings.store(Role.BABY, one).load()!!.nameByUser)
        assertEquals("", coreSavedNameAtStart())
    }
}
