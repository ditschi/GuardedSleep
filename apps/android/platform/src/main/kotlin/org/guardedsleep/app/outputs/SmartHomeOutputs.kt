package org.guardedsleep.app.outputs

import java.util.concurrent.ScheduledExecutorService
import okhttp3.Dns
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.SmartHomeFailure
import org.guardedsleep.app.ui.model.SmartHomeRefusal
import org.guardedsleep.app.ui.model.SmartHomeSaveResult
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.SmartHomeTestOutcome
import org.guardedsleep.app.ui.model.SmartHomeUi

/**
 * The parent's two outputs wired to the sealed settings: the webhook queue and the MQTT output, one
 * [OutputSink] for the link runner, and the settings the screen edits. A save applies the
 * destination policy first (D2) and reconfigures the running output at once.
 */
class SmartHomeOutputs(
    private val store: OutputSettingsStore,
    connections: GuardedConnections,
    executor: ScheduledExecutorService,
    clock: Clock,
    override val health: OutputHealth,
    private val newInstallId: () -> String,
    dns: Dns = Dns.SYSTEM,
) : SmartHomePort, OutputSink {
    private val policy = DestinationPolicy { dns.lookup(it) }
    private val webhook =
        OutputDelivery(
            WebhookSender(connections, dns, { store.confirmedHosts }, pinFor = store::pinFor),
            executor,
            clock,
            health = health,
        )
    private val mqtt =
        MqttOutput(
            MqttClient(
                GuardedMqttTransport(
                    connections,
                    dns,
                    { store.confirmedHosts },
                    pinFor = { key -> store.load()?.pins?.get(key) },
                ),
                clock,
            ),
            executor,
            clock,
            health,
        )
    private val sinks = OutputFanOut(webhook, mqtt)

    init {
        store.webhookUrl?.let { webhook.configure(OutputDestination(it)) }
        store.mqtt?.let(mqtt::configure)
    }

    override fun offer(body: String) = sinks.offer(body)

    override fun linkRestored() = sinks.linkRestored()

    override fun stop() = sinks.stop()

    override fun saved(): SmartHomeUi {
        val config = store.mqtt
        return SmartHomeUi(
            webhookUrl = store.webhookUrl,
            mqtt = config?.let(::entryOf),
            mqttPasswordSaved = config?.password != null,
        )
    }

    override fun saveWebhook(url: String, confirmedHost: String?): SmartHomeSaveResult =
        saveChecked(url, confirmedHost) { confirmed ->
            store.saveWebhook(url, confirmed)
            webhook.configure(OutputDestination(url))
        }

    override fun saveMqtt(entry: MqttEntry, confirmedHost: String?): SmartHomeSaveResult {
        val config = configOf(entry) ?: return refused(SmartHomeRefusal.INVALID_ADDRESS)
        return saveChecked(mqttDestinationKey(config.endpoint), confirmedHost) { confirmed ->
            store.saveMqtt(config, confirmed)
            mqtt.configure(config)
        }
    }

    /**
     * Applies the policy to [destination]; [apply] gets the host to confirm, if the check asked.
     */
    private fun saveChecked(
        destination: String,
        confirmedHost: String?,
        apply: (confirmed: String?) -> Unit,
    ): SmartHomeSaveResult {
        val warned = policy.check(destination, store.confirmedHosts)
        val result =
            if (warned is SaveResult.NeedsWarning && warned.host == confirmedHost) {
                SaveResult.Saved
            } else {
                warned
            }
        return when (result) {
            SaveResult.Saved -> {
                apply(confirmedHost.takeIf { warned is SaveResult.NeedsWarning })
                SmartHomeSaveResult.Saved
            }
            is SaveResult.NeedsWarning -> SmartHomeSaveResult.NeedsWarning(result.host)
            is SaveResult.Refused -> refused(refusalOf(result.reason))
        }
    }

    override fun clear(target: SmartHomeTarget) {
        when (target) {
            SmartHomeTarget.WEBHOOK -> {
                store.clearWebhook()
                webhook.configure(null)
            }
            SmartHomeTarget.MQTT -> {
                store.clearMqtt()
                mqtt.configure(null)
            }
        }
    }

    override fun sendTests(): List<SmartHomeTestOutcome> =
        listOfNotNull(
            store.webhookUrl?.let { outcome(SmartHomeTarget.WEBHOOK, webhook.sendTest()) },
            store.mqtt?.let { outcome(SmartHomeTarget.MQTT, mqtt.sendTest()) },
        )

    override fun trust(target: SmartHomeTarget, fingerprint: String) {
        when (target) {
            SmartHomeTarget.WEBHOOK ->
                store.webhookUrl?.let { store.trustCertificate(it, fingerprint) }
            SmartHomeTarget.MQTT ->
                store.mqtt?.let { store.trustMqttCertificate(it.endpoint, fingerprint) }
        }
    }

    private fun configOf(entry: MqttEntry): MqttConfig? {
        val host = entry.host.trim().lowercase()
        val prefix = entry.prefix.trim().ifEmpty { MqttTopics.DEFAULT_PREFIX }
        if (host.isEmpty() || entry.port !in PORTS || !MqttTopics.isValidPrefix(prefix)) return null
        val old = store.mqtt
        val user = entry.user.trim().takeIf { it.isNotEmpty() }
        // An empty password keeps the saved one while the host and the login stay.
        val kept = old?.takeIf { it.endpoint.host == host && it.user == user }?.password
        return MqttConfig(
            MqttEndpoint(host, entry.port, entry.tls),
            user,
            entry.password.ifEmpty { kept },
            prefix,
            entry.discovery,
            old?.installId ?: newInstallId(),
        )
    }

    private fun entryOf(c: MqttConfig) =
        MqttEntry(
            c.endpoint.host,
            c.endpoint.port,
            c.endpoint.tls,
            c.user.orEmpty(),
            "",
            c.prefix,
            c.discovery,
        )

    private fun refused(reason: SmartHomeRefusal) = SmartHomeSaveResult.Refused(reason)

    private fun refusalOf(reason: RefusalReason) =
        when (reason) {
            RefusalReason.InvalidUrl -> SmartHomeRefusal.INVALID_ADDRESS
            RefusalReason.NotReachable -> SmartHomeRefusal.NOT_REACHABLE
            RefusalReason.InternetInClear -> SmartHomeRefusal.INTERNET_IN_CLEAR
            RefusalReason.Loopback -> SmartHomeRefusal.LOOPBACK
        }

    private fun outcome(target: SmartHomeTarget, sent: SendOutcome): SmartHomeTestOutcome =
        when (sent) {
            SendOutcome.Delivered -> SmartHomeTestOutcome(target)
            is SendOutcome.Failed -> failureOf(target, sent.reason)
        }

    private fun failureOf(target: SmartHomeTarget, reason: FailureReason): SmartHomeTestOutcome {
        val failure =
            when (reason) {
                FailureReason.NotReachable -> SmartHomeFailure.NOT_REACHABLE
                FailureReason.Timeout -> SmartHomeFailure.TIMEOUT
                FailureReason.NotLocalNotEncrypted -> SmartHomeFailure.NOT_LOCAL_NOT_ENCRYPTED
                FailureReason.CertificateError -> SmartHomeFailure.CERTIFICATE_ERROR
                is FailureReason.CertificateUntrusted -> SmartHomeFailure.CERTIFICATE_UNTRUSTED
                is FailureReason.CertificateChanged -> SmartHomeFailure.CERTIFICATE_CHANGED
                is FailureReason.Rejected -> SmartHomeFailure.REJECTED
            }
        val fingerprint =
            when (reason) {
                is FailureReason.CertificateUntrusted -> reason.sha256
                is FailureReason.CertificateChanged -> reason.sha256
                else -> null
            }
        return SmartHomeTestOutcome(target, failure, fingerprint)
    }

    private companion object {
        val PORTS = 1..65535
    }
}
