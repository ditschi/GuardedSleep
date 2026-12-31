package org.guardedsleep.app

import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import java.util.concurrent.TimeoutException
import javax.crypto.AEADBadTagException
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/**
 * The lists of saved pairings are read on the main thread: they never wait for a sealed read or
 * write of another thread (a Keystore call can take seconds), and they show every change at once.
 */
class SavedPairingReadsTest {
    @get:Rule val tmp = TemporaryFolder()

    private fun pairing(name: String?, manager: Boolean = false) =
        StoredPairing("psk", listOf("wss://h.example"), true, connectionName = name)
            .copy(manager = manager)

    // ---- a slow Keystore on another thread ----------------------------------------------------

    @Test
    fun theListsDoNotWaitForASlowDecryptOfARename() =
        assertReadsDoNotWait(GateCipher::armDecrypt) { it.rename(Role.BABY, ONE, "New") }

    @Test
    fun theListsDoNotWaitForASlowEncryptOfARename() =
        assertReadsDoNotWait(GateCipher::armEncrypt) { it.rename(Role.BABY, ONE, "New") }

    @Test
    fun theListsDoNotWaitForASlowLoadOfTheRecord() =
        assertReadsDoNotWait(GateCipher::armDecrypt) { it.store(Role.BABY, ONE).load() }

    /** [slow] sits in the Keystore on its own thread while every list read runs on another one. */
    private fun assertReadsDoNotWait(arm: GateCipher.() -> Unit, slow: (RolePairings) -> Unit) {
        val cipher = GateCipher()
        val rp = pairingsSealedWith(cipher, tmp.root)
        rp.store(Role.BABY, ONE).save(pairing("Dad"))
        rp.store(Role.BABY, TWO).save(pairing("Mum"))
        rp.setDefault(Role.BABY, ONE)
        // Every record was read once.
        assertEquals(listOf("Dad", "Mum"), names(rp))

        cipher.arm()
        val holder = Thread { slow(rp) }.apply { isDaemon = true }
        val waited =
            try {
                holder.start()
                assertTrue("the slow call started", cipher.held.await(10, TimeUnit.SECONDS))
                unfinishedReads(rp)
            } finally {
                cipher.release.countDown()
                holder.join(JOIN_MS)
            }
        assertFalse("the slow call ended", holder.isAlive)
        assertEquals("reads that waited for the Keystore", emptyList<String>(), waited)
    }

    /** The reads that did not finish within [READ_MS] while the caller holds the Keystore. */
    private fun unfinishedReads(rp: RolePairings): List<String> {
        val reads =
            mapOf<String, () -> Any?>(
                "savedIds" to { rp.savedIds(Role.BABY) },
                "freeId" to { rp.freeId(Role.BABY) },
                "defaultId" to { rp.defaultId(Role.BABY) },
                "markedDefaultId" to { rp.markedDefaultId(Role.BABY) },
                "list" to { rp.list(Role.BABY) },
            )
        val pool = Executors.newFixedThreadPool(reads.size) { Thread(it).apply { isDaemon = true } }
        try {
            val running = reads.mapValues { (_, read) -> pool.submit(read) }
            val end = System.nanoTime() + TimeUnit.MILLISECONDS.toNanos(READ_MS)
            return running
                .filterValues { f ->
                    try {
                        f.get(maxOf(0L, end - System.nanoTime()), TimeUnit.NANOSECONDS)
                        false
                    } catch (_: TimeoutException) {
                        true
                    }
                }
                .keys
                .toList()
        } finally {
            pool.shutdown()
        }
    }

    // ---- every change is visible at once ------------------------------------------------------

    private val cipher = FakeCipher()
    private val saved by lazy {
        pairingsSealedWith(cipher, tmp.root).also {
            it.store(Role.BABY, ONE).save(pairing("Dad", manager = true))
            it.store(Role.BABY, TWO).save(pairing(null))
            assertEquals(listOf("Dad", null), names(it))
        }
    }

    private fun names(rp: RolePairings) = rp.list(Role.BABY).map { it.name }

    private fun row(id: ConnectionId) = saved.list(Role.BABY).single { it.id == id }

    @Test
    fun aRenameShowsAtOnce() {
        assertTrue(saved.rename(Role.BABY, ONE, "Papa"))
        assertEquals(listOf("Papa", null), names(saved))
    }

    @Test
    fun aDeviceNameShowsAtOnceAndOnlyWhereNoneWasSet() {
        saved.nameIfUnset(Role.BABY, ONE, "Pixel 7")
        saved.nameIfUnset(Role.BABY, TWO, "Pixel 8")
        assertEquals(listOf("Dad", "Pixel 8"), names(saved))
    }

    @Test
    fun aManagerChangeShowsAtOnce() {
        assertTrue(saved.setManager(Role.BABY, ONE, false))
        assertTrue(saved.setManager(Role.BABY, TWO, true))
        assertEquals(listOf(false, true), saved.list(Role.BABY).map { it.manager })
    }

