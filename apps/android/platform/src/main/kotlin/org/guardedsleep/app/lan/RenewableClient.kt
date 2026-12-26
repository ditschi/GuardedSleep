package org.guardedsleep.app.lan

import java.util.concurrent.Executor

/**
 * The client that resolves go through, replaced when it is stuck. Android 10's NsdService keeps the
 * pending resolve per client (one client per `NsdManager`) and clears it only on an answer or an
 * error, never by time: after one unanswered resolve every later one on that client fails with
 * "already active". There is no public call to cancel it or to disconnect, so only another client
 * helps. It lives as long as the process, or a new browse would get the stuck one back. Once no
 * more may be made, the known ones are gone round: a client is free again only when its resolve is
 * answered late. The end of a browse frees none, because it cancels nothing in the system.
 *
 * [fresh] runs on [builder] and under no lock: making a client waits for the system service. If it
 * throws, or [builder] cannot take the work, the old client stays and a later renewal tries again.
 */
internal class RenewableClient<C : Any>(
    first: C,
    private val builder: Executor,
    private val fresh: () -> C?,
) {
    private val known = mutableListOf(first)
    private var index = 0

    // Who waits for the client being made; empty while none is.
    private val waiting = ArrayList<() -> Unit>()

    val current: C
        @Synchronized get() = known[index]

    /** Changes [current] if it can, then calls [done]. */
    fun renew(done: () -> Unit) {
        val then: () -> Unit =
            synchronized(this) {
                if (known.size > MAX_RENEWALS) {
                    index = (index + 1) % known.size
                    done
                } else {
                    waiting.add(done)
                    if (waiting.size == 1) {
                        ::build
                    } else {
                        {}
                    }
                }
            }
        then()
    }

    private fun build() {
        runCatching { builder.execute { settle(runCatching(fresh).getOrNull()) } }
            .onFailure { settle(null) }
    }

    /** Takes [client] into use, if there is one, and releases whoever waits for it. */
    private fun settle(client: C?) {
        val waiters =
            synchronized(this) {
                if (client != null) {
                    known.add(client)
                    index = known.lastIndex
                }
                waiting.toList().also { waiting.clear() }
            }
        waiters.forEach { it() }
    }

    companion object {
        // Each renewal leaves the old client behind with an idle thread of its own until the
        // process
        // ends, so up to 24 idle threads. Enough for eight silent names with three attempts each.
        // After that the known clients are only gone round. If all of them are stuck, discovery on
        // Android 13 and older finds nothing more until the process restarts. The stored LAN
        // address
        // and the other mailboxes are not affected: the core opens them without discovery.
        const val MAX_RENEWALS = 24
    }
}
