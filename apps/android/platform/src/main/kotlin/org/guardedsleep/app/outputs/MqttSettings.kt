package org.guardedsleep.app.outputs

/** The saved MQTT output, or null when it is off. */
val OutputSettingsStore.mqtt: MqttConfig?
    get() = synchronized(this) { load()?.mqtt }

/**
 * Saves the broker settings. Like the webhook, a pin survives only for the same scheme, host and
 * port: editing the host or port deletes it (D7); a prefix or login edit keeps it. [confirmedHost]
 * is the host whose internet warning the parent confirmed with this save.
 */
fun OutputSettingsStore.saveMqtt(config: MqttConfig, confirmedHost: String? = null) =
    synchronized(this) {
        val old = load() ?: OutputSettings.EMPTY
        write(
            old.copy(mqtt = config, hosts = old.hosts + setOfNotNull(confirmedHost))
                .keepingOnlyPinsOfSavedDestinations()
        )
    }

/** The pinned leaf fingerprint for [endpoint] (key `mqtts://host:port`), or null. */
fun OutputSettingsStore.mqttPin(endpoint: MqttEndpoint): String? =
    synchronized(this) { load()?.pins?.get(mqttDestinationKey(endpoint)) }

/** Pins [sha256] for the saved broker; any other endpoint is ignored. */
fun OutputSettingsStore.trustMqttCertificate(endpoint: MqttEndpoint, sha256: String) =
    synchronized(this) {
        val state = load()?.takeIf { it.mqtt?.endpoint == endpoint }
        if (state != null) {
            write(
                state.copy(pins = state.pins + (mqttDestinationKey(endpoint) to sha256.lowercase()))
            )
        }
    }

/** MQTT turned off: its settings and pin go, the webhook stays. */
fun OutputSettingsStore.clearMqtt() =
    synchronized(this) {
        val state = load()
        when {
            state == null -> Unit
            state.url == null -> clear()
            else -> write(state.copy(mqtt = null).keepingOnlyPinsOfSavedDestinations())
        }
    }
