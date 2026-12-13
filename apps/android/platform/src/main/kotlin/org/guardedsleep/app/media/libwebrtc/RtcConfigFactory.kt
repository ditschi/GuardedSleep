package org.guardedsleep.app.media.libwebrtc

import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.media.IceServerEntry
import org.webrtc.PeerConnection

/** Maps the core's per-attempt ICE servers and the engine's [IceConfig] to a libwebrtc config. */
internal class RtcConfigFactory(private val ice: IceConfig) {
    fun config(attemptServers: List<IceServerEntry>): PeerConnection.RTCConfiguration =
        PeerConnection.RTCConfiguration(iceServers(attemptServers)).apply {
            sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
            continualGatheringPolicy = PeerConnection.ContinualGatheringPolicy.GATHER_CONTINUALLY
            iceTransportsType =
                if (ice.relayOnly) PeerConnection.IceTransportsType.RELAY
                else PeerConnection.IceTransportsType.ALL
        }

    private fun iceServers(attemptServers: List<IceServerEntry>): List<PeerConnection.IceServer> =
        buildList {
            // The core's list, unchanged: URLs, user name and credential as it computed them.
            attemptServers.forEach { e ->
                val b = PeerConnection.IceServer.builder(e.urls)
                e.username?.let(b::setUsername)
                e.credential?.let(b::setPassword)
                add(b.createIceServer())
            }
            ice.turnUrl?.let { url ->
                add(
                    PeerConnection.IceServer.builder(url)
                        .setUsername(ice.turnUser ?: "")
                        .setPassword(ice.turnCredential ?: "")
                        .createIceServer()
                )
            }
        }
}
