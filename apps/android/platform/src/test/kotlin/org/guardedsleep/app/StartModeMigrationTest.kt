package org.guardedsleep.app

import androidx.datastore.preferences.core.PreferenceDataStoreFactory
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.core.stringPreferencesKey
import java.io.File
import kotlinx.coroutines.CoroutineScope
import kotlinx.coroutines.Dispatchers
import kotlinx.coroutines.runBlocking
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.settings.SettingsRepository
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * `simplify-navigation`, "Default role follows the pairings": the one-time migration of "Ask every
 * time" (stored as `default_role = ask`) and the default role that follows a forget. The device
 * under test starts as after an update: the preferences hold the old value, the pairings are saved.
 */
class StartModeMigrationTest : LinkHarness() {
    private fun pairing(psk: String) = StoredPairing(psk, listOf("wss://fake.example"), false)

    /** A device that stored "Ask every time" with the given paired roles and last used role. */
    private fun askingDevice(name: String, paired: Set<Role>, last: Role?): Unit2 {
        val earlier = unit("$name-earlier", Role.BABY)
        paired.forEach { earlier.pairings[it].save(pairing("psk-$it")) }
        val scope = CoroutineScope(Dispatchers.Unconfined)
        val ds =
            PreferenceDataStoreFactory.create(scope = scope) {
                File(tmp.root, "$name.preferences_pb")
            }
        runBlocking {
            ds.edit {
                it[stringPreferencesKey("default_role")] = "ask"
                last?.let { r -> it[stringPreferencesKey("last_role")] = r.name }
            }
        }
        return unit(
            name,
            null,
            UnitOptions(settings = SettingsRepository(ds, scope), pairings = earlier.pairings),
        )
    }

    // spec: device-setup/update-from-ask-every-time
    @Test
    fun bothRolesPairedTakeTheRoleUsedLast() {
        val app = askingDevice("ask-both", setOf(Role.BABY, Role.PARENT), Role.BABY).controller.app
        assertEquals(Role.BABY, app.value.defaultRole)
        assertEquals("it opens on the baby Home", Role.BABY, app.value.role)
    }

    // spec: device-setup/update-from-ask-every-time-with-one-paired-role
    @Test
    fun onlyOnePairedRoleBecomesTheDefaultWithoutAHistory() {
        val app = askingDevice("ask-one", setOf(Role.BABY), null).controller.app
        assertEquals(Role.BABY, app.value.defaultRole)
        assertEquals("not an empty parent Home", Role.BABY, app.value.role)
    }

    // spec: device-setup/update-from-ask-every-time
    @Test
    fun bothRolesPairedWithoutAHistoryFallBackToParent() {
        val app = askingDevice("ask-none", setOf(Role.BABY, Role.PARENT), null).controller.app
        assertEquals(Role.PARENT, app.value.defaultRole)
    }

    // spec: device-setup/update-from-ask-every-time
    @Test
    fun theMigrationWritesOnlyTheDefaultRoleAndTouchesNoPairing() {
        val u = askingDevice("ask-kept", setOf(Role.BABY, Role.PARENT), Role.PARENT)
        assertEquals(Role.PARENT, u.controller.app.value.defaultRole)
        assertEquals("psk-PARENT", u.pairings[Role.PARENT].load()?.pskB64url)
        assertEquals("psk-BABY", u.pairings[Role.BABY].load()?.pskB64url)
    }

    // spec: device-setup/default-role-follows-the-forget
    @Test
    fun forgettingTheLastPairingOfTheDefaultRoleMovesTheDefaultToTheOtherRole() {
        val u = unit("follow", Role.PARENT)
        u.pairings[Role.PARENT].save(pairing("parent-psk"))
        u.pairings[Role.BABY].save(pairing("baby-psk"))
        u.controller.setDefaultRole(Role.PARENT)

        u.controller.forgetConnection(Role.PARENT, ONE)

        assertEquals(Role.BABY, u.controller.app.value.defaultRole)
        val next = unit("follow2", null, UnitOptions(settings = u.settings, pairings = u.pairings))
        assertEquals(Role.BABY, next.controller.app.value.role)
    }

    // spec: device-setup/cancelling-the-first-pairing
    @Test
    fun cancellingTheFirstPairingStoresNoRole() {
        val u = unit("cancel-first", null)
        u.controller.chooseRole(Role.PARENT)
        u.controller.cancelPairing()
        assertNull("no role is stored before a pairing is", u.controller.app.value.role)
        assertNull(u.controller.app.value.defaultRole)
    }

    // spec: device-setup/last-pairing-forgotten
    @Test
    fun forgettingTheOnlyPairingAndRestartingShowsTheRoleChoice() {
        val u = unit("last", Role.PARENT)
        u.pairings[Role.PARENT].save(pairing("parent-psk"))
        u.controller.setDefaultRole(Role.PARENT)
        u.controller.forgetConnection(Role.PARENT, ONE)

        val next = unit("last2", null, UnitOptions(settings = u.settings, pairings = u.pairings))

        assertNull("no pairing, no role", next.controller.app.value.role)
        assertNull(next.controller.app.value.defaultRole)
    }
}
