package org.guardedsleep.app.outputs

import java.util.concurrent.ScheduledExecutorService
import org.guardedsleep.app.link.Clock

/** Where an output sends its events (one webhook URL for now; MQTT joins in a later slice). */
data class OutputDestination(val url: String)

/** Why a send failed; each case has its own text in Settings (design D9). */
sealed interface FailureReason {
    data object NotReachable : FailureReason

    data object NotLocalNotEncrypted : FailureReason

    data object CertificateError : FailureReason

    data class Rejected(val code: Int) : FailureReason
}

sealed interface SendOutcome {
    data object Delivered : SendOutcome

    data class Failed(val reason: FailureReason) : SendOutcome
}

/** One bounded try (5 s at most) of one event; the HTTP and MQTT senders implement it. */
fun interface OutputSender {
    fun send(destination: OutputDestination, body: String): SendOutcome
}

/**
 * The delivery queue of one output (design D6): at most 50 events, each tried at 0, 5 and 15 s
 * after it was queued, dropped when monitoring stops or the destination changes. The local alert
 * never waits for it. Red stub of slice 4: sends once, keeps no queue.
 */
class OutputDelivery(
    private val sender: OutputSender,
    private val executor: ScheduledExecutorService,
    @Suppress("unused") private val clock: Clock,
) {
    @Volatile private var destination: OutputDestination? = null

    /** Turns the output on, off (null) or to another destination; queued events are dropped. */
    fun configure(destination: OutputDestination?) {
        this.destination = destination
    }

    /** A non-blocking offer of one event body; sent on the executor. */
    fun offer(body: String) {
        val target = destination ?: return
        executor.execute { sender.send(target, body) }
    }

    /** Monitoring stopped or the role changed: the queue is dropped. */
    fun stop() = Unit

    /** "Send test event": one try, no retry, the outcome is the result shown to the parent. */
    fun sendTest(): SendOutcome = SendOutcome.Delivered
}
