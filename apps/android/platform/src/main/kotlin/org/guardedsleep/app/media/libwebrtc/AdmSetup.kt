package org.guardedsleep.app.media.libwebrtc

import android.content.Context
import android.media.AudioAttributes
import android.media.AudioManager
import org.guardedsleep.app.media.IceConfig
import org.guardedsleep.app.media.IceServerEntry
import org.webrtc.MediaConstraints
import org.webrtc.PeerConnection
import org.webrtc.audio.JavaAudioDeviceModule

// Stateless pieces of the libwebrtc setup, kept apart from the engine that owns the state.

/** Playout goes to the alarm stream so the parent's alarm volume and DND-alarm rules apply. */
internal fun alarmAudioAttributes(): AudioAttributes =
    AudioAttributes.Builder()
        .setUsage(AudioAttributes.USAGE_ALARM)
        .setContentType(AudioAttributes.CONTENT_TYPE_SPEECH)
        .build()

internal fun rawAudioSource(context: Context): Int =
    RawCapture.audioSource(
        context
            .getSystemService(AudioManager::class.java)
            ?.getProperty(AudioManager.PROPERTY_SUPPORT_AUDIO_SOURCE_UNPROCESSED)
    )

/**
 * Raw room sound (design §2): no voice-call source and no hardware AEC/NS, so the parent hears the
 * room as it is and the noise gate sees honest levels. API:
 * `JavaAudioDeviceModule.Builder.setAudioSource` / `setUseHardware*` in webrtc-sdk 150.7871.01,
 * https://github.com/webrtc-sdk/webrtc (sdk/android/api/org/webrtc/audio/
 * JavaAudioDeviceModule.java).
 */
internal fun JavaAudioDeviceModule.Builder.rawCapture(context: Context) {
    setAudioSource(rawAudioSource(context))
        .setUseHardwareAcousticEchoCanceler(false)
        .setUseHardwareNoiseSuppressor(false)
}

/** The software processors are the `goog*` constraints: off, so nothing shapes the room sound. */
internal fun rawSourceConstraints(): MediaConstraints =
    MediaConstraints().apply {
        for (k in RawCapture.PROCESSING_CONSTRAINTS) {
            mandatory.add(MediaConstraints.KeyValuePair(k, "false"))
        }
    }

internal fun rtcConfiguration(
    ice: IceConfig,
    attemptServers: List<IceServerEntry>,
): PeerConnection.RTCConfiguration =
    PeerConnection.RTCConfiguration(iceServers(ice, attemptServers)).apply {
        sdpSemantics = PeerConnection.SdpSemantics.UNIFIED_PLAN
        continualGatheringPolicy = PeerConnection.ContinualGatheringPolicy.GATHER_CONTINUALLY
        iceTransportsType =
            if (ice.relayOnly) PeerConnection.IceTransportsType.RELAY
            else PeerConnection.IceTransportsType.ALL
    }

private fun iceServers(
    ice: IceConfig,
    attemptServers: List<IceServerEntry>,
): List<PeerConnection.IceServer> = buildList {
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
