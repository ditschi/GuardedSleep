package org.guardedsleep.app.devsound

import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The report field `noiseEventSent` follows the core's notice, not the link state. */
class DevSoundNoticeTest {
    @get:Rule val tmp = TemporaryFolder()

    /** Period 8.1..27 s; [notice] runs at 2 s, before the period starts. */
    private fun sent(notice: (DevSoundRig) -> Unit): Boolean {
        val r = DevSoundRig(tmp.root)
        r.classify()
        r.period(8.1, 27.0)
        r.feed(2.0, loud = false)
        notice(r)
        r.feed(8.0, loud = false)
        r.feed(2.0, loud = true)
        r.feed(13.0, loud = true)
        r.feed(6.0, loud = false)
        return r.store.readAll().single().entry.getBoolean("noiseEventSent")
    }

    // spec: sound-classification/noise-event-sent-comes-from-the-core-notice
    @Test
    fun aNoticeInsideThePeriodMakesItSent() {
        // The notice at 12 s lies between the period start (8.1 s) and its end (27 s).
        val r = DevSoundRig(tmp.root)
        r.classify()
        r.period(8.1, 27.0)
        r.feed(12.0, loud = false)
        r.dev.onNoiseEventSent(r.clock.now)
        r.feed(15.0, loud = true)
        r.feed(6.0, loud = false)
        assertTrue(r.store.readAll().single().entry.getBoolean("noiseEventSent"))
    }

    // spec: sound-classification/noise-event-sent-comes-from-the-core-notice
    @Test
    fun noNoticeMeansNotSentEvenWithAVerifiedLink() {
        // The rig reports the link as verified from the start; only a notice counts.
        assertFalse(sent { })
    }

    // spec: sound-classification/noise-event-sent-comes-from-the-core-notice
    @Test
    fun aNoticeBeforeThePeriodStartedDoesNotCount() {
        // At 2 s, before the period starts at 8.1 s.
        assertFalse(sent { it.dev.onNoiseEventSent(it.clock.now) })
    }
}
