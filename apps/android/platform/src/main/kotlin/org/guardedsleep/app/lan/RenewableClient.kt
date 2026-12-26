package org.guardedsleep.app.lan

/**
 * The client that resolves go through, replaced when it is stuck. Android 10's NsdService keeps the
 * pending resolve per client (one client per `NsdManager`) and clears it only on an answer or an
 * error, never by time: after one unanswered resolve every later one on that client fails with
 * "already active". There is no public call to cancel it or to disconnect, so only another client
 * helps. It lives as long as the process, or a new browse would get the stuck one back. Once no
 * more may be made, the known ones are gone round: a client whose resolve was answered late, or
 * given up by a browse that ended, is free again.
 */
internal class RenewableClient<C : Any>(first: C, private val fresh: () -> C?) {
    private val known = mutableListOf(first)
    private var index = 0

    val current: C
        @Synchronized get() = known[index]

    @Synchronized
    fun renew() {
        if (known.size > MAX_RENEWALS) {
            index = (index + 1) % known.size
            return
        }
        known.add(fresh() ?: return)
        index = known.lastIndex
    }

    companion object {
        // An abandoned client keeps an idle thread until the process ends, so they are limited.
        const val MAX_RENEWALS = 8
    }
}
