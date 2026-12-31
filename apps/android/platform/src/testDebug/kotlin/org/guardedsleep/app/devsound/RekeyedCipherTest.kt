package org.guardedsleep.app.devsound

import java.io.File
import java.security.UnrecoverableKeyException
import javax.crypto.AEADBadTagException
import javax.crypto.spec.SecretKeySpec
import org.guardedsleep.app.FakeClock
import org.guardedsleep.app.pairing.PairingCipher
import org.json.JSONObject
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertThrows
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The store key moved to a new alias; recordings sealed under the old one stay readable. */
class RekeyedCipherTest {
    @get:Rule val tmp = TemporaryFolder()

    /**
     * A key alias as the Keystore cipher treats it: any use without a key creates one ([created]).
     */
    private class Alias(seed: Int, var exists: Boolean) : PairingCipher {
        private val aes = AesGcmCipher { SecretKeySpec(ByteArray(32) { seed.toByte() }, "AES") }
        var created = false
        var failure: Exception? = null
        var deletable = true

        private fun use() {
            failure?.let { throw it }
            if (!exists) created = true
            exists = true
        }

        override fun encrypt(plain: ByteArray): ByteArray {
            use()
            return aes.encrypt(plain)
        }

        override fun decrypt(sealed: ByteArray): ByteArray {
            use()
            return aes.decrypt(sealed)
        }

        override fun deleteKey(): Boolean {
            if (deletable) exists = false
            return deletable
        }
    }

    private val old = Alias(3, exists = true)
    private val new = Alias(9, exists = false)
    private val cipher = RekeyedCipher(new, old) { old.exists }

    private val clock = FakeClock(wall = 1_700_000_000_000)
    private val dir by lazy { File(tmp.root, "devsound") }

    private fun store(cipher: PairingCipher) = DevSoundStore(dir, cipher, clock)

    private fun entry(n: Int) = JSONObject().put("startMs", n)

    private val wav = ByteArray(100) { it.toByte() }

    @Test
    fun aSweepAndAReadKeepTheRecordingsOfTheOldKey() {
        store(old).write(entry(1), wav)
        val s = store(cipher)
        s.sweep()
        assertEquals(StoreCounts(1, 1), s.counts())
        s.write(entry(2), wav)
        val items = s.readAll()
        assertEquals(listOf(1, 2), items.map { it.entry.getInt("startMs") })
        items.forEach { assertArrayEquals(wav, it.wav) }
    }

    @Test
    fun newRecordingsAreSealedUnderTheNewKeyOnly() {
        val sealed = cipher.encrypt(wav)
        assertArrayEquals(wav, new.decrypt(sealed))
        assertThrows(AEADBadTagException::class.java) { old.decrypt(sealed) }
    }

    @Test
    fun withoutAnOldKeyThereIsNoFallbackAndNoneIsCreated() {
        val sealed = old.encrypt(wav)
        old.exists = false
        assertThrows(AEADBadTagException::class.java) { cipher.decrypt(sealed) }
        assertFalse(old.created)
    }

    @Test
    fun aSweepDropsWhatNeitherKeyOpens() {
        store(Alias(77, exists = true)).write(entry(1), wav)
        val s = store(cipher)
        s.sweep()
        assertEquals(StoreCounts(0, 0), s.counts())
    }

    @Test
    fun aBusyNewKeyKeepsTheRecordings() {
        store(old).write(entry(1), wav)
        new.failure = UnrecoverableKeyException("keystore busy")
        val s = store(cipher)
        s.sweep()
        assertEquals(StoreCounts(1, 1), s.counts())
    }

    @Test
    fun aBusyOldKeyKeepsTheRecordings() {
        store(old).write(entry(1), wav)
        old.failure = UnrecoverableKeyException("keystore busy")
        val s = store(cipher)
        s.sweep()
        assertEquals(StoreCounts(1, 1), s.counts())
    }

    @Test
    fun aFailedLookupOfTheOldKeyKeepsTheRecordings() {
        store(old).write(entry(1), wav)
        val s = store(RekeyedCipher(new, old) { throw UnrecoverableKeyException("busy") })
        s.sweep()
        assertEquals(StoreCounts(1, 1), s.counts())
    }

    @Test
    fun deletingTheKeyDeletesBothAndTriesBoth() {
        new.exists = true
        assertTrue(cipher.deleteKey())
        assertFalse(new.exists || old.exists)

        old.exists = true
        new.deletable = false
        assertFalse("the new key is left", cipher.deleteKey())
        assertFalse("the old one still went", old.exists)
    }
}
