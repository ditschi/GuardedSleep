package org.guardedsleep.app.fixtures

import java.net.ConnectException
import java.util.concurrent.CopyOnWriteArrayList
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.outputs.MqttEndpoint
import org.guardedsleep.app.outputs.MqttLink
import org.guardedsleep.app.outputs.MqttTransport
import org.guardedsleep.app.outputs.OutputDestination
import org.guardedsleep.app.outputs.OutputSender
import org.guardedsleep.app.outputs.SendOutcome

/** One try the fake sender saw, with the virtual time and how many noise alerts had started. */
data class SendTry(
    val atMs: Long,
    val wallMs: Long,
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
        log += SendTry(clock.elapsedMs(), clock.wallMs(), destination, body, alertsStarted())
        return outcome
    }
}

/** One connection attempt to the MQTT broker, with the virtual time and the alerts started. */
data class MqttTry(val atMs: Long, val alertsStarted: Int)

/** An [MqttTransport] whose broker can be down: every attempt is recorded and refused. */
class FakeMqttTransport(
    private val clock: Clock,
    private val alertsStarted: () -> Int = { 0 },
    @Volatile var down: Boolean = true,
) : MqttTransport {
    private val log = CopyOnWriteArrayList<MqttTry>()

    val attempts: List<MqttTry>
        get() = log.toList()

    override fun open(endpoint: MqttEndpoint): MqttLink {
        log += MqttTry(clock.elapsedMs(), alertsStarted())
        check(down) { "only a down broker is modelled" }
        throw ConnectException("broker down")
    }
}
