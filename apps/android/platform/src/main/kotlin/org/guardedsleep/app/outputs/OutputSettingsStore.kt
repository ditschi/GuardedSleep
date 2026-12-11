package org.guardedsleep.app.outputs

import java.io.File
import org.guardedsleep.app.pairing.PairingCipher
import org.guardedsleep.app.pairing.SealedJsonFile
import org.guardedsleep.app.pairing.SealedRead

/**
 * The stored output settings (design D8): the whole webhook URL, the MQTT broker settings, the
 * certificate pins and the hosts whose internet warning was confirmed, sealed in a file of their
 * own with a Keystore alias of their own, so clearing it never touches the pairing key.
 */
class OutputSettingsStore(file: File, cipher: PairingCipher) {
    private val sealed = SealedJsonFile(file, cipher)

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
    fun saveWebhook(url: String, confirmedHost: String? = null) =
        update(confirmedHost) { it.copy(url = url) }

    /** The pinned leaf fingerprint (lower-case hex SHA-256) for [url]'s destination, or null. */
    @Synchronized fun pinFor(url: String): String? = load()?.pins?.get(destinationKey(url))

    /** Pins [sha256] for the saved webhook's destination; any other URL is ignored. */
    fun trustCertificate(url: String, sha256: String) {
        val key = destinationKey(url) ?: return
        pin(key, sha256) { it.url?.let(::destinationKey) == key }
    }

    /** The webhook turned off: its URL and pin go, the MQTT output stays. */
    fun clearWebhook() = turnOff(otherOutputSaved = { it.mqtt != null }) { it.copy(url = null) }

    /** Output turned off: the file and the key are deleted. */
    @Synchronized fun clear() = sealed.clear()

    /**
     * One save step for both outputs: [change] the state, remember [confirmedHost], then drop pins
     * and confirmations of destinations that no longer exist.
     */
    @Synchronized
    internal fun update(confirmedHost: String?, change: (OutputSettings) -> OutputSettings) {
        // A record that cannot be read right now is kept: starting from EMPTY would overwrite the
        // saved webhook, MQTT password and pins with a partial state. The save fails instead.
        val read = sealed.read()
        if (read is SealedRead.Unreadable) {
            throw java.io.IOException(
                "sealed output settings are unreadable; save aborted",
                read.cause,
            )
        }
        val current = (read as? SealedRead.Value)?.json?.let(OutputSettings::fromJson)
        val changed = change(current ?: OutputSettings.EMPTY)
        write(
            changed
                .copy(hosts = changed.hosts + setOfNotNull(confirmedHost))
                .keepingOnlyPinsOfSavedDestinations()
        )
    }

    /** Pins [sha256] under [key] when the saved state passes [isSavedDestination]. */
    @Synchronized
    internal fun pin(key: String, sha256: String, isSavedDestination: (OutputSettings) -> Boolean) {
        val state = load()?.takeIf(isSavedDestination) ?: return
        write(state.copy(pins = state.pins + (key to sha256.lowercase())))
    }

    /** Turns one output off with [drop]; the file goes with it when no other output is saved. */
    @Synchronized
    internal fun turnOff(
        otherOutputSaved: (OutputSettings) -> Boolean,
        drop: (OutputSettings) -> OutputSettings,
    ) {
        val state = load() ?: return
        if (otherOutputSaved(state)) write(drop(state).keepingOnlyPinsOfSavedDestinations())
        else clear()
    }

    @Synchronized internal fun <T> read(f: (OutputSettings?) -> T): T = f(load())

    internal fun write(s: OutputSettings) = sealed.write(s.toJson())

    internal fun load(): OutputSettings? =
        (sealed.read() as? SealedRead.Value)?.json?.let(OutputSettings::fromJson)

    companion object {
        const val FILE_NAME = "outputs.bin"
        const val KEY_ALIAS = "guardedsleep_outputs"
    }
}
