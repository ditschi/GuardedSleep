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
    fun check(url: String, confirmedHosts: Set<String> = emptySet()): SaveResult {
        val target = parse(url) ?: return SaveResult.Refused(RefusalReason.InvalidUrl)
        val addresses =
            target.literal?.let { listOf(it) }
                ?: try {
                    resolve(target.host).ifEmpty { null }
                } catch (_: Exception) {
                    null
                }
                ?: return SaveResult.Refused(RefusalReason.NotReachable)
        val classes = addresses.map { AddressClass.of(it) }
        return when {
            classes.any { it == AddressClass.Refused } -> SaveResult.Refused(RefusalReason.Loopback)
            // A name is local only when every address is local; one other address refuses the set.
            classes.all { it.isLocal } -> SaveResult.Saved
            !target.encrypted -> SaveResult.Refused(RefusalReason.InternetInClear)
            target.host in confirmedHosts -> SaveResult.Saved
            else -> SaveResult.NeedsWarning(target.host)
        }
    }

    private class Target(val host: String, val encrypted: Boolean, val literal: InetAddress?)

    private fun parse(url: String): Target? {
        if (url.any { it == '\\' || it.isWhitespace() || it.isISOControl() }) return null
        val sep = url.indexOf("://")
        if (sep < 0) return null
        val scheme = url.substring(0, sep).lowercase()
        if (scheme !in SCHEMES) return null
        val authority = url.substring(sep + 3).takeWhile { it != '/' && it != '?' && it != '#' }
        if ('@' in authority) return null
        val host: String
        val port: String?
        if (authority.startsWith("[")) {
            val end = authority.indexOf(']')
            if (end < 0) return null
            host = authority.substring(1, end)
            val rest = authority.substring(end + 1)
            if (rest.isNotEmpty() && !rest.startsWith(":")) return null
            port = rest.removePrefix(":").takeIf { rest.isNotEmpty() }
        } else {
            val parts = authority.split(":")
            if (parts.size > 2) return null
            host = parts[0]
            port = parts.getOrNull(1)
        }
        if (host.isEmpty()) return null
        if (
            port != null &&
                (port.isEmpty() ||
                    !port.all { it in '0'..'9' } ||
                    port.length > 5 ||
                    port.toInt() !in 1..65535)
        )
            return null
        val literal = literalOf(host, bracketed = authority.startsWith("[")) ?: return null
        if (literal === NONE) return noLiteral(host, scheme)
        return Target(host.lowercase(), scheme in ENCRYPTED, literal)
    }

    private fun noLiteral(host: String, scheme: String): Target? =
        // Digits and dots that are not a strict dotted quad (2130706433, 0x7f.1, 1.2.3) are
        // forms some resolvers expand to an address; refuse them instead of guessing.
        if (host.all { it in '0'..'9' || it == '.' } || host.startsWith("0x", ignoreCase = true))
            null
        else Target(host.lowercase(), scheme in ENCRYPTED, null)

    /** The literal address, [NONE] for a host name, null for a malformed literal. */
    private fun literalOf(host: String, bracketed: Boolean): InetAddress? {
        if (bracketed) {
            if (':' !in host) return null
            return runCatching { InetAddress.getByName(host) }.getOrNull()
        }
        val quad = host.split(".")
        val strict =
            quad.size == 4 &&
                quad.all { it.length in 1..3 && it.all { c -> c in '0'..'9' } && it.toInt() <= 255 }
        if (!strict) return NONE
        return runCatching { InetAddress.getByName(host) }.getOrNull()
    }

    private companion object {
        val SCHEMES = setOf("http", "https", "mqtt", "mqtts")
        val ENCRYPTED = setOf("https", "mqtts")
        // Marker for "this is a host name": a distinct instance, compared by identity.
        val NONE: InetAddress = InetAddress.getByAddress(byteArrayOf(0, 0, 0, 0))
    }
}
