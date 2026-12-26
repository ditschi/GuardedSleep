package org.guardedsleep.app.lan

/**
 * The client that resolves go through, replaced when it is stuck. Android 10's NsdService keeps the
 * pending resolve per client (one client per `NsdManager`) and clears it only on an answer or an
 * error, never by time: after one unanswered resolve every later one on that client fails with
 * "already active". There is no public call to cancel it or to disconnect, so only another client
 * helps. It lives as long as the process, or a new browse would get the stuck one back.
 */
internal class RenewableClient<C : Any>(first: C, private val fresh: () -> C?) {
    private var renewals = 0

    @get:Synchronized
    var current: C = first
        private set

    @Synchronized
    fun renew() {
        if (renewals >= MAX_RENEWALS) return
        current = fresh() ?: return
        renewals++
    }

    companion object {
        // An abandoned client keeps an idle thread until the process ends, so they are limited.
        const val MAX_RENEWALS = 8
    }
}
