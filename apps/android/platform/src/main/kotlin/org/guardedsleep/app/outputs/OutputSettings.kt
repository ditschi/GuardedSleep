package org.guardedsleep.app.outputs

import java.net.URI
import org.json.JSONArray
import org.json.JSONObject

/**
 * What [OutputSettingsStore] seals: the webhook URL, the MQTT broker settings, the certificate pins
 * (by destination key) and the hosts whose internet warning was confirmed.
 */
internal data class OutputSettings(
    val url: String?,
    val hosts: Set<String>,
    val pins: Map<String, String>,
    val mqtt: MqttConfig?,
) {
    /** The destinations that exist now; a pin or confirmation of any other one is dropped. */
    fun keepingOnlyPinsOfSavedDestinations(): OutputSettings {
        val keys =
            setOfNotNull(url?.let(::destinationKey), mqtt?.let { mqttDestinationKey(it.endpoint) })
        val hostsNow = setOfNotNull(url?.let(::hostOf), mqtt?.endpoint?.host)
        return copy(
            pins = pins.filterKeys { it in keys },
            hosts = hosts.filter { it in hostsNow }.toSet(),
        )
    }

    fun toJson(): JSONObject =
        JSONObject().put("h", JSONArray(hosts.toList())).put("p", JSONObject(pins)).apply {
            url?.let { put("u", it) }
            mqtt?.let { put("m", mqttJson(it)) }
        }

    companion object {
        val EMPTY = OutputSettings(null, emptySet(), emptyMap(), null)

        fun fromJson(o: JSONObject): OutputSettings {
            val hosts = o.optJSONArray("h") ?: JSONArray()
            val pins = o.optJSONObject("p") ?: JSONObject()
            return OutputSettings(
                o.optString("u").takeIf { o.has("u") },
                (0 until hosts.length()).map { hosts.getString(it) }.toSet(),
                pins.keys().asSequence().associateWith { pins.getString(it) },
                o.optJSONObject("m")?.let(::mqttFrom),
            )
        }

        private fun mqttJson(c: MqttConfig) =
            JSONObject()
                .put("host", c.endpoint.host)
                .put("port", c.endpoint.port)
                .put("tls", c.endpoint.tls)
                .put("prefix", c.prefix)
                .put("discovery", c.discovery)
                .put("install", c.installId)
                .apply {
                    c.user?.let { put("user", it) }
                    c.password?.let { put("password", it) }
                }

        private fun mqttFrom(o: JSONObject) =
            MqttConfig(
                MqttEndpoint(o.getString("host"), o.getInt("port"), o.getBoolean("tls")),
                o.optString("user").takeIf { o.has("user") },
                o.optString("password").takeIf { o.has("password") },
                o.getString("prefix"),
                o.getBoolean("discovery"),
                o.getString("install"),
            )
    }
}

internal fun hostOf(url: String): String? = runCatching { URI(url).host }.getOrNull()
