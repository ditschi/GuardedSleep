package org.guardedsleep.app.fixtures

import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.outputs.OutputDestination
import org.guardedsleep.app.outputs.OutputSender
import org.guardedsleep.app.outputs.SendOutcome

/** One try the fake sender saw, with the virtual time and how many noise alerts had started. */
data class SendTry(
    val atMs: Long,
    val destination: OutputDestination,
    val body: String,
    val alertsStarted: Int,
)

/**
 * An [OutputSender] that records every try and answers with [outcome]. A webhook that does not
 * answer is `SendOutcome.Failed(NotReachable)`; each try is bounded by the caller, so the fake
 * returns at once.
 */
class FakeOutputSender(
    private val clock: Clock,
    private val alertsStarted: () -> Int = { 0 },
    @Volatile var outcome: SendOutcome = SendOutcome.Delivered,
) : OutputSender {
    private val log = CopyOnWriteArrayList<SendTry>()

    val tries: List<SendTry>
        get() = log.toList()

    override fun send(destination: OutputDestination, body: String): SendOutcome {
        log += SendTry(clock.elapsedMs(), destination, body, alertsStarted())
        return outcome
    }
}
