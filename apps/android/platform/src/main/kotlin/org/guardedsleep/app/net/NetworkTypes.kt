package org.guardedsleep.app.net

import uniffi.guardedsleep_core.NetworkType

/** The default network's kind for the link rating (`quiet-link-no-rtp` 2.4); never an address. */
object NetworkTypes {
    /** Null when the system gives no answer (no active network or no transport info). */
    fun of(wifi: Boolean?, cellular: Boolean?): NetworkType? =
        when {
            wifi == null && cellular == null -> null
            wifi == true -> NetworkType.WIFI
            cellular == true -> NetworkType.CELLULAR
            else -> NetworkType.OTHER
        }
}
