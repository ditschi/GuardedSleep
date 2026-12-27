package org.guardedsleep.app.lan

import uniffi.guardedsleep_core.LanRelayEffect

/**
 * Makes a relay call and the delivery of its effects one step. Sockets, the ticker and the link
 * runner reach the relay from their own threads; without this a join and a leave close together
 * could deliver the older `members` frame last.
 *
 * A delivery may call back (a connection that closes leaves at once): those effects queue behind
 * the ones already waiting. [deliver] runs under the lock, so it may only enqueue: it must not
 * block or wait for a thread that calls [run].
 */
internal class RelayOrder(private val deliver: (LanRelayEffect) -> Unit) {
    private val lock = Any()
    private val waiting = ArrayDeque<LanRelayEffect>()
    private var delivering = false

    fun run(call: () -> List<LanRelayEffect>) {
        synchronized(lock) {
            waiting.addAll(call())
            if (delivering) return
            delivering = true
            try {
                while (waiting.isNotEmpty()) deliver(waiting.removeFirst())
            } finally {
                delivering = false
            }
        }
    }
}
