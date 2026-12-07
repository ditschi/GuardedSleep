package org.guardedsleep.app.outputs

import java.io.File
import java.net.URI
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.SealedJsonFile
import org.guardedsleep.app.pairing.SealedRead
import org.json.JSONArray
import org.json.JSONObject

/**
 * The stored output settings (design D8): the whole webhook URL and the hosts whose internet
 * warning was confirmed, sealed in a file of their own with a Keystore alias of their own, so
 * clearing it never touches the pairing key.
 */
class OutputSettingsStore(file: File, cipher: PairingCipher) {
    private val sealed = SealedJsonFile(file, cipher)

    private class State(val url: String, val hosts: Set<String>, val pins: Map<String, String>)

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
        val host = hostOf(url)
        val old = load()
        val hosts = (old?.hosts.orEmpty() + setOfNotNull(confirmedHost)).filter { it == host }
        val key = destinationKey(url)
        write(State(url, hosts.toSet(), old?.pins.orEmpty().filterKeys { it == key }))
    }

    /** The pinned leaf fingerprint (lower-case hex SHA-256) for [url]'s destination, or null. */
    @Synchronized fun pinFor(url: String): String? = load()?.pins?.get(destinationKey(url))

    /** Pins [sha256] for the saved webhook's destination; any other URL is ignored. */
    @Synchronized
    fun trustCertificate(url: String, sha256: String) {
        val key = destinationKey(url) ?: return
        val state = load()?.takeIf { destinationKey(it.url) == key } ?: return
        write(State(state.url, state.hosts, mapOf(key to sha256.lowercase())))
    }

    // RED STAGE STUBS (6.1): the MQTT half of the store comes with 6.2. The broker's settings and
    // its pin live in the same sealed file; editing host or port deletes the pin (D7).
    val mqtt: MqttConfig?
        get() = null

    @Synchronized fun saveMqtt(config: MqttConfig) = Unit

    /** The pinned leaf fingerprint for [endpoint] (key `mqtts://host:port`), or null. */
    @Synchronized fun mqttPin(endpoint: MqttEndpoint): String? = null

    @Synchronized fun trustMqttCertificate(endpoint: MqttEndpoint, sha256: String) = Unit

    /** Output turned off: the file and the key are deleted. */
    @Synchronized fun clear() = sealed.clear()

    private fun write(s: State) =
        sealed.write(
            JSONObject()
                .put("u", s.url)
                .put("h", JSONArray(s.hosts.toList()))
                .put("p", JSONObject(s.pins))
        )

    private fun load(): State? {
        val o = (sealed.read() as? SealedRead.Value)?.json ?: return null
        val hosts = o.optJSONArray("h") ?: JSONArray()
        val pins = o.optJSONObject("p") ?: JSONObject()
        return State(
            o.getString("u"),
            (0 until hosts.length()).map { hosts.getString(it) }.toSet(),
            pins.keys().asSequence().associateWith { pins.getString(it) },
        )
    }

    private fun hostOf(url: String): String? = runCatching { URI(url).host }.getOrNull()

    companion object {
        const val FILE_NAME = "outputs.bin"
        const val KEY_ALIAS = "guardedsleep_outputs"
    }
}
