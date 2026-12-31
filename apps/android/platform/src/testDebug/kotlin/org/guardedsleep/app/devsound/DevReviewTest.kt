package org.guardedsleep.app.devsound

import java.io.File
import org.guardedsleep.app.FakeClock
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewStats
import org.guardedsleep.app.ui.model.SoundGroup
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The review's store, list and stats (`sound-label-review`, slice 1). */
class DevReviewTest {
    @get:Rule val tmp = TemporaryFolder()

    private val day = 24 * 3_600_000L
    private val clock = FakeClock(wall = 1_700_000_000_000)
    private val dir by lazy { File(tmp.root, "devsound") }

    private fun store() =
        DevSoundStore(
            dir,
            AesGcmCipher { javax.crypto.spec.SecretKeySpec(ByteArray(32) { 3 }, "AES") },
            clock,
        )

    /** An entry as `ReportEntry.toJson` writes it, with the fields the review reads. */
    private fun entry(
        start: Long,
        alert: Boolean = true,
        top: String = "music_tv",
        child: Double = 0.1,
    ): JSONObject {
        val groups =
            JSONObject()
                .put("baby_child", child)
                .put("adult_speech", 0.0)
                .put("music_tv", 0.0)
                .put("door_knock", 0.0)
                .put("other", 0.0)
        groups.put(top, maxOf(child, 0.5) + 0.01)
        return JSONObject()
            .put("startMs", start)
            .put("durationMs", 12_000L)
            .put("noiseEventSent", alert)
            .put("groupScores", groups)
    }

    private fun write(s: DevSoundStore, e: JSONObject, snippet: Boolean = true): String {
        s.write(e, if (snippet) ByteArray(100) else null)
        clock.advance(10)
        return s.entries().last().base
    }

    private fun records(s: DevSoundStore) = reviewRecords(s.entries())

    // spec: sound-classification/entry-holds-a-label-after-review
    @Test
    fun aLabelIsStoredInTheEntryAndTheNameStays() {
        val s = store()
        val base = write(s, entry(1))
        val labelAt = clock.wallMs()
        assertTrue(s.setLabel(base, ReviewLabel.UNSURE))
        val e = s.readAll().single().entry
        assertEquals("unsure", e.getString("label"))
        assertEquals(labelAt, e.getLong("labelledAtMs"))
        assertEquals(base, s.readAll().single().base)
        assertEquals(1, e.getLong("startMs"))
    }

    // spec: sound-classification/entry-holds-a-label-after-review
    @Test
    fun labelsAreStoredDistinctAndCanBeChanged() {
        val s = store()
        val base = write(s, entry(1))
        for (l in ReviewLabel.entries) {
            assertTrue(s.setLabel(base, l))
            assertEquals(l, records(s).single().label)
        }
        assertEquals(
            listOf("child", "notChild", "unsure"),
            ReviewLabel.entries.map { labelName(it) }.sorted(),
        )
    }

    @Test
    fun labellingAnEntryThatIsGoneReportsFailure() {
        val s = store()
        assertFalse(s.setLabel("000000000000000-0000", ReviewLabel.CHILD))
        assertTrue(dir.listFiles().orEmpty().isEmpty())
    }

    // spec: sound-classification/a-label-survives-the-retention-sweep
    @Test
    fun aLabelledEntrySurvivesUntilThirtyDaysAndThenGoesWithItsLabel() {
        val s = store()
        val base = write(s, entry(1))
        s.setLabel(base, ReviewLabel.CHILD)
        clock.advance(30 * day - 100)
        s.sweep()
        assertEquals("child", s.readAll().single().entry.getString("label"))
        clock.advance(200)
        s.sweep()
        assertEquals(StoreCounts(0, 0), s.counts())
        assertTrue(dir.listFiles().orEmpty().isEmpty())
    }

    // spec: sound-classification/labelled-entries-stay-ciphertext
    @Test
    fun aLabelledEntryIsStillCiphertext() {
        val s = store()
        val base = write(s, entry(1))
        s.setLabel(base, ReviewLabel.UNSURE)
        for (f in dir.listFiles().orEmpty()) {
            val text = String(f.readBytes(), Charsets.ISO_8859_1)
            for (word in listOf("label", "unsure", "startMs", "labelledAtMs")) {
                assertFalse("${f.name} holds $word", text.contains(word))
            }
        }
        assertEquals(2, dir.listFiles().orEmpty().size)
    }

