package org.guardedsleep.app.outputs

import org.json.JSONArray
import org.json.JSONObject

/** Topic names of one install (design D4): `<prefix>/<install id>/{event,state,availability}`. */
object MqttTopics {
    const val DEFAULT_PREFIX = "guardedsleep"
    private const val MAX_PREFIX = 64
    private const val RESERVED = "homeassistant"

    /** No `+`, `#`, NUL or leading `$`, at most 64 characters, not `homeassistant` (design D4). */
    fun isValidPrefix(prefix: String): Boolean =
        prefix.isNotEmpty() &&
            prefix.length <= MAX_PREFIX &&
            prefix.none { it == '+' || it == '#' || it == '\u0000' } &&
            !prefix.startsWith("$") &&
            prefix != RESERVED &&
            !prefix.startsWith("$RESERVED/")

    fun event(config: MqttConfig) = base(config) + "event"

    fun state(config: MqttConfig) = base(config) + "state"

    fun availability(config: MqttConfig) = base(config) + "availability"

    /** Every topic the output ever retains for [config]: cleared when it is turned off. */
    fun retained(config: MqttConfig): List<String> =
        listOf(state(config), availability(config)) +
            if (config.discovery) MqttDiscovery.messages(config).map { it.topic } else emptyList()

    private fun base(config: MqttConfig) = "${config.prefix}/${config.installId}/"
}

/**
 * The Home Assistant discovery documents of one config (retained, QoS 1): the entities and names
 * are Home Assistant protocol constants, not app copy. The `device` carries only an identifier
 * derived from the install id, never a name; nothing else in a document names the user, the broker
 * or the login.
 */
object MqttDiscovery {
    private const val DISCOVERY_PREFIX = "homeassistant"

    private class Entity(
        val component: String,
        val objectId: String,
        val name: String,
        val fromEvents: Boolean,
        val template: String,
        val binary: Boolean = false,
    )

    private val entities =
        listOf(
            Entity(
                "binary_sensor",
                "noise_alert",
                "Noise alert",
                fromEvents = false,
                template = "{{ 'ON' if value == 'alert' else 'OFF' }}",
                binary = true,
            ),
            Entity(
                "sensor",
                "volume_step",
                "Volume step",
                fromEvents = true,
                template =
                    "{{ value_json.step if value_json.event == 'volume_step' " +
                        "else states(this.entity_id) }}",
            ),
            Entity(
                "sensor",
                "connection",
                "Connection",
                fromEvents = false,
                template = "{{ 'alarm' if value == 'connection_alarm' else 'ok' }}",
            ),
        )

    fun messages(config: MqttConfig): List<MqttMessage> {
        val node = "gs_${config.installId}"
        return entities.map { e ->
            val doc =
                JSONObject()
                    .put("name", e.name)
                    .put("unique_id", "${node}_${e.objectId}")
                    .put(
                        "state_topic",
                        if (e.fromEvents) MqttTopics.event(config) else MqttTopics.state(config),
                    )
                    .put("value_template", e.template)
                    .put("availability_topic", MqttTopics.availability(config))
                    .put("payload_available", MqttClient.ONLINE)
                    .put("payload_not_available", MqttClient.OFFLINE)
                    .put("device", JSONObject().put("identifiers", JSONArray().put(node)))
            if (e.binary) doc.put("payload_on", "ON").put("payload_off", "OFF")
            MqttMessage(
                "$DISCOVERY_PREFIX/${e.component}/$node/${e.objectId}/config",
                doc.toString(),
                retained = true,
            )
        }
    }
}
