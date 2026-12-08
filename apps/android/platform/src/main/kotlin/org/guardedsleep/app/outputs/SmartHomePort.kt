package org.guardedsleep.app.outputs

import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.SmartHomeRefusal
import org.guardedsleep.app.ui.model.SmartHomeSaveResult
import org.guardedsleep.app.ui.model.SmartHomeTarget
import org.guardedsleep.app.ui.model.SmartHomeTestOutcome
import org.guardedsleep.app.ui.model.SmartHomeUi

/** The host the user confirmed in the privacy warning of a save. */
@JvmInline value class ConfirmedHost(val host: String)

/**
 * What the controller needs of the smart home outputs: the settings the screen shows and changes,
 * and the [health] of the deliveries. The defaults are inert (no output), for tests that bring only
 * a health.
 */
interface SmartHomePort {
    val health: OutputHealth

    /** The saved settings for the screen (without the failure time, which the controller adds). */
    fun saved(): SmartHomeUi = SmartHomeUi()

    fun saveWebhook(url: String, confirmed: ConfirmedHost?): SmartHomeSaveResult =
        SmartHomeSaveResult.Refused(SmartHomeRefusal.INVALID_ADDRESS)

    fun saveMqtt(entry: MqttEntry, confirmed: ConfirmedHost?): SmartHomeSaveResult =
        SmartHomeSaveResult.Refused(SmartHomeRefusal.INVALID_ADDRESS)

    fun clear(target: SmartHomeTarget) {}

    fun sendTests(): List<SmartHomeTestOutcome> = emptyList()

    fun trust(target: SmartHomeTarget, fingerprint: String) {}
}
