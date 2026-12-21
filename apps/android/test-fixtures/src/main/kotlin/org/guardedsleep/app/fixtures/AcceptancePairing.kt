package org.guardedsleep.app.fixtures

import java.time.Instant
import java.time.ZoneOffset
import kotlin.time.Duration
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.TurnSaveResult
import org.guardedsleep.app.ui.model.TurnServerEntry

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

    /** The user set the name of this device in Settings to [name] (empty = none). */
    fun hasDeviceNameSetTo(name: String) = me.updateSettings { it.copy(deviceName = name) }

    /**
     * The unlocked baby unit says "Connected: " with exactly these saved names, in the order the
     * parent devices connected.
     */
    fun seesConnectedParentNames(vararg names: String) =
        check(me.baby.value.connectedNames.names == names.toList()) {
            "$role names ${me.baby.value.connectedNames.names.size} parent devices, not ${names.size}"
        }

    /** The unlocked baby unit says "No parent device is connected". */
    fun seesNoConnectedParentDevice() =
        check(me.baby.value.connectedNames.names.isEmpty()) {
            "$role still names ${me.baby.value.connectedNames.names.size} connected parent devices"
        }

    /** The baby and the parent device both show the link as connected (the first verification). */
    fun seesConnected() =
        check(link.phase == LinkPhase.CONNECTED) { "$role shows ${link.phase}, not Connected" }

    /** The device lists exactly [count] saved connections. */
    fun seesSavedConnections(count: Int) =
        check(me.app.value.connections.size == count) {
            "$role lists ${me.app.value.connections.size} saved connections, not $count"
        }

    /** The PSK and pin of each saved connection now, to compare after something changed. */
    fun savedSecretsNow(): List<SavedSecret> = driver.savedSecrets(role)

    /** Every saved connection in [before] is still saved with the same PSK and pin. */
    fun seesSavedPairingsKept(before: List<SavedSecret>) {
        val now = savedSecretsNow()
        val lost = before.filter { it !in now }
        check(lost.isEmpty()) {
            "$role lost or changed ${lost.size} of ${before.size} saved pairings"
        }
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

    /** The user renames the saved connection at [position] (0 first) to [name]. */
    fun renamesSavedConnectionAt(position: Int, name: String) =
        me.renameConnection(role, me.app.value.connections[position].id, name)

    /** The user taps the trash of every saved connection and the device carries out what it may. */
    fun triesToForgetEverySavedConnection() =
        me.app.value.connections.map { it.id }.forEach { me.forgetConnection(role, it) }

    /**
     * The user forgets the saved connection called [name]; the process dies right after the forget
     * marker is written, before the record is deleted.
     */
    fun forgetsSavedConnectionNamedAndDiesAfterTheForgetMarker(name: String) {
        val id = idOf(name)
        driver.crashAfterForgetMarker(role)
        try {
            me.forgetConnection(role, id)
        } catch (_: ProcessDied) {
            // The process is gone; only the files are left.
        }
    }

    /**
     * The slot of the saved connection [name] holds a new pairing with another pairing id: the old
     * one is gone, as if its deletion had finished before the process died.
     */
    fun getsANewPairingInTheSlotOf(name: String) =
        driver.replaceSlotWithNewPairing(role, idOf(name))

    /** A forget marker ("forgetting <pairing id>") is on disk. */
    fun hasAForgetMarker() {
        val pending = driver.pendingForgetMarkers(role)
        check(pending.size == 1) { "$role keeps ${pending.size} forget markers, not 1" }
    }

    /** No forget marker is on disk. */
    fun hasNoForgetMarker() {
        val pending = driver.pendingForgetMarkers(role)
        check(pending.isEmpty()) { "$role keeps ${pending.size} forget markers" }
    }

    /** The saved connections are named exactly [names], in list order. */
    fun seesSavedConnectionsNamed(vararg names: String) {
        val shown = me.app.value.connections.map { it.name }
        check(shown == names.toList()) { "$role lists $shown, not ${names.toList()}" }
    }

    /** The saved connection at [position] (0 first) is named [name]. */
    fun seesSavedConnectionNamedAt(position: Int, name: String) {
        val shown = me.app.value.connections.getOrNull(position)?.name
        check(shown == name) { "$role names position $position $shown, not $name" }
    }

    /** The device keeps exactly [count] sealed pairing records (and keys) on disk. */
    fun hasStoredPairings(count: Int) {
        val stored = driver.storedPairings(role)
        check(stored == count) { "$role keeps $stored pairing records, not $count" }
    }

    /** Exactly the Keystore keys of these saved positions (1 first, by slot) are deleted. */
    fun hasDeletedKeysOfSlots(vararg slots: Int) {
        val deleted = driver.deletedKeySlots(role)
        check(deleted == slots.toSet()) {
            "$role deleted keys of slots $deleted, not ${slots.toSet()}"
        }
    }

    /** The oldest layout's single pairing file was never cleaned up. */
    fun hasALegacyPairingFile() = driver.damageStorage(role, StorageDamage.LEGACY_FILE)

    /** A write that was cut off left a `.tmp` file next to every record. */
    fun hasInterruptedWrites() = driver.damageStorage(role, StorageDamage.TEMP_SIBLINGS)

    /** The second saved parent device's record cannot be read at the moment. */
    fun hasARecordThatCannotBeRead() =
        driver.damageStorage(role, StorageDamage.UNREADABLE_PARENT_DEVICE)

    /** The third saved baby device's file cannot be deleted. */
    fun hasAFileThatCannotBeDeleted() =
        driver.damageStorage(role, StorageDamage.UNDELETABLE_BABY_DEVICE)

    /** The user confirms "Forget all connections"; the device does what it may. */
    fun forgetsAllConnections() {
        forgetAllResult = me.forgetAll()
    }

    /** The device reported that every connection was forgotten. */
    fun seesForgetAllSucceeded() =
        check(forgetAllResult == true) { "$role did not report that everything was forgotten" }

    /** The device said that not every connection could be forgotten. */
    fun seesForgetAllFailed() =
        check(forgetAllResult == false) { "$role reported success though a file remained" }

    /** No pairing record, `.tmp` file or legacy file is left in the device's storage. */
    fun seesNoPairingFilesLeft() {
        val left = driver.pairingFiles(role)
        check(left.isEmpty()) { "$role still holds $left" }
    }

    /** The device's storage holds exactly [count] pairing record files and nothing else. */
    fun seesPairingRecordFiles(count: Int) {
        val files = driver.pairingFiles(role)
        check(files.size == count) { "$role holds $files, not $count record files" }
    }

    /** Every Keystore key the device used for a pairing is deleted. */
    fun seesAllKeysDeleted() =
        check(driver.allKeysDeleted(role)) { "$role still holds a pairing key" }

    /** The user saved a TURN server of their own. */
    fun hasATurnServer() {
        val saved = me.setTurnServer(TurnServerEntry("turn:turn.example.org:3478", "user", "pw"))
        check(saved == TurnSaveResult.SAVED) { "$role did not save the TURN server: $saved" }
    }

    /** The TURN server the user saved is still there. */
    fun keepsItsTurnServer() =
        check(me.settings.value.turnUrl != null) { "$role lost its TURN server" }

    /** The device never shows "Connected" while [duration] passes. */
    fun staysNotConnectedFor(duration: Duration) {
        val end = driver.elapsedMs() + duration.inWholeMilliseconds
        while (driver.elapsedMs() < end) {
            driver.advance(POLL_MS)
            check(link.phase != LinkPhase.CONNECTED) { "$role showed Connected" }
        }
    }

    /**
     * The user taps the large role choice of this device and cancels the scan or invite at once.
     */
    fun choosesTheRoleAndCancels() {
        me.chooseRole(role)
        me.cancelPairing()
    }

    /** The app shows the role choice: no role is stored and no default role is set. */
    fun seesTheRoleChoice() {
        val app = me.app.value
        check(app.role == null && app.defaultRole == null) {
            "$role shows no role choice (role ${app.role}, default ${app.defaultRole})"
        }
    }

    /** The user makes [default] the default role of this device (Settings or the star). */
    fun choosesDefaultRole(default: Role) = me.setDefaultRole(default)

    /** The default role of this device is [expected]. */
    fun seesDefaultRole(expected: Role) =
        check(me.app.value.defaultRole == expected) {
            "$role has default role ${me.app.value.defaultRole}, not $expected"
        }

    /** The app opened (or resumed) in [expected], without asking. */
    fun seesItOpenedAs(expected: Role) =
        check(me.app.value.role == expected) {
            "$role opened as ${me.app.value.role}, not $expected"
        }

    /** The user marks the saved connection [name] as the one that starts automatically. */
    fun marksAsAutomaticConnection(name: String) = me.setDefaultConnection(role, idOf(name))

    /** The saved connection [name] is the automatic one, or none is when [name] is null. */
    fun seesAutomaticConnection(name: String?) {
        val marked = me.app.value.connections.filter { it.isDefault }.map { it.id }
        val expected = listOfNotNull(name?.let { idOf(it) })
        check(marked == expected) { "$role marks $marked as automatic, not $expected" }
    }

    /** The saved connection [name] is shown with the manager label. */
    fun seesManagerLabelOn(name: String) =
        check(managerOf(name)) { "$role shows no label on $name" }

    /** The saved connection [name] is shown without the manager label. */
    fun seesNoManagerLabelOn(name: String) =
        check(!managerOf(name)) { "$role shows the manager label on $name" }

    /** The user switches "May manage this baby device" on for [name]. */
    fun turnsOnManagerFor(name: String) = me.setConnectionManager(role, idOf(name), true)

    /** The user switches "May manage this baby device" off for [name]. */
    fun turnsOffManagerFor(name: String) = me.setConnectionManager(role, idOf(name), false)

    private fun managerOf(name: String) =
        me.app.value.connections.first { it.id == idOf(name) }.manager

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
