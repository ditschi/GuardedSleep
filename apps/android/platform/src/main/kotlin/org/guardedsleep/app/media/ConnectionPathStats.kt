package org.guardedsleep.app.media

import org.guardedsleep.app.ui.model.ConnectionPath

/**
 * One entry of a WebRTC stats report, without the libwebrtc type (keeps the logic JVM-testable).
 */
data class StatEntry(val type: String, val members: Map<String, Any?>)

/** RFC 1918, link-local and IPv6 unique-local addresses, as the web client's `PRIVATE_ADDRESS`. */
private val PRIVATE_ADDRESS =
    Regex(
        "^(10\\.|192\\.168\\.|172\\.(1[6-9]|2\\d|3[01])\\.|169\\.254\\.|f[cd][0-9a-f]{2}:|fe80:)",
        RegexOption.IGNORE_CASE,
    )

/**
 * How the selected candidate pair runs: relayed through TURN, on the LAN between private addresses,
 * otherwise over the internet; null while no pair is selected (`diag_connection_path`).
 */
fun connectionPathOf(stats: Map<String, StatEntry>): ConnectionPath? {
    val pairId =
        stats.values.firstNotNullOfOrNull {
            if (it.type == "transport") it.members["selectedCandidatePairId"] as? String else null
        }
    val pair = pairId?.let { stats[it] } ?: return null
    val local = (pair.members["localCandidateId"] as? String)?.let { stats[it] } ?: return null
    val remote = (pair.members["remoteCandidateId"] as? String)?.let { stats[it] } ?: return null
    val localType = local.members["candidateType"]
    val remoteType = remote.members["candidateType"]
    if (localType == "relay" || remoteType == "relay") return ConnectionPath.RELAYED
    val address = (remote.members["address"] ?: remote.members["ip"])?.toString().orEmpty()
    return if (remoteType == "host" && PRIVATE_ADDRESS.containsMatchIn(address)) {
        ConnectionPath.LAN
    } else {
        ConnectionPath.INTERNET
    }
}
