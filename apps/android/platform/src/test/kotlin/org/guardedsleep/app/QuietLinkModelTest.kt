package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.BabyModel
import org.guardedsleep.app.link.LinkMapping
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality as UiQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.SlowCause
import org.guardedsleep.app.ui.model.livenessSeconds
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkQuality as CoreQuality
import uniffi.guardedsleep_core.LinkState
import uniffi.guardedsleep_core.QualityCause

/**
 * The core's link rating, liveness and quiet-send facts on the two models (`quiet-link-no-rtp` 2.4,
 * 2.5).
 */
class QuietLinkModelTest {
    private val clock = FakeClock()
    private val parent = ParentModel(clock, RecordingSink(), RecordingEffects()) { 0.12 }
    private val baby = BabyModel(clock)

    private fun connectParent() {
        parent.onStatus(status(LinkState.CONNECTING), clock.now)
        clock.advance(500)
        parent.onStatus(status(LinkState.CONNECTED), clock.now)
    }

    private fun peer(noSound: Boolean? = null, leak: UInt? = null) =
        LinkEvent.PeerStatus(
            DeviceStatus(
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                null,
                emptyList(),
                null,
                null,
                null,
                null,
                null,
                null,
                leak,
                null,
                null,
                noSound,
            )
        )

    // spec: connection-status/slow-link
    @Test
    fun aSlowRatingCarriesTheDelayAndTheCause() {
        connectParent()
        parent.onEvent(
            LinkEvent.QualityChanged(CoreQuality.Slow(3u), QualityCause.MOBILE_DATA),
            clock.now,
        )
        val link = parent.state.value.link
        assertEquals(UiQuality.SLOW, link.quality)
        assertEquals(3, link.slowDelaySeconds)
        assertEquals(SlowCause.MOBILE_DATA, link.slowCause)
        assertEquals(LinkPhase.CONNECTED, link.phase)
    }

    // spec: connection-status/poor-quality-while-connected
    @Test
    fun aPoorRatingShowsAsPoorAndGoodClearsIt() {
        connectParent()
        parent.onEvent(LinkEvent.QualityChanged(CoreQuality.Poor, null), clock.now)
        assertEquals(UiQuality.POOR, parent.state.value.link.quality)
        parent.onEvent(LinkEvent.QualityChanged(CoreQuality.Good, null), clock.now)
        assertEquals(UiQuality.GOOD, parent.state.value.link.quality)
        assertNull(parent.state.value.link.slowDelaySeconds)
        assertNull(parent.state.value.link.slowCause)
    }

    @Test
    fun anOutageForgetsTheRating() {
        connectParent()
        parent.onEvent(LinkEvent.QualityChanged(CoreQuality.Poor, null), clock.now)
        parent.onStatus(status(LinkState.RECONNECTING), clock.now)
        assertEquals(UiQuality.UNKNOWN, parent.state.value.link.quality)
    }

    @Test
    fun theCoreRatingMapsOneToOne() {
        assertEquals(UiQuality.GOOD, LinkMapping.rating(CoreQuality.Good))
        assertEquals(UiQuality.SLOW, LinkMapping.rating(CoreQuality.Slow(2u)))
        assertEquals(UiQuality.POOR, LinkMapping.rating(CoreQuality.Poor))
        assertEquals(SlowCause.RELAYED, LinkMapping.slowCause(QualityCause.RELAYED))
        assertNull(LinkMapping.slowCause(null))
    }

    @Test
    fun theIceRttReachesTheDiagnostics() {
        connectParent()
        parent.onRtt(42L)
        assertEquals(42L, parent.state.value.link.rttMs)
    }

    // spec: audio-monitoring/audio-does-not-resume
    @Test
    fun theCoresNoSoundFactReachesThePeerStatus() {
        connectParent()
        parent.onEvent(peer(noSound = true), clock.now)
        assertTrue(parent.state.value.peer.noSound)
        parent.onEvent(peer(noSound = false), clock.now)
        assertFalse(parent.state.value.peer.noSound)
    }

    @Test
    fun theBabysSendLeakReachesTheParentsDiagnostics() {
        connectParent()
        parent.onEvent(peer(leak = 40u), clock.now)
        assertEquals(40, parent.state.value.peer.sendLeakKbps)
    }

    // spec: audio-monitoring/browser-that-keeps-sending
    @Test
    fun aQuietSendLeakShowsTheBabyNoticeInMegabytesPerNight() {
        baby.onEvent(LinkEvent.QuietSendLeak(40u, 144u), clock.now)
        assertEquals(144, baby.state.value.quietSendMegabytes)
        baby.dismissQuietSend()
        assertNull(baby.state.value.quietSendMegabytes)
    }

    // spec: connection-status/quiet-room
    @Test
    fun livenessCountsWholeSecondsSinceTheLastContactWhileConnected() {
        val link = LinkUi(phase = LinkPhase.CONNECTED, lastAliveElapsedMs = 10_000)
        assertEquals(7, livenessSeconds(link, 17_900))
        assertEquals(0, livenessSeconds(link, 9_000))
        assertNull(livenessSeconds(link.copy(phase = LinkPhase.RECONNECTING), 17_900))
        assertNull(livenessSeconds(link.copy(lastAliveElapsedMs = null), 17_900))
    }
}
