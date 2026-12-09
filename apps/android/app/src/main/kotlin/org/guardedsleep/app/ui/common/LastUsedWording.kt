package org.guardedsleep.app.ui.common

import android.content.res.Resources
import org.guardedsleep.app.contract.R

/**
 * The last-used line of a connection row (`device-setup` "Last used on every connection"): today,
 * yesterday, N days ago or never, from an epoch day relative to [today].
 */
fun lastUsedText(resources: Resources, lastUsedDay: Int?, today: Int): String =
    // Not built yet (slice 3.2): every connection still reads "Never used".
    resources.getString(R.string.native_ui_connections_never_used)
