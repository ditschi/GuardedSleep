package org.guardedsleep.app.media.libwebrtc

import org.webrtc.RTCStats
import org.webrtc.RTCStatsReport

// Pure lookups over a libwebrtc stats report, shared by the attempt peer's probes. They read
// counts and levels only, never addresses or identifiers.

internal fun Any?.asLong(): Long? = (this as? Number)?.toLong()

/** A missing or non-numeric stat counts as zero. */
internal fun Any?.asLongOrZero(): Long = asLong() ?: 0L

internal fun inboundAudio(report: RTCStatsReport): RTCStats? =
    report.statsMap.values.firstOrNull { it.type == "inbound-rtp" && it.members["kind"] == "audio" }

internal fun outboundAudio(report: RTCStatsReport): RTCStats? =
    report.statsMap.values.firstOrNull {
        it.type == "outbound-rtp" && it.members["kind"] == "audio"
    }

internal fun outboundAudioPackets(report: RTCStatsReport): Long =
    report.statsMap.values
        .filter { it.type == "outbound-rtp" && it.members["kind"] == "audio" }
        .sumOf { it.members["packetsSent"].asLongOrZero() }
