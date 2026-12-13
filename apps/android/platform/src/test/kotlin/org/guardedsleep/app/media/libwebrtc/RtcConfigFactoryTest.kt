package org.guardedsleep.app.media.libwebrtc

import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.media.IceServerEntry
import org.junit.Assert.assertEquals
import org.junit.Test
import org.webrtc.PeerConnection

/** The ICE mapping of the libwebrtc engine is plain Java objects: no native library needed. */
class RtcConfigFactoryTest {
    private val core = IceServerEntry(listOf("stun:a.example", "turn:b.example"), "u", "c")

    @Test
    fun relayOnlyForcesRelayAndOtherwiseAllTransports() {
        assertEquals(
            PeerConnection.IceTransportsType.RELAY,
            RtcConfigFactory(IceConfig(relayOnly = true)).config(emptyList()).iceTransportsType,
        )
        assertEquals(
            PeerConnection.IceTransportsType.ALL,
            RtcConfigFactory(IceConfig()).config(emptyList()).iceTransportsType,
        )
    }

    @Test
    fun theCoresServersPassThroughUnchangedIncludingMissingCredentials() {
        val config =
            RtcConfigFactory(IceConfig())
                .config(listOf(core, IceServerEntry(listOf("stun:c.example"))))
        val servers = config.iceServers
        assertEquals(2, servers.size)
        assertEquals(listOf("stun:a.example", "turn:b.example"), servers[0].urls)
        assertEquals("u", servers[0].username)
        assertEquals("c", servers[0].password)
        assertEquals(listOf("stun:c.example"), servers[1].urls)
        assertEquals("", servers[1].username)
    }

    @Test
    fun theUserTurnIsAppendedWithEmptyDefaults() {
        val servers =
            RtcConfigFactory(IceConfig(turnUrl = "turn:mine.example"))
                .config(listOf(core))
                .iceServers
        assertEquals(2, servers.size)
        assertEquals(listOf("turn:mine.example"), servers[1].urls)
        assertEquals("", servers[1].username)
        assertEquals("", servers[1].password)
    }

    @Test
    fun noUserTurnAddsNothing() {
        assertEquals(0, RtcConfigFactory(IceConfig()).config(emptyList()).iceServers.size)
    }
}
