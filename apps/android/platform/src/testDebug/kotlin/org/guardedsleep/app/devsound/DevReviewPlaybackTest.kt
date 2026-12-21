package org.guardedsleep.app.devsound

import java.io.File
import org.guardedsleep.app.ui.model.ReviewLabel
import org.guardedsleep.app.ui.model.ReviewPlayBlock
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The review's playback guard, labels and delete (`sound-label-review`, slice 2). */
class DevReviewPlaybackTest {
    @get:Rule val tmp = TemporaryFolder()

    /** A rig with one stored snippet, Classify and keep-audio off again. */
    private fun rigWithSnippet(classifyOn: Boolean = false): Pair<DevSoundRig, String> {
        val r = DevSoundRig(tmp.newFolder("rig"))
        r.classify()
        r.keepAudio()
        r.nightWithOneCry()
        r.settle()
        val base = r.store.entries().single().base
        if (!classifyOn) r.classify(false)
        r.dev.reviewOpen()
        r.settle()
        return r to base
    }

    private fun files(root: File) =
        root.walkTopDown().map { it.relativeTo(root).path }.sorted().toList()

    // spec: sound-classification/playback-starts-only-on-a-tap-and-writes-no-file
    @Test
    fun openingTheReviewPlaysNothingAndATapPlaysOnceFromMemory() {
        val (r, base) = rigWithSnippet()
        assertTrue(r.player.played.isEmpty())
        val before = files(tmp.root)
        r.dev.play(base)
        r.settle()
        assertEquals(1, r.player.played.size)
        assertTrue(r.player.played.single().isNotEmpty())
        assertEquals(base, r.dev.review.value.playing)
        assertEquals(before, files(tmp.root))
        r.player.finish()
        assertNull(r.dev.review.value.playing)
    }

    // spec: sound-classification/playback-is-refused-while-monitoring-failure
    @Test
    fun playIsRefusedWhileMonitoringRunsAndNoPlayerIsStarted() {
        val (r, base) = rigWithSnippet()
        r.dev.onMonitoringStart()
        r.settle()
        assertEquals(ReviewPlayBlock.MONITORING, r.dev.review.value.playBlock)
        r.dev.play(base)
        r.settle()
        assertTrue(r.player.played.isEmpty())
        assertNull(r.dev.review.value.playing)
        r.dev.onMonitoringStop()
        r.settle()
        assertNull(r.dev.review.value.playBlock)
        r.dev.play(base)
        r.settle()
        assertEquals(1, r.player.played.size)
    }

    // spec: sound-classification/playback-is-refused-while-monitoring-failure
    @Test
    fun monitoringStartingStopsAPlayingSnippet() {
        val (r, base) = rigWithSnippet()
        r.dev.play(base)
        r.settle()
        r.dev.onMonitoringStart()
        assertTrue(r.player.stops > 0)
        assertNull(r.dev.review.value.playing)
    }

    // spec: sound-classification/playback-is-refused-while-classify-is-on-failure
    @Test
    fun playIsRefusedWhileClassifyIsOn() {
        val (r, base) = rigWithSnippet(classifyOn = true)
        assertEquals(ReviewPlayBlock.CLASSIFY_ON, r.dev.review.value.playBlock)
        r.dev.play(base)
        r.settle()
        assertTrue(r.player.played.isEmpty())
    }

    // spec: sound-classification/leaving-the-review-stops-playback
    @Test
    fun leavingTheReviewStopsPlaybackAndEmptiesTheState() {
        val (r, base) = rigWithSnippet()
        r.dev.play(base)
        r.settle()
        r.dev.reviewClose()
        assertTrue(r.player.stops > 0)
        assertNull(r.dev.review.value.playing)
        assertTrue(r.dev.review.value.queue.isEmpty())
    }

    // spec: sound-classification/stats-show-missed-children-first
    @Test
    fun aLabelShowsInTheStatsAndLeavesTheQueue() {
        val (r, base) = rigWithSnippet()
        assertEquals(0, r.dev.review.value.stats.labelled)
        r.dev.label(base, ReviewLabel.UNSURE)
        r.settle()
        val st = r.dev.review.value.stats
        assertEquals(1, st.labelled)
        assertEquals(1, st.unsureLabelled)
        assertTrue(r.dev.review.value.queue.none { it.base == base })
    }

    // spec: sound-classification/labels-are-deleted-with-the-collected-data
    @Test
    fun deleteAllRemovesLabelledEntriesToo() {
        val (r, base) = rigWithSnippet()
        r.dev.label(base, ReviewLabel.CHILD)
        r.settle()
        r.dev.deleteAll()
        r.settle()
        assertTrue(r.storeDir.listFiles().orEmpty().isEmpty())
        assertEquals(0, r.dev.review.value.stats.snippets)
    }

    // spec: sound-classification/review-sends-nothing-over-the-network
    @Test
    fun theReviewSourcesUseNoNetworkShareOrTempFileApi() {
        val banned =
            listOf(
                "java.net",
                "okhttp",
                "android.net",
                "Socket",
                "HttpURLConnection",
                "ACTION_SEND",
                "FileProvider",
                "createTempFile",
                "MediaPlayer",
                "cacheDir",
                "ShareCompat",
            )
        val names = listOf("DevSound.kt", "ReviewQueue.kt", "PcmPlayer.kt")
        for (n in names) {
            val text = File("src/debug/kotlin/org/guardedsleep/app/devsound/$n").readText()
            for (b in banned) assertFalse("$n uses $b", text.contains(b))
        }
    }
}
