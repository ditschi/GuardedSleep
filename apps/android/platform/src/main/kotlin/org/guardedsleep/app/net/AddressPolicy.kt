package org.guardedsleep.app.net

import java.net.UnknownHostException

/**
 * Which resolved addresses an HTTP client of [GuardedConnections] may connect to. A closed set: no
 * variant allows the internet in clear text, and a new variant needs a design change (add-local-
 * alert-outputs D3).
 */
sealed interface AddressPolicy {
    /** The LAN listener rule: every address private (RFC 1918) or unique local. */
    data object LanOnly : AddressPolicy

    /**
     * The alert output rule (D2): every address local ([HostClass.isLocal]). Only an [encrypted]
     * destination may reach the internet at all; [savedLocal] is true when it was saved as local,
     * and then it sends to the internet only after the parent set [warningConfirmed].
     */
    data class AlertOutput(
        val savedLocal: Boolean,
        val encrypted: Boolean = false,
        val warningConfirmed: Boolean = false,
    ) : AddressPolicy
}

/** Why the connection check refused a host; thrown from the resolver, so nothing was connected. */
class AddressRefusedException(val host: String, val needsWarning: Boolean) :
    UnknownHostException("refused: $host")
