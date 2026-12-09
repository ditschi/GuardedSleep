package org.guardedsleep.app.fixtures

import java.time.Instant
import java.time.ZoneOffset
import org.guardedsleep.app.ui.model.PairingPhase

private const val PAIRING_WINDOW_MS = 30_000L

/**
 * Acceptance verbs of the `pairing` and `device-setup` capabilities (saved connections and setting
 * up another device). Adding a verb for them touches this file and `openspec/glossary/pairing.md`
 * only.
 */
interface PairingVerbs : DeviceContext {
    /** The device asks to set up a new connection (the baby device shows an invite). */
    fun setsUpNewDevice() = me.setUpNewDevices(role)

    /** The parent device scans the invite that [baby] shows, and the pairing gets time to run. */
    fun scansTheInviteOf(baby: AcceptanceDevice) {
        val code = checkNotNull(baby.me.pairing.value?.codePayload) { "the baby shows no invite" }
        me.submitPairingCode(code)
        driver.advance(PAIRING_WINDOW_MS)
    }

    /** The device lists exactly [count] saved connections. */
    fun seesSavedConnections(count: Int) =
        check(me.app.value.connections.size == count) {
            "$role lists ${me.app.value.connections.size} saved connections, not $count"
        }

    /** The device shows an invite for another device. */
    fun seesInvite() =
        check(me.pairing.value?.phase == PairingPhase.SHOWING_CODE) {
            "$role shows no invite (pairing state: ${me.pairing.value?.phase})"
        }

    /** The device shows no invite. */
    fun seesNoInvite() =
        check(me.pairing.value?.phase != PairingPhase.SHOWING_CODE) { "$role shows an invite" }

    /** Time passes until one hour after the next local midnight (a night across midnight). */
    fun timePassesPastMidnight() {
        val zone = ZoneOffset.UTC
        val now = Instant.ofEpochMilli(driver.wallMs()).atZone(zone)
        val past = now.toLocalDate().plusDays(1).atStartOfDay(zone).plusHours(1)
        driver.advance(past.toInstant().toEpochMilli() - driver.wallMs())
    }

    /** The saved pairing records today (local calendar day) as its last used day. */
    fun recordsTodayAsLastUsed() {
        val today = Instant.ofEpochMilli(driver.wallMs()).atZone(ZoneOffset.UTC).toLocalDate()
        val recorded = driver.lastUsedDay(role)
        check(recorded == today.toEpochDay().toInt()) {
            "$role records last used day $recorded, not today (${today.toEpochDay()})"
        }
    }

    /** The baby phone has silenced itself with its quiet-mode (Do Not Disturb) rule. */
    fun hasQuietModeOn() = driver.quietRule(true)

    /** The user forgets the saved connection at [position] (0 first) of this device's list. */
    fun forgetsSavedConnection(position: Int) {
        val list = me.app.value.connections
        me.forgetConnection(role, list[position].id)
    }

    /** The saved connections are named [names], in list order. */
    fun hasSavedConnectionsNamed(vararg names: String) {
        val list = me.app.value.connections
        check(list.size == names.size) { "$role lists ${list.size} connections, not ${names.size}" }
        names.forEachIndexed { i, name -> me.renameConnection(role, list[i].id, name) }
    }

    /** The user forgets the saved connection called [name]. */
    fun forgetsSavedConnectionNamed(name: String) = me.forgetConnection(role, idOf(name))

    /** The saved connection [name] starts monitoring at once, with no scan and no invite. */
    fun connectsWithoutScan(name: String) {
        me.startConnection(role, idOf(name))
        driver.advance(PAIRING_WINDOW_MS)
        check(me.app.value.monitoring) { "$role did not start monitoring $name" }
        check(me.pairing.value?.phase != PairingPhase.SCANNING) { "$role asked for a scan" }
    }

    private fun idOf(name: String) =
        checkNotNull(me.app.value.connections.firstOrNull { it.name == name }) {
                "$role has no saved connection named $name"
            }
            .id

    /** The phone's quiet mode (Do Not Disturb) is back to what it was before the app. */
    fun seesQuietModeRestored() =
        check(!driver.quietRuleOn()) { "$role still holds the quiet-mode rule" }

    /** The phone's quiet mode (Do Not Disturb) is still the app's. */
    fun seesQuietModeStillOn() =
        check(driver.quietRuleOn()) { "$role lost the quiet-mode rule though a pairing is left" }
}
