package org.guardedsleep.app

import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/** A refresh of the app state runs on the main thread, so it opens no sealed record. */
class AppRefreshKeystoreTest : LinkHarness() {
    private val cipher = CountingCipher()

    /** The day of the harness clock, so the lists do not drop it as a date in the future. */
    private val day = (scheduler.wallMs() / 86_400_000L).toInt()

    /** The app after a restart with two saved pairings per role; the count starts after it. */
    private fun startedController(): LinkController {
        val dir = tmp.newFolder("records")
        pairingsSealedWith(cipher, dir).run {
            store(Role.PARENT, ONE).save(savedPairing(1, "Nursery").copy(lastUsedDay = day))
            store(Role.PARENT, TWO)
                .save(
                    savedPairing(2, "Cot").copy(mailboxes = storedMailboxesFor(listOf(projectUrl)))
                )
            store(Role.BABY, ONE).save(savedPairing(3, "Dad", manager = true))
            store(Role.BABY, TWO).save(savedPairing(4, "Mum").copy(addedAtMs = 42L))
        }
        val restarted = pairingsSealedWith(cipher, dir)
        restarted.setDefault(Role.PARENT, TWO)
        val c = unit("started", Role.PARENT, UnitOptions(pairings = restarted)).controller
        scheduler.runUntilIdle()
        cipher.decrypts.set(0)
        return c
    }

    private fun assertListsAreRight(c: LinkController) {
        fun rows(l: List<ConnectionUi>) = l.map {
            listOf(it.name, it.isDefault, it.manager, it.lastUsedDay, it.addedAtMs)
        }
        assertEquals(
            listOf(
                listOf("Nursery", false, false, day, null),
                listOf("Cot", true, false, null, null),
            ),
            rows(c.app.value.parentConnections),
        )
        assertEquals(
            listOf(
                listOf("Dad", true, true, null, null),
                listOf("Mum", false, false, null, 42L),
            ),
            rows(c.app.value.babyConnections),
        )
    }

    @Test
    fun finishingTheOnboardingDecryptsNoPairing() {
        val c = startedController()
        c.completeOnboarding()
        assertTrue(c.app.value.onboardingDone)
        assertListsAreRight(c)
        assertEquals("decrypts of one refresh", 0, cipher.decrypts.get())
    }

    @Test
    fun aChangeOfTheDefaultRoleDecryptsNoPairing() {
        val c = startedController()
        c.setDefaultRole(Role.BABY)
        assertEquals(Role.BABY, c.app.value.defaultRole)
        assertListsAreRight(c)
        assertEquals("decrypts of one refresh", 0, cipher.decrypts.get())
    }

    // The "only local" hint names the mailboxes of the viewed pairing, also without a sealed read.
    @Test
    fun theOnlyLocalHintDecryptsNoPairing() {
        val c = startedController()
        c.updateSettings { it.copy(onlyLocal = true) }
        assertTrue(c.app.value.onlyLocalPeerHint)
        assertListsAreRight(c)
        assertEquals("decrypts of one refresh", 0, cipher.decrypts.get())
    }
}
