package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink

/**
 * The two cards that replace the monitoring screen when the baby device ends a start on purpose:
 * its places are taken (`baby-hub-five-parents`) or a manager removed this device
 * (`parent-manager-role`). Each shows once, posts one notification and ends the not-connected
 * chain; neither text names a device. OK on a card is the model's job.
 */
internal class StopCards(private val sink: AlertSink, private val chain: NotConnectedChain) {
    var placesFull = false
        private set

    var removed = false
        private set

    /**
     * Called once per removed card, before its notification (the controller deletes the pairing).
     */
    var onRemovedByManager: () -> Unit = {}

    /** True while a card shows: the reminders of the chain stay silent. */
    val showing: Boolean
        get() = placesFull || removed

    fun placesFull() {
        chain.end()
        if (placesFull) return
        placesFull = true
        sink.placesFullNotification(true)
    }

    fun removed() {
        chain.end()
        if (removed) return
        removed = true
        onRemovedByManager()
        sink.removedNotification(true)
    }

    /**
     * After a restart: the removed card the user has not acknowledged yet, without a new pairing
     * delete.
     */
    fun restoreRemoved() {
        if (removed) return
        removed = true
        sink.removedNotification(true)
    }

    /** True when a card ended. */
    fun acknowledgePlacesFull(): Boolean {
        if (!placesFull) return false
        placesFull = false
        sink.placesFullNotification(false)
        return true
    }

    /** True when the card ended. */
    fun acknowledgeRemoved(): Boolean {
        if (!removed) return false
        removed = false
        sink.removedNotification(false)
        return true
    }

    fun reset() {
        placesFull = false
        removed = false
    }
}
