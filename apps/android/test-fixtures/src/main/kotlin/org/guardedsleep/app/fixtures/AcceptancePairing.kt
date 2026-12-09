package org.guardedsleep.app.fixtures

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
}
