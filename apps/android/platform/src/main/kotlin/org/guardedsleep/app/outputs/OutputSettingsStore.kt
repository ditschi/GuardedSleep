package org.guardedsleep.app.outputs

import java.io.File
import java.net.URI
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.SealedJsonFile
import org.guardedsleep.app.pairing.SealedRead
import org.json.JSONArray
import org.json.JSONObject

/**
 * The stored output settings (design D8): the whole webhook URL, the MQTT broker settings, the
 * certificate pins and the hosts whose internet warning was confirmed, sealed in a file of their
 * own with a Keystore alias of their own, so clearing it never touches the pairing key.
 */
class OutputSettingsStore(file: File, cipher: PairingCipher) {
    private val sealed = SealedJsonFile(file, cipher)

    private data class State(
        val url: String?,
        val hosts: Set<String>,
        val pins: Map<String, String>,
        val mqtt: MqttConfig?,
    ) {
        /** The destinations that exist now; a pin of any other destination is dropped. */
        fun keepingOnlyPinsOfSavedDestinations(): State {
            val keys =
                setOfNotNull(
                    url?.let(::destinationKey),
                    mqtt?.let { mqttDestinationKey(it.endpoint) },
                )
            val hostsNow = setOfNotNull(url?.let(::hostOf), mqtt?.endpoint?.host)
            return copy(
                pins = pins.filterKeys { it in keys },
                hosts = hosts.filter { it in hostsNow }.toSet(),
            )
        }
    }

    @get:Synchronized
    val webhookUrl: String?
        get() = load()?.url

    @get:Synchronized
    val confirmedHosts: Set<String>
        get() = load()?.hosts.orEmpty()

    /**
     * Saves the URL; confirmations of any other host are forgotten, an edit of the host asks again.
     * A pin survives only for the same scheme, host and port.
     */
    @Synchronized
    fun saveWebhook(url: String, confirmedHost: String? = null) {
        val old = load() ?: State(null, emptySet(), emptyMap(), null)
        write(
            old.copy(url = url, hosts = old.hosts + setOfNotNull(confirmedHost))
                .keepingOnlyPinsOfSavedDestinations()
        )
    }

    /** The pinned leaf fingerprint (lower-case hex SHA-256) for [url]'s destination, or null. */
    @Synchronized fun pinFor(url: String): String? = load()?.pins?.get(destinationKey(url))

    /** Pins [sha256] for the saved webhook's destination; any other URL is ignored. */
    @Synchronized
    fun trustCertificate(url: String, sha256: String) {
        val key = destinationKey(url) ?: return
        val state = load()?.takeIf { it.url?.let(::destinationKey) == key } ?: return
        write(state.copy(pins = state.pins + (key to sha256.lowercase())))
    }

    /** The saved MQTT output, or null when it is off. */
    @get:Synchronized
    val mqtt: MqttConfig?
        get() = load()?.mqtt

    /**
     * Saves the broker settings. Like the webhook, a pin survives only for the same scheme, host
     * and port: editing the host or port deletes it (D7); a prefix or login edit keeps it.
     */
    @Synchronized
    fun saveMqtt(config: MqttConfig, confirmedHost: String? = null) {
        val old = load() ?: State(null, emptySet(), emptyMap(), null)
        write(
            old.copy(mqtt = config, hosts = old.hosts + setOfNotNull(confirmedHost))
                .keepingOnlyPinsOfSavedDestinations()
        )
    }

    /** The pinned leaf fingerprint for [endpoint] (key `mqtts://host:port`), or null. */
    @Synchronized
    fun mqttPin(endpoint: MqttEndpoint): String? = load()?.pins?.get(mqttDestinationKey(endpoint))

    /** Pins [sha256] for the saved broker; any other endpoint is ignored. */
    @Synchronized
    fun trustMqttCertificate(endpoint: MqttEndpoint, sha256: String) {
        val state = load()?.takeIf { it.mqtt?.endpoint == endpoint } ?: return
        write(state.copy(pins = state.pins + (mqttDestinationKey(endpoint) to sha256.lowercase())))
    }

    /** MQTT turned off: its settings and pin go, the webhook stays. */
    @Synchronized
    fun clearMqtt() {
        val state = load() ?: return
        if (state.url == null) sealed.clear()
        else write(state.copy(mqtt = null).keepingOnlyPinsOfSavedDestinations())
    }

    /** Output turned off: the file and the key are deleted. */
    @Synchronized fun clear() = sealed.clear()

    private fun write(s: State) =
        sealed.write(
            JSONObject().put("h", JSONArray(s.hosts.toList())).put("p", JSONObject(s.pins)).apply {
                s.url?.let { put("u", it) }
                s.mqtt?.let { put("m", mqttJson(it)) }
            }
        )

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

    private fun load(): State? {
        val o = (sealed.read() as? SealedRead.Value)?.json ?: return null
        val hosts = o.optJSONArray("h") ?: JSONArray()
        val pins = o.optJSONObject("p") ?: JSONObject()
        return State(
            o.optString("u").takeIf { o.has("u") },
            (0 until hosts.length()).map { hosts.getString(it) }.toSet(),
            pins.keys().asSequence().associateWith { pins.getString(it) },
            o.optJSONObject("m")?.let(::mqttFrom),
        )
    }

    companion object {
        private fun hostOf(url: String): String? = runCatching { URI(url).host }.getOrNull()

        const val FILE_NAME = "outputs.bin"
        const val KEY_ALIAS = "guardedsleep_outputs"
    }
}
