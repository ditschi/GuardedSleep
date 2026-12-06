package org.guardedsleep.app.outputs

import java.net.InetAddress

/** Why a destination was not saved; the UI maps each to a catalogue key. */
enum class RefusalReason {
    InvalidUrl,
    NotReachable,
    InternetInClear,
    Loopback,
}

/** Result of the save-time check of an output destination. */
sealed interface SaveResult {
    data object Saved : SaveResult

    /** Saved only after the parent confirms "Alerts will leave your home network" for [host]. */
    data class NeedsWarning(val host: String) : SaveResult

    data class Refused(val reason: RefusalReason) : SaveResult
}

/**
 * The `AlertOutput` policy of D2: local destinations may use clear text, everything else needs TLS
 * and a confirmed warning once per new host. [resolve] returns every address of a host name and
 * throws when the name does not resolve.
 */
class DestinationPolicy(private val resolve: (String) -> List<InetAddress>) {
    fun check(url: String, confirmedHosts: Set<String> = emptySet()): SaveResult =
        SaveResult.Refused(RefusalReason.InvalidUrl) // red: policy not implemented
}
