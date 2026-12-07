package org.guardedsleep.app.outputs

import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import okhttp3.Dns
import org.guardedsleep.app.net.GuardedConnections

/**
 * The webhook output (design D5): one `POST` of the JSON body through the guarded client, each try
 * bounded by [callTimeout]. [confirmedHosts] are the internet hosts whose warning the parent
 * confirmed. Red stub of slice 4.4: reports every try as delivered.
 */
class WebhookSender(
    @Suppress("unused") private val connections: GuardedConnections,
    @Suppress("unused") private val dns: Dns,
    @Suppress("unused") private val confirmedHosts: () -> Set<String>,
    @Suppress("unused") private val callTimeout: Duration = 5.seconds,
) : OutputSender {
    override fun send(destination: OutputDestination, body: String): SendOutcome =
        SendOutcome.Delivered
}