    // spec: sound-classification/interrupted-relabel-keeps-the-old-entry-failure
    @Test
    fun aLeftoverTmpFileIsSweptAndTheOldEntryIsIntact() {
        val s = store()
        val base = write(s, entry(1))
        // A relabel that stopped after its sealed tmp file and before the rename.
        File(dir, "$base${DevSoundStore.REP}.tmp").writeBytes(ByteArray(40) { 1 })
        assertEquals(StoreCounts(1, 1), s.counts())
        assertEquals(1, s.readAll().size)
        s.sweep()
        assertFalse(dir.list().orEmpty().any { it.endsWith(".tmp") })
        assertEquals(1, s.readAll().size)
        assertNull(runCatching { s.readAll().single().entry.getString("label") }.getOrNull())
    }

    // spec: sound-classification/review-lists-every-recording-newest-first
    @Test
    fun everyRecordingIsListedNewestFirstLabelledOnesToo() {
        val s = store()
        write(s, entry(1, top = "music_tv"))
        val b = write(s, entry(2, top = "baby_child", child = 0.9))
        write(s, entry(3, alert = false, top = "adult_speech"))
        write(s, entry(4), snippet = false)
        s.setLabel(b, ReviewLabel.CHILD)
        val items = reviewItems(records(s))
        assertEquals(listOf(3L, 2L, 1L), items.map { it.startMs })
        assertEquals(listOf(null, ReviewLabel.CHILD, null), items.map { it.label })
        assertEquals(listOf(false, true, true), items.map { it.alertSent })
        assertEquals(
            listOf(SoundGroup.ADULT_SPEECH, SoundGroup.BABY_CHILD, SoundGroup.MUSIC_TV),
            items.map { it.group },
        )
    }

    private fun rec(
        label: ReviewLabel?,
        alert: Boolean = true,
        child: Double = 0.5,
        snippet: Boolean = true,
    ) = ReviewRecord("b", 1, alert, child, SoundGroup.MUSIC_TV, snippet, label)

    // spec: sound-classification/unsure-is-stored-apart-and-counted-as-child
    @Test
    fun unsureCountsAsChildAndIsShownSeparately() {
        val low = CHILD_CUTOFF / 2
        val all =
            listOf(
                rec(ReviewLabel.CHILD),
                rec(ReviewLabel.CHILD),
                rec(ReviewLabel.CHILD),
                rec(ReviewLabel.CHILD, child = 0.4),
                rec(ReviewLabel.UNSURE, child = low),
                rec(ReviewLabel.NOT_CHILD, alert = true, child = 0.5),
            )
        val st = reviewStats(all)
        assertEquals(6, st.labelled)
        assertEquals(5, st.childLabelled)
        assertEquals(1, st.unsureLabelled)
        assertEquals(1, st.childScoredNotChild)
        assertEquals(1, st.alertedNotChild)
        assertEquals(0, st.heldBack)
        assertNull(st.childMissPercent)
    }

    // spec: sound-classification/fewer-than-30-labels-show-counts-only-failure
    @Test
    fun aPercentageAppearsOnlyFromThirtyLabels() {
        val low = CHILD_CUTOFF / 2
        fun set(n: Int) = List(n) { rec(ReviewLabel.CHILD, child = if (it < 2) low else 0.5) }
        assertNull(reviewStats(set(29)).childMissPercent)
        assertEquals(7, reviewStats(set(30)).childMissPercent)
        val notChild = List(29) { rec(ReviewLabel.NOT_CHILD, child = low) }
        assertNull(reviewStats(notChild).heldBackPercent)
        assertEquals(
            100,
            reviewStats(notChild + rec(ReviewLabel.NOT_CHILD, child = low)).heldBackPercent,
        )
    }

    // spec: sound-classification/stats-without-labels-carry-the-no-truth-caption
    @Test
    fun withoutLabelsOnlyTheAlertCountsExist() {
        val low = CHILD_CUTOFF / 2
        val all = List(12) { rec(null, child = if (it < 5) low else 0.5) }
        val st: ReviewStats = reviewStats(all)
        assertEquals(0, st.labelled)
        assertEquals(12, st.snippets)
        assertEquals(12, st.alerts)
        assertEquals(5, st.alertsScoredNotChild)
    }
}
