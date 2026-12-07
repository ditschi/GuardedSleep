package org.guardedsleep.app.net

/** The strict `host[:port]` reading of a URL authority that the connection guard relies on. */
internal object UrlAuthority {
    /**
     * The host of an authority (bracketed for IPv6), or null when the authority is not plain
     * `host[:port]`: no user info, backslash, blank or control character, and a decimal port.
     */
    fun hostOf(authority: String): String? {
        val plain =
            authority.isNotEmpty() && authority.all { it.code in PRINTABLE && it !in FORBIDDEN }
        val hostEnd =
            if (authority.startsWith("[")) authority.indexOf(']') + 1 else colonOrEnd(authority)
        val host = authority.substring(0, maxOf(hostEnd, 0))
        val portPart = authority.substring(maxOf(hostEnd, 0))
        val portOk = portPart.isEmpty() || (portPart.startsWith(":") && isPort(portPart.drop(1)))
        return host.takeIf { plain && hostEnd > 0 && portOk }
    }

    private fun colonOrEnd(authority: String): Int =
        authority.indexOf(':').takeIf { it >= 0 } ?: authority.length

    private fun isPort(text: String): Boolean =
        text.length in 1..PORT_DIGITS && text.all { it in '0'..'9' } && text.toInt() <= MAX_PORT

    private const val FORBIDDEN = "@\\"
    private val PRINTABLE = 0x21..0x7e
    private const val PORT_DIGITS = 5
    private const val MAX_PORT = 65535
}
