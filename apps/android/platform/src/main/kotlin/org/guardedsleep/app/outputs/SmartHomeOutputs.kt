package org.guardedsleep.app.outputs

import java.util.concurrent.ScheduledExecutorService
import okhttp3.Dns
import org.guardedsleep.app.link.Clock
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.ui.model.MqttEntry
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
            mqtt = config?.toEntry(),
            mqttPasswordSaved = config?.password != null,
        )
    }

    override fun saveWebhook(url: String, confirmed: ConfirmedHost?): SmartHomeSaveResult =
        saveChecked(OutputDestination(url), confirmed) { toConfirm ->
            store.saveWebhook(url, toConfirm?.host)
            webhook.configure(OutputDestination(url))
        }

    override fun saveMqtt(entry: MqttEntry, confirmed: ConfirmedHost?): SmartHomeSaveResult {
        val config =
            entry.toConfig(store.mqtt, newInstallId)
                ?: return refused(SmartHomeRefusal.INVALID_ADDRESS)
        return saveChecked(OutputDestination(mqttDestinationKey(config.endpoint)), confirmed) {
            toConfirm ->
            store.saveMqtt(config, toConfirm?.host)
            mqtt.configure(config)
        }
    }

    /**
     * Applies the policy to [destination]; [apply] gets the host to confirm, if the check asked.
     */
    private fun saveChecked(
        destination: OutputDestination,
        confirmed: ConfirmedHost?,
        apply: (toConfirm: ConfirmedHost?) -> Unit,
    ): SmartHomeSaveResult {
        val warned = policy.check(destination.url, store.confirmedHosts)
        val result =
            if (warned is SaveResult.NeedsWarning && warned.host == confirmed?.host) {
                SaveResult.Saved
            } else {
                warned
            }
        return when (result) {
            SaveResult.Saved -> {
                apply(confirmed.takeIf { warned is SaveResult.NeedsWarning })
                SmartHomeSaveResult.Saved
            }
            is SaveResult.NeedsWarning -> SmartHomeSaveResult.NeedsWarning(result.host)
            is SaveResult.Refused -> refused(result.reason.toUi())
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

    private fun refused(reason: SmartHomeRefusal) = SmartHomeSaveResult.Refused(reason)

    private fun outcome(target: SmartHomeTarget, sent: SendOutcome): SmartHomeTestOutcome =
        when (sent) {
            SendOutcome.Delivered -> SmartHomeTestOutcome(target)
            is SendOutcome.Failed ->
                SmartHomeTestOutcome(target, sent.reason.toUi(), sent.reason.fingerprint)
        }

    private companion object {}
}
