package org.guardedsleep.app.outputs

/** The saved MQTT output, or null when it is off. */
val OutputSettingsStore.mqtt: MqttConfig?
    get() = read { it?.mqtt }

/**
 * Saves the broker settings. Like the webhook, a pin survives only for the same scheme, host and
 * port: editing the host or port deletes it (D7); a prefix or login edit keeps it. [confirmedHost]
 * is the host whose internet warning the parent confirmed with this save.
 */
fun OutputSettingsStore.saveMqtt(config: MqttConfig, confirmedHost: String? = null) =
    update(confirmedHost) { it.copy(mqtt = config) }

/** The pinned leaf fingerprint for [endpoint] (key `mqtts://host:port`), or null. */
fun OutputSettingsStore.mqttPin(endpoint: MqttEndpoint): String? = read {
    it?.pins?.get(mqttDestinationKey(endpoint))
}

/** Pins [sha256] for the saved broker; any other endpoint is ignored. */
fun OutputSettingsStore.trustMqttCertificate(endpoint: MqttEndpoint, sha256: String) =
    pin(mqttDestinationKey(endpoint), sha256) { it.mqtt?.endpoint == endpoint }

/** MQTT turned off: its settings and pin go, the webhook stays. */
fun OutputSettingsStore.clearMqtt() =
    turnOff(otherOutputSaved = { it.url != null }) { it.copy(mqtt = null) }
