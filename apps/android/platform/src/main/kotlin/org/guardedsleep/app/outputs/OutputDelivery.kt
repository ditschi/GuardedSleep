package org.guardedsleep.app.outputs

import android.util.Log
import java.util.concurrent.ScheduledExecutorService
import java.util.concurrent.TimeUnit
import org.guardedsleep.app.link.Clock
import uniffi.guardedsleep_core.OutputEvent
import uniffi.guardedsleep_core.renderOutputJson

/** Where an output sends its events (one webhook URL for now; MQTT joins in a later slice). */
data class OutputDestination(val url: String)

/** Why a send failed; each case has its own text in Settings (design D9). */
sealed interface FailureReason {
    /** Fixed lowercase words for the debug log (design D8): never built from an exception. */
    val text: String

    data object NotReachable : FailureReason {
        override val text = "not reachable"
    }

    data object Timeout : FailureReason {
        override val text = "timeout"
    }

    data object NotLocalNotEncrypted : FailureReason {
        override val text = "not local and not encrypted"
    }

    data object CertificateError : FailureReason {
        override val text = "certificate error"
    }

    /** First contact with an unknown certificate (D7 trust step): only the handshake happened. */
    data class CertificateUntrusted(val sha256: String) : FailureReason {
        override val text = "certificate not trusted"
    }

    /** A pinned destination presented another certificate (D7). */
    data class CertificateChanged(val sha256: String) : FailureReason {
        override val text = "certificate changed"
    }

    data class Rejected(val code: Int) : FailureReason {
        override val text = "rejected"
    }
}

sealed interface SendOutcome {
    data object Delivered : SendOutcome

    data class Failed(val reason: FailureReason) : SendOutcome
}

/** One bounded try (5 s at most) of one event; the HTTP and MQTT senders implement it. */
fun interface OutputSender {
    fun send(destination: OutputDestination, body: String): SendOutcome
}

/** Where the parent's link runner sends the copies of its alert events (design D1). */
interface OutputSink {
    /** A non-blocking offer of one event body. */
    fun offer(body: String)

    /** The link to the baby is verified again after an outage (the core's `LinkRestored`). */
    fun linkRestored() {}

    /** Monitoring stopped or the role changed: queued events are dropped. */
    fun stop()
}

/** Several outputs (webhook, MQTT) behind one sink: each queues and retries on its own. */
class OutputFanOut(private vararg val sinks: OutputSink) : OutputSink {
    override fun offer(body: String) = sinks.forEach { it.offer(body) }

    override fun linkRestored() = sinks.forEach { it.linkRestored() }

    override fun stop() = sinks.forEach { it.stop() }
}

/**
 * The delivery queue of one output (design D6): at most 50 events (the oldest are dropped), each
 * tried at 0, 5 and 15 s after it was queued, dropped when monitoring stops or the destination
 * changes. The local alert never waits for it: [offer] only queues and schedules on [executor],
 * where the (blocking, 5 s bounded) [sender] runs.
 */
class OutputDelivery(
    private val sender: OutputSender,
    private val executor: ScheduledExecutorService,
    private val clock: Clock,
    private val testBody: () -> String = {
        renderOutputJson(OutputEvent.Test, clock.wallMs().toULong())
    },
    /** The output's name in the debug log, a fixed word (never a host or URL). */
    private val label: String = "webhook",
    /** Hears the end of every alert event and the test outcome; null in tests that ignore it. */
    private val health: OutputHealth? = null,
) : OutputSink {
    private class Entry(val body: String, val destination: OutputDestination, val queuedAtMs: Long)

    private val lock = Any()
    private val queue = ArrayDeque<Entry>()
    private var destination: OutputDestination? = null

    /** Turns the output on, off (null) or to another destination; queued events are dropped. */
    fun configure(destination: OutputDestination?) {
        synchronized(lock) {
            this.destination = destination
            queue.clear()
        }
        // Another destination starts clean; a failure of the old one says nothing about it.
        health?.delivered(label)
    }

    /** A non-blocking offer of one event body; tries run on the executor. */
    override fun offer(body: String) {
        val entry =
            synchronized(lock) {
                val target = destination ?: return
                Entry(body, target, clock.elapsedMs()).also {
                    queue.addLast(it)
                    while (queue.size > MAX_QUEUED) queue.removeFirst()
                }
            }
        executor.execute { attempt(entry, 0) }
    }

    private fun attempt(entry: Entry, tryNo: Int) {
        if (synchronized(lock) { entry !in queue }) return
        val outcome = sender.send(entry.destination, entry.body).also(::logFailure)
        val next = RETRY_AT_MS.getOrNull(tryNo)
        if (outcome is SendOutcome.Delivered) health?.delivered(label)
        if (outcome is SendOutcome.Delivered || next == null) {
            synchronized(lock) { queue.remove(entry) }
            if (outcome is SendOutcome.Failed) health?.failed(label, clock.wallMs())
            return
        }
        val delay = (entry.queuedAtMs + next - clock.elapsedMs()).coerceAtLeast(0)
        executor.schedule({ attempt(entry, tryNo + 1) }, delay, TimeUnit.MILLISECONDS)
    }

    /** Monitoring stopped or the role changed: the queue is dropped. */
    override fun stop() = synchronized(lock) { queue.clear() }

    /** "Send test event": one try, no retry, the outcome is the result shown to the parent. */
    fun sendTest(): SendOutcome {
        val target =
            synchronized(lock) { destination }
                ?: return SendOutcome.Failed(FailureReason.NotReachable)
        // A failing test shows its own result; only a delivery clears the hint.
        return sender.send(target, testBody()).also {
            logFailure(it)
            if (it is SendOutcome.Delivered) health?.delivered(label)
        }
    }

    /** Output kind and failure class only; the URL, host and exception text never reach a log. */
    private fun logFailure(outcome: SendOutcome) {
        if (outcome is SendOutcome.Failed) {
            runCatching { Log.w(TAG, "$label: ${outcome.reason.text}") }
        }
    }

    private companion object {
        const val TAG = "GsOutputs"
        const val MAX_QUEUED = 50

        /** Delay of the second and third try after the event was queued (the first is at once). */
        val RETRY_AT_MS = listOf(5_000L, 15_000L)
    }
}
