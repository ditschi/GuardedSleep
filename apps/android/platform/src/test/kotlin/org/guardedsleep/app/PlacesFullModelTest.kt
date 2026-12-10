package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.ChainToneKind
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkState

/**
 * `baby-hub-five-parents` slice 4 (red): what the parent model shows when the baby device answers
 * that its places are taken. The core decides; the model only maps the status cause `places_full`
 * and the event `PlacesFull`.
 */
class PlacesFullModelTest {
    private val clock = FakeClock()
    private val sink = RecordingSink()
    private val model = ParentModel(clock, sink, RecordingEffects()) { 0.12 }

    private fun st(s: LinkState, level: Int = 0, cause: String? = null) =
        model.onStatus(status(s, level, cause = cause), clock.now)

    // spec: connection-status/grandma-is-told-she-is-not-listening
    @Test
    fun theNoticeShowsAndTheOneSoftNotificationIsPosted() {
        st(LinkState.CONNECTING)
        clock.advance(500)
        st(LinkState.STOPPED, cause = "places_full")
        model.onEvent(LinkEvent.PlacesFull, clock.now)
        assertTrue("the notice shows", model.state.value.placesFull)
        assertTrue("one notification is up", sink.placesFullNotificationShown)
        assertEquals(
            "exactly one post",
            1,
            sink.events.count {
                it == org.guardedsleep.app.fixtures.SinkEvent.PlacesFullNotification(true)
            },
        )
    }

    // spec: connection-status/grandma-missed-the-start
    @Test
    fun theRemindersAndTheNotMonitoringNotificationEndOnTheNotice() {
        st(LinkState.CONNECTING)
        clock.advance(20_000)
        model.onEvent(LinkEvent.ChainTone(ChainToneKind.SOFT), clock.now)
        model.onEvent(LinkEvent.ChainPrompt, clock.now)
        assertTrue(sink.notConnectedNotificationShown)
        assertTrue(model.state.value.connectionPrompt)

        st(LinkState.STOPPED, cause = "places_full")
        model.onEvent(LinkEvent.PlacesFull, clock.now)

        assertFalse("the Not monitoring notification ends", sink.notConnectedNotificationShown)
        assertFalse("the five-minute question ends", model.state.value.connectionPrompt)
        val tones = sink.chainTones.size
        clock.advance(10 * 60_000L)
        model.onTick(clock.now)
        assertEquals("no further tones", tones, sink.chainTones.size)
    }

    // spec: connection-status/mum-learns-why
    @Test
    fun mumsAlarmKeepsItsLevelAndGetsTheCauseWithoutANotice() {
        st(LinkState.CONNECTING)
        clock.advance(500)
        st(LinkState.CONNECTED)
        st(LinkState.RECONNECTING, level = 2, cause = "places_full")
        val link = model.state.value.link
        assertEquals("level unchanged", 2, link.level)
        assertTrue("the cause line says the places are taken", link.placesTaken)
        assertFalse("mum gets no notice", model.state.value.placesFull)
        assertFalse(sink.placesFullNotificationShown)
    }
}
