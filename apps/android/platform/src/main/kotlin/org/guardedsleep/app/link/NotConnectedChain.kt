package org.guardedsleep.app.link

import org.guardedsleep.app.alerts.AlertSink

/**
 * What the parent shows of the not-connected chain (`quiet-until-first-connection`): the persistent
 * "Not monitoring" notification from the first tone, the 5-minute question and the chime. The core
 * decides every moment; this only passes them to the sink and remembers what is up.
 */
internal class NotConnectedChain(private val sink: AlertSink) {
    private var notificationShown = false

    /** The 5-minute question is open (monitor-screen card). */
    var prompt = false
        private set

    fun onTone(urgent: Boolean) {
        showNotification()
        sink.chainTone(urgent)
    }

    fun onPrompt() {
        prompt = true
        sink.chainPrompt()
    }

    fun onChime() {
        prompt = false
        if (notificationShown) {
            notificationShown = false
            sink.notConnectedNotification(false)
        }
        sink.connectedChime()
    }

    /** "Keep trying": the question closes; true when one was open. The core restarts the chain. */
    fun keepTrying(): Boolean {
        if (!prompt) return false
        prompt = false
        // Showing the persistent notification again takes the question notification away.
        sink.notConnectedNotification(true)
        return true
    }

    /**
     * The notice replaces the chain (`baby-hub-five-parents`): its notification and question end.
     */
    fun end() {
        if (notificationShown || prompt) sink.notConnectedNotification(false)
        reset()
    }

    fun reset() {
        notificationShown = false
        prompt = false
    }

    private fun showNotification() {
        if (notificationShown) return
        notificationShown = true
        sink.notConnectedNotification(true)
    }
}
