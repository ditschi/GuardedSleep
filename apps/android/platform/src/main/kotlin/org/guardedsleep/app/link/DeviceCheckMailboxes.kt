package org.guardedsleep.app.link

import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.SettingsState

/**
 * The relay mailboxes the device check probes: the active pairing's stored set, else the set a new
 * invite would carry. LAN mailboxes are not probed (they exist only while a session runs).
 */
internal fun deviceCheckMailboxUrls(
    connections: ConnectionBook,
    settings: SettingsState,
): List<String> {
    val store = connections.activeStoreOrNull()
    val stored = store?.load()
    val set =
        when {
            stored != null -> stored.mailboxes
            // A saved record that cannot be read now has a set we cannot know: probe nothing.
            store?.exists() == true -> emptyList()
            else -> storedMailboxesFor(inviteUrls(settings))
        }
    return set.filter { it.kind == "relay" }.map { it.url }
}
