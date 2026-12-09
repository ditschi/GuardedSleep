package org.guardedsleep.app

import org.guardedsleep.app.fixtures.RecordingSink
import org.guardedsleep.app.link.ParentModel
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.media.StatEntry
import org.guardedsleep.app.media.connectionPathOf
import org.guardedsleep.app.ui.model.ConnectionPath
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import uniffi.guardedsleep_core.LinkState

/**
 * `alpha-connection-model` 5.3 (diagnostics): the type of the selected candidate pair, the web
 * client's `connectionPathOf` on the stats map of libwebrtc.
 */
class ConnectionPathTest {
    private fun candidate(type: String, address: String) =
        StatEntry("candidate", mapOf("candidateType" to type, "address" to address))

    private fun report(local: StatEntry, remote: StatEntry, selected: Boolean = true) =
        mapOf(
            "t" to
                StatEntry(
                    "transport",
                    if (selected) mapOf("selectedCandidatePairId" to "p") else emptyMap(),
                ),
            "p" to
                StatEntry(
                    "candidate-pair",
                    mapOf("localCandidateId" to "l", "remoteCandidateId" to "r"),
                ),
            "l" to local,
            "r" to remote,
        )

    @Test
    fun aRelayCandidateOnEitherSideIsRelayed() {
        val relay = candidate("relay", "203.0.113.5")
        val host = candidate("host", "192.168.1.9")
        assertEquals(ConnectionPath.RELAYED, connectionPathOf(report(relay, host)))
        assertEquals(ConnectionPath.RELAYED, connectionPathOf(report(host, relay)))
    }

    @Test
    fun aHostPairWithAPrivateRemoteAddressIsLan() {
        for (a in listOf("192.168.1.20", "10.0.0.7", "172.16.4.2", "fd12:3456::1", "fe80::1")) {
            assertEquals(
                a,
                ConnectionPath.LAN,
                connectionPathOf(report(candidate("host", "192.168.1.2"), candidate("host", a))),
            )
        }
    }

    @Test
    fun publicOrReflexiveAddressesAreInternet() {
        assertEquals(
            ConnectionPath.INTERNET,
            connectionPathOf(
                report(candidate("host", "192.168.1.2"), candidate("host", "198.51.100.4"))
            ),
        )
        assertEquals(
            ConnectionPath.INTERNET,
            connectionPathOf(
                report(candidate("srflx", "198.51.100.1"), candidate("srflx", "192.168.1.9"))
            ),
        )
    }

    @Test
    fun noSelectedPairIsUnknown() {
        val c = candidate("host", "192.168.1.2")
        assertNull(connectionPathOf(report(c, c, selected = false)))
    }

    @Test
    fun theParentModelShowsThePathOnlyWhileConnected() {
        val clock = FakeClock()
        val model = ParentModel(clock, RecordingSink(), RecordingEffects()) { 0.12 }
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        model.onStatus(status(LinkState.CONNECTED), clock.now)
        model.onInboundStats(InboundAudioStats(10, 0, ConnectionPath.RELAYED), clock.now)
        assertEquals(ConnectionPath.RELAYED, model.state.value.connectionPath)
        // A stats poll without a path keeps the last one.
        model.onInboundStats(InboundAudioStats(20, 0), clock.now)
        assertEquals(ConnectionPath.RELAYED, model.state.value.connectionPath)
        model.onStatus(status(LinkState.CONNECTING), clock.now)
        assertNull(model.state.value.connectionPath)
    }
}
