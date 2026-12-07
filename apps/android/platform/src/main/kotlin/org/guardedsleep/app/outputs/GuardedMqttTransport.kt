package org.guardedsleep.app.outputs

import java.io.InputStream
import java.io.OutputStream
import java.net.Socket
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import okhttp3.Dns
import org.guardedsleep.app.net.AddressPolicy
import org.guardedsleep.app.net.CertificatePin
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.net.SocketTarget

/**
 * The production MQTT transport: the socket comes from the guarded factory (address check at each
 * connection, D3) and TLS trust is the D7 one per destination. [confirmedHosts] are the hosts whose
 * internet warning the parent confirmed; an unconfirmed host is treated as saved-local, so an
 * internet address is refused until then.
 */
class GuardedMqttTransport(
    private val connections: GuardedConnections,
    private val dns: Dns,
    private val confirmedHosts: () -> Set<String>,
    /** The pinned leaf SHA-256 (lower-case hex) of a destination key `mqtts://host:port`. */
    private val pinFor: (String) -> String? = { null },
    private val connectTimeout: Duration = 5.seconds,
) : MqttTransport {
    override fun open(endpoint: MqttEndpoint): MqttLink {
        val policy =
            AddressPolicy.AlertOutput(
                savedLocal = true,
                encrypted = endpoint.tls,
                warningConfirmed = endpoint.host in confirmedHosts(),
            )
        val socket =
            connections.openSocket(
                SocketTarget(
                    endpoint.host,
                    endpoint.port,
                    endpoint.tls,
                    pinFor(mqttDestinationKey(endpoint))?.let(::CertificatePin),
                    connectTimeout,
                ),
                policy,
                dns,
            )
        return SocketLink(socket)
    }

    private class SocketLink(private val socket: Socket) : MqttLink {
        override val input: InputStream = socket.getInputStream()
        override val output: OutputStream = socket.getOutputStream()

        override fun setReadTimeout(ms: Int) {
            socket.soTimeout = ms
        }

        override fun close() = socket.close()
    }
}
