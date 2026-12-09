package org.guardedsleep.app.media

import uniffi.guardedsleep_core.CandidateType

/** One entry of an `RTCStatsReport`, kept free of libwebrtc types so the parser is testable. */
data class RawStat(val id: String, val type: String, val members: Map<String, Any>)

/**
 * Cumulative figures of the selected ICE candidate pair. Only the candidate type of the local
 * candidate is kept: addresses never leave the stats report.
 */
data class IceCounters(
    val rttMs: Long?,
    val requestsSent: Long,
    val responsesReceived: Long,
    val localCandidate: CandidateType?,
)

object IceStatsParser {
    /**
     * Null while no candidate pair is selected (no ICE statistics, e.g. a browser without them).
     */
    fun parse(stats: List<RawStat>): IceCounters? {
        val byId = stats.associateBy { it.id }
        val pairId =
            stats.firstOrNull { it.type == "transport" }?.members?.get("selectedCandidatePairId")
        val pair = (pairId as? String)?.let(byId::get) ?: return null
        val local = (pair.members["localCandidateId"] as? String)?.let(byId::get)
        return IceCounters(
            rttMs =
                (pair.members["currentRoundTripTime"] as? Number)?.let {
                    Math.round(it.toDouble() * 1000)
                },
            requestsSent = (pair.members["requestsSent"] as? Number)?.toLong() ?: 0L,
            responsesReceived = (pair.members["responsesReceived"] as? Number)?.toLong() ?: 0L,
            localCandidate = candidateType(local?.members?.get("candidateType") as? String),
        )
    }

    private fun candidateType(raw: String?): CandidateType? =
        when (raw) {
            "host" -> CandidateType.HOST
            "srflx",
            "prflx" -> CandidateType.SRFLX
            "relay" -> CandidateType.RELAY
            else -> null
        }
}
