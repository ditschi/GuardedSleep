package org.guardedsleep.app.ui.common

import android.content.res.Resources
import org.guardedsleep.app.contract.R

/**
 * The last-used line of a connection row (`device-setup` "Last used on every connection"): today,
 * yesterday, N days ago or never, from an epoch day relative to [today]. A day after [today] (the
 * clamp allows one) reads as today.
 */
fun lastUsedText(resources: Resources, lastUsedDay: Int?, today: Int): String {
    if (lastUsedDay == null) return resources.getString(R.string.native_ui_connections_never_used)
    val days = today - lastUsedDay
    return when {
        days <= 0 -> resources.getString(R.string.native_ui_connections_used_today)
        days == 1 -> resources.getString(R.string.native_ui_connections_used_yesterday)
        else ->
            resources.getQuantityString(R.plurals.native_ui_connections_used_days_ago, days, days)
    }
}
