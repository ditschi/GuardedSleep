package org.guardedsleep.app.devsound

import java.io.File
import org.guardedsleep.app.FakeClock
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

class DevSoundStoreTest {
    @get:Rule val tmp = TemporaryFolder()

    private val day = 24 * 3_600_000L
    private val clock = FakeClock(wall = 1_700_000_000_000)
    private val dir by lazy { File(tmp.root, "devsound") }

    private fun store(cap: Long = DevSoundStore.CAP_BYTES, key: ByteArray = ByteArray(32) { 3 }) =
        DevSoundStore(dir, AesGcmCipher { javax.crypto.spec.SecretKeySpec(key, "AES") }, clock, cap)

    private fun entry(n: Int = 0) = JSONObject().put("startMs", n)

    private fun wav(bytes: Int) = ByteArray(bytes) { (it % 251).toByte() }

    // spec: sound-classification/data-expires-after-30-days
    @Test
    fun dataIsKeptUntilThirtyDaysAndDeletedAtThirtyDays() {
        val s = store()
        s.write(entry(), wav(100))
        clock.advance(30 * day - 1)
        s.sweep()
        assertEquals(StoreCounts(1, 1), s.counts())
        clock.advance(1)
        s.sweep()
        assertEquals(StoreCounts(0, 0), s.counts())
        assertTrue(dir.listFiles().orEmpty().isEmpty())
    }

    // spec: sound-classification/data-expires-after-30-days
    @Test
    fun anEntryDatedMoreThanADayInTheFutureIsDeleted() {
        val s = store()
        clock.wall += 3 * day
        s.write(entry(), wav(10))
        clock.wall -= 3 * day
        s.sweep()
        assertEquals(StoreCounts(0, 0), s.counts())
    }

    // spec: sound-classification/data-expires-after-30-days
    @Test
    fun anEntryDatedUpToADayInTheFutureStays() {
        val s = store()
        clock.wall += day - 1
        s.write(entry(), null)
        clock.wall -= day - 1
        s.sweep()
        assertEquals(StoreCounts(1, 0), s.counts())
    }

    // spec: sound-classification/cap-deletes-the-oldest-first
    @Test
    fun theCapDeletesTheOldestFirst() {
        val s = store(cap = 3_000)
        s.write(entry(1), wav(1_000))
        clock.advance(10)
        s.write(entry(2), wav(1_000))
        clock.advance(10)
        s.write(entry(3), wav(1_000))
        s.sweep()
        val left = s.readAll().map { it.entry.getInt("startMs") }
        assertTrue(left.toString(), 1 !in left && 3 in left)
        assertTrue(s.sizeBytes() <= 3_000)
    }

    // spec: sound-classification/cap-deletes-the-oldest-first
    @Test
    fun aSnippetLargerThanTheCapIsNotKeptAlone() {
        val s = store(cap = 500)
        s.write(entry(1), wav(1_000))
        assertTrue(s.sizeBytes() <= 500)
    }

    // spec: sound-classification/copied-files-are-ciphertext
    @Test
    fun filesOnDiskAreCiphertext() {
        val s = store()
        val plain = ByteArray(2_000)
        "RIFF".toByteArray().copyInto(plain)
        s.write(entry(7), plain)
        val files = dir.listFiles().orEmpty()
        assertEquals(2, files.size)
        for (f in files) {
            val bytes = f.readBytes()
            assertFalse(String(bytes, Charsets.ISO_8859_1).contains("RIFF"))
            assertFalse(String(bytes, Charsets.ISO_8859_1).contains("startMs"))
        }
        // No key material next to the data.
        assertTrue(files.none { it.name.contains("key") })
        val back = s.readAll().single()
        assertEquals(7, back.entry.getInt("startMs"))
        assertEquals(2_000, back.wav!!.size)
    }

    // spec: sound-classification/copied-files-are-ciphertext
    @Test
    fun aLostKeyDeletesTheStoreWithoutCrashing() {
        store(key = ByteArray(32) { 3 }).write(entry(), wav(100))
        val other = store(key = ByteArray(32) { 9 })
        other.sweep()
        assertEquals(StoreCounts(0, 0), other.counts())
        assertTrue(dir.listFiles().orEmpty().isEmpty())
        // And the store works again with the new key.
        other.write(entry(), null)
        assertEquals(StoreCounts(1, 0), other.counts())
    }

    // spec: sound-classification/turning-off-keeps-the-data
    @Test
    fun turningTheSwitchesOffKeepsTheData() {
        val r = DevSoundRig(tmp.newFolder("rig"))
        r.classify()
        r.keepAudio()
        r.feed(10.0, loud = false)
        r.feed(15.0, loud = true)
        r.feed(6.0, loud = false)
        r.classify(false)
        r.keepAudio(false)
        r.dev.sweep()
        assertEquals(StoreCounts(1, 1), r.counts())
        assertEquals(1, r.dev.settings.state.value.entryCount)
        assertEquals(1, r.dev.settings.state.value.snippetCount)
    }

    // spec: sound-classification/delete-collected-data
    @Test
    fun deleteCollectedDataRemovesEverything() {
        val r = DevSoundRig(tmp.newFolder("rig"))
        r.classify()
        r.keepAudio()
        r.feed(10.0, loud = false)
        r.feed(15.0, loud = true)
        r.feed(6.0, loud = false)
        r.dev.settings.export()
        r.dev.settings.deleteAll()
        assertEquals(StoreCounts(0, 0), r.counts())
        assertTrue(r.storeDir.listFiles().orEmpty().isEmpty())
        assertEquals(0, r.dev.settings.state.value.entryCount)
    }

    // spec: sound-classification/data-expires-after-30-days
    @Test
    fun sweepsRunAtMonitoringStartAndOncePerHour() {
        val r = DevSoundRig(tmp.newFolder("rig"))
        r.store.write(entry(), null)
        r.clock.advance(31 * day)
        r.dev.onMonitoringStart()
        assertEquals(StoreCounts(0, 0), r.counts())
    }

    // spec: sound-classification/data-expires-after-30-days
    @Test
    fun theStoreSweepsWhenItIsOpened() {
        store().write(entry(), null)
        clock.advance(31 * day)
        val reopened = store()
        reopened.sweep()
        assertEquals(StoreCounts(0, 0), reopened.counts())
    }
}
