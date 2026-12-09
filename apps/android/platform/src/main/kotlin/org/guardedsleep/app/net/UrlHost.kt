package org.guardedsleep.app.net

import java.net.URI

/** The host only (no path, query or userinfo); null when the text is no URL or has no host. */
internal fun hostOf(url: String): String? = runCatching {
    URI(url).host
}
    .getOrNull()
    ?.takeIf { it.isNotBlank() }
