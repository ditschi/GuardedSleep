package org.guardedsleep.app.service

import kotlinx.coroutines.flow.Flow
import kotlinx.coroutines.flow.combine
import kotlinx.coroutines.flow.distinctUntilChanged
import org.guardedsleep.app.alerts.StatusNotifier
import org.guardedsleep.app.ui.model.LinkUi

/** What the foreground notification is built from: the link state and the dev reminder. */
data class StatusInput(val link: LinkUi, val reminder: Boolean)

/**
 * One stream for the notification, so a reminder toggle keeps the current link state and a link
 * update keeps the reminder line. Updates that change neither the shown text nor the reminder are
 * dropped.
 */
fun statusUpdates(link: Flow<LinkUi>, reminder: Flow<Boolean>): Flow<StatusInput> =
    combine(link, reminder, ::StatusInput).distinctUntilChanged { a, b ->
        a.reminder == b.reminder &&
            StatusNotifier.parentText(a.link) == StatusNotifier.parentText(b.link)
    }
