package org.guardedsleep.app.net

/**
 * The one rule of cleartext (add-offline-lan design "Android cleartext"): only an RFC 1918 IPv4 or
 * an RFC 4193 unique-local IPv6 LITERAL is private. It mirrors the invite grammar of the core
 * (`crates/guardedsleep-core/src/invite/address.rs`): `Ipv4Addr::is_private`, and IPv6 whose first
 * segment is in `fc00::/7`. Everything else is refused: host names, link-local, 100.64/10,
 * loopback, the unspecified address, IPv4-mapped and NAT64 forms (the first segment is not
 * `fc00::/7`), decimal, octal and hex IPv4 forms, and zone ids.
 *
 * Pure parsing, no resolver: a host name is refused by its syntax, never looked up. The range
 * predicates come from [AddressClassifier], the one classifier that the `AlertOutput` policy also
 * uses on resolved addresses (add-local-alert-outputs D2).
 */
object PrivateAddressCheck {
    /** [host] is the bare host of a URL, with or without the brackets of an IPv6 literal. */
    fun isPrivateLiteral(host: String): Boolean {
        val bracketed = host.startsWith("[") && host.endsWith("]") && host.length > 2
        return if (bracketed) isUniqueLocal(host.substring(1, host.length - 1))
        else if (host.contains(':')) isUniqueLocal(host) else isRfc1918(host)
    }

    private fun isRfc1918(host: String): Boolean {
        val octets = parseIpv4(host) ?: return false
        return AddressClassifier.isRfc1918(octets[0], octets[1])
    }

    /** The four octets of a canonical dotted-decimal IPv4 literal; null for anything else. */
    private fun parseIpv4(text: String): List<Int>? {
        val octets = text.split('.').map { decimalOctet(it) }
        return octets.filterNotNull().takeIf {
            octets.size == IPV4_OCTETS && it.size == octets.size
        }
    }

    /** 0..255 as canonical decimal text: ASCII digits, no sign, no leading zero. */
    private fun decimalOctet(text: String): Int? {
        val canonical =
            text.isNotEmpty() &&
                text.length <= 3 &&
                text.all { it in '0'..'9' } &&
                (text == "0" || !text.startsWith('0'))
        return text.toIntOrNull()?.takeIf { canonical && it <= 255 }
    }

    private fun isUniqueLocal(text: String): Boolean {
        val first = firstSegment(text) ?: return false
        return AddressClassifier.isUniqueLocal(first)
    }

    /**
     * The first 16-bit segment of a well-formed IPv6 literal without zone id; null if malformed.
     */
    private fun firstSegment(text: String): Int? {
        val halves = text.split("::", limit = 3)
        if (halves.size > 2) return null
        val head = groups(halves[0]) ?: return null
        val tail = if (halves.size == 2) groups(halves[1]) else emptyList()
        val total = head.size + (tail?.size ?: 0)
        val fits = if (halves.size == 2) total <= MAX_GROUPS_WITH_GAP else total == GROUPS
        // An empty head before "::" starts with zero; without a gap the head has all eight groups.
        return if (tail != null && fits) head.firstOrNull() ?: 0 else null
    }

    /**
     * The 16-bit values of a colon-separated run; an empty run is empty. A last group with dots is
     * an embedded canonical IPv4 address and counts as two groups. Null when malformed.
     */
    private fun groups(run: String): List<Int>? {
        if (run.isEmpty()) return emptyList()
        val parts = run.split(':')
        val out = ArrayList<Int>()
        for ((i, part) in parts.withIndex()) {
            if (part.contains('.') && i == parts.lastIndex) {
                if (parseIpv4(part) == null) return null
                out += listOf(0, 0)
            } else {
                out += hexGroup(part) ?: return null
            }
        }
        return out
    }

    private fun hexGroup(text: String): Int? {
        val ok =
            text.length in 1..4 && text.all { it in '0'..'9' || it in 'a'..'f' || it in 'A'..'F' }
        return if (ok) text.toInt(HEX) else null
    }

    private const val IPV4_OCTETS = 4
    private const val GROUPS = 8
    private const val MAX_GROUPS_WITH_GAP = 7
    private const val HEX = 16
}
