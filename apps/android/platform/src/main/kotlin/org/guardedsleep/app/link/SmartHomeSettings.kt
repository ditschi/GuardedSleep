package org.guardedsleep.app.link

import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.flow.update
import kotlinx.coroutines.withContext
import org.guardedsleep.app.outputs.ConfirmedHost
import org.guardedsleep.app.outputs.SmartHomePort
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SmartHomeRefusal
import org.guardedsleep.app.ui.model.SmartHomeSaveResult
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.SmartHomeTestOutcome

/**
 * The Smart home part of the controller: saves and tests go through the [port] off the main thread
 * (they resolve names and connect), and the settings state follows the saved settings and the
 * delivery health, which also refreshes the readiness list ([refreshReadiness]).
 */
internal class SmartHomeSettings(
    private val port: SmartHomePort?,
    private val settings: MutableStateFlow<SettingsState>,
    private val pairings: RolePairings,
    private val refreshReadiness: () -> Unit,
) {
    init {
        settings.update { it.withSmartHome(port) }
        port?.health?.onChange(::publish)
    }

    suspend fun saveWebhook(url: String, confirmedHost: String?) = save {
        it.saveWebhook(url, confirmedHost?.let(::ConfirmedHost))
    }

    suspend fun saveMqtt(entry: MqttEntry, confirmedHost: String?) = save {
        it.saveMqtt(entry, confirmedHost?.let(::ConfirmedHost))
    }

    fun clear(target: SmartHomeTarget) {
        port?.clear(target)
        publish()
    }

    suspend fun sendTests(): List<SmartHomeTestOutcome> =
        withContext(Dispatchers.IO) { port?.sendTests().orEmpty() }

    fun trust(target: SmartHomeTarget, fingerprint: String) {
        port?.trust(target, fingerprint)
    }

    private suspend fun save(block: (SmartHomePort) -> SmartHomeSaveResult): SmartHomeSaveResult =
        withContext(Dispatchers.IO) {
            val p = port ?: return@withContext SmartHomeSaveResult.Refused(NO_OUTPUT)
            block(p).also { publish() }
        }

    /** Follows the pairings: the screen is for a device that holds a parent pairing. */
    fun refreshAvailability() {
        val paired = pairings.savedIds(Role.PARENT).isNotEmpty()
        settings.update {
            if (it.smartHome.available == paired) it
            else it.copy(smartHome = it.smartHome.copy(available = paired))
        }
    }

    private fun publish() {
        settings.update { it.withSmartHome(port) }
        refreshReadiness()
    }

    private companion object {
        val NO_OUTPUT = SmartHomeRefusal.INVALID_ADDRESS
    }
}
