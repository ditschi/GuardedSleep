package org.guardedsleep.app.devsound

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The report field `noiseEventSent` follows the core's notice, not the link state. */
class DevSoundNoticeTest {
    @get:Rule val tmp = TemporaryFolder()

    /** Period 8.1..27 s; the notice (if any) comes after [noticeAt] seconds of quiet. */
    private fun sent(noticeAt: Double?): Boolean {
        val r = DevSoundRig(tmp.root)
        r.classify()
        r.period(8.1, 27.0)
        r.feed(noticeAt ?: 0.0, loud = false)
        if (noticeAt != null) r.dev.onNoiseEventSent(r.clock.now)
        r.feed(12.0 - (noticeAt ?: 0.0), loud = false)
        r.feed(15.0, loud = true)
        r.feed(6.0, loud = false)
        return r.store.readAll().single().entry.getBoolean("noiseEventSent")
    }

    // spec: sound-classification/noise-event-sent-comes-from-the-core-notice
    @Test
    fun aNoticeInsideThePeriodMakesItSent() {
        // The notice at 12 s lies between the period start (8.1 s) and its end (27 s).
        assertTrue(sent(noticeAt = 12.0))
    }

    // spec: sound-classification/noise-event-sent-comes-from-the-core-notice
    @Test
    fun noNoticeMeansNotSent() {
        // Without a notice the entry says not sent, whatever the link did.
        assertFalse(sent(noticeAt = null))
    }

    // spec: sound-classification/noise-event-sent-comes-from-the-core-notice
    @Test
    fun aNoticeBeforeThePeriodStartedDoesNotCount() {
        // At 2 s, before the period starts at 8.1 s.
        assertFalse(sent(noticeAt = 2.0))
    }
}