    @Test
    fun aLastUsedDayShowsAtOnce() {
        assertTrue(saved.store(Role.BABY, ONE).update { it.copy(lastUsedDay = 20_800) })
        assertEquals(20_800, row(ONE).lastUsedDay)
        assertNull(row(TWO).lastUsedDay)
    }

    @Test
    fun aSaveShowsAllItsFieldsAtOnce() {
        saved
            .store(Role.BABY, TWO)
            .save(pairing("Mum", manager = true).copy(lastUsedDay = 20_801, addedAtMs = 42L))
        val row = row(TWO)
        assertEquals("Mum", row.name)
        assertTrue(row.manager)
        assertEquals(20_801, row.lastUsedDay)
        assertEquals(42L, row.addedAtMs)
    }

    @Test
    fun aNewPairingInAForgottenSlotShowsNothingOfTheOldOne() {
        saved.forget(Role.BABY, ONE)
        assertEquals(listOf(TWO), saved.list(Role.BABY).map { it.id })

        saved.store(Role.BABY, ONE).save(pairing(null))
        assertNull(row(ONE).name)
        assertFalse(row(ONE).manager)
    }

    @Test
    fun forgetAllEmptiesTheListAtOnce() {
        saved.store(Role.PARENT, ONE).save(pairing("Baby"))
        assertTrue(saved.forgetAll())
        Role.entries.forEach { assertEquals(it.name, 0, saved.list(it).size) }
    }

    @Test
    fun anUnreadableRecordStaysListedAndItsNameAppearsOnceTheKeystoreWorks() {
        assertEquals(2, saved.list(Role.BABY).size)
        // The app after a restart: nothing was read yet and the Keystore is busy.
        val restarted = pairingsSealedWith(cipher, tmp.root)
        cipher.unreadable = true
        assertEquals(listOf(null, null), names(restarted))
        assertEquals(listOf(ONE, TWO), restarted.savedIds(Role.BABY))

        cipher.unreadable = false
        assertEquals(listOf("Dad", null), names(restarted))
        assertTrue(restarted.list(Role.BABY).first().manager)
    }

    @Test
    fun aRecordThatTurnsOutLostIsNotListedAsANamelessRow() {
        assertEquals(2, saved.list(Role.BABY).size)
        val restarted =
            pairingsSealedWith(FlakyCipher(1) { AEADBadTagException("key lost") }, tmp.root)
        assertEquals(listOf(TWO), restarted.list(Role.BABY).map { it.id })
    }

    @Test
    fun aPairingForgottenWhileTheListIsReadIsNotListedAsANamelessRow() {
        assertEquals(2, saved.list(Role.BABY).size)
        // The first row's sealed read is the moment the second pairing goes: its slot was already
        // seen as saved.
        lateinit var restarted: RolePairings
        val forgetting =
            object : PairingCipher by cipher {
                override fun decrypt(sealed: ByteArray): ByteArray {
                    if (restarted.store(Role.BABY, TWO).exists()) restarted.forget(Role.BABY, TWO)
                    return cipher.decrypt(sealed)
                }
            }
        restarted = pairingsSealedWith(forgetting, tmp.root)
        assertEquals(listOf("Dad"), names(restarted))
    }

    @Test
    fun aFailedWriteKeepsTheOldName() {
        val failing =
            object : PairingCipher by cipher {
                var fails = false

                override fun encrypt(plain: ByteArray): ByteArray {
                    check(!fails) { "keystore busy" }
                    return cipher.encrypt(plain)
                }
            }
        val rp = pairingsSealedWith(failing, tmp.root)
        rp.store(Role.BABY, ONE).save(pairing("Dad"))
        failing.fails = true
        assertTrue(runCatching { rp.rename(Role.BABY, ONE, "Papa") }.isFailure)
        assertEquals(listOf("Dad"), names(rp))
    }

    @Test
    fun aClearThatFailsHalfwayStillDropsTheSummary() {
        val stuck =
            object : PairingCipher by cipher {
                override fun deleteKey(): Boolean = error("keystore busy")
            }
        val store = pairingsSealedWith(stuck, tmp.root).store(Role.BABY, ONE)
        store.save(pairing("Dad"))
        assertEquals("Dad", store.summary?.connectionName)
        assertTrue(runCatching { store.clear() }.isFailure)
        assertNull(store.summary)
    }

    @Test
    fun theSummaryNeverPrintsItsValues() {
        saved.store(Role.BABY, ONE).save(pairing("Dad").copy(lastUsedDay = 20_800))
        assertEquals(
            "PairingSummary(<redacted>)",
            saved.store(Role.BABY, ONE).summary.toString(),
        )
    }

    private companion object {
        /** Far above any healthy read, below the bound of the held Keystore call (10 s). */
        const val READ_MS = 3_000L
        const val JOIN_MS = 10_000L
    }
}
