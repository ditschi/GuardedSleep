package org.guardedsleep.app

import java.util.concurrent.atomic.AtomicInteger
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.storedMailboxesFor
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.connectionCap
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** Session role, start mode and the per-role saved connections of the link controller. */
class LinkConnectionsTest : LinkHarness() {
    // ---- session role, start mode and per-role pairings --------------------------------------

    private fun pairing(psk: String) = StoredPairing(psk, listOf("wss://fake.example"), false)

    @Test
    fun startWithoutADefaultHasNoSessionRole() {
        val u = unit("nodefault", null)
        assertNull(u.controller.app.value.role)
        assertNull(u.controller.app.value.defaultRole)
    }

    @Test
    fun startWithADefaultOpensThatRole() {
        val first = unit("withdefault1", Role.PARENT)
        first.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        first.controller.setDefaultRole(Role.PARENT)
        // A second start of the same phone (same stores).
        val second =
            unit(
                "withdefault2",
                null,
                UnitOptions(settings = first.settings, pairings = first.pairings),
            )
        assertEquals(Role.PARENT, second.controller.app.value.role)
        assertEquals(Role.PARENT, second.controller.app.value.defaultRole)
    }

    @Test
    fun restartDuringMonitoringResumesTheSessionRole() {
        val first = unit("resume1", Role.BABY)
        first.pairings.store(Role.PARENT, ONE).save(pairing("parent"))
        first.pairings.store(Role.BABY, ONE).save(pairing("baby"))
        first.controller.setDefaultRole(Role.PARENT)
        first.settings.update { it.copy(monitoringActive = true) }
        val second =
            unit("resume2", null, UnitOptions(settings = first.settings, pairings = first.pairings))
        assertEquals(Role.BABY, second.controller.app.value.role)
        assertEquals(Role.PARENT, second.controller.app.value.defaultRole)
        assertTrue(second.controller.app.value.monitoring)
    }

    @Test
    fun startingTheOtherRoleKeepsBothPairingsAndTheStartMode() {
        val u = unit("switch", Role.PARENT)
        val c = u.controller
        u.pairings[Role.PARENT].save(pairing("parent-psk"))
        u.pairings[Role.BABY].save(pairing("baby-psk"))
        c.setDefaultRole(Role.PARENT)
        assertTrue(c.app.value.paired)
        assertEquals(listOf("1"), c.app.value.parentConnections.map { it.id.value })
        assertEquals(listOf("1"), c.app.value.babyConnections.map { it.id.value })

        // Swap for one night: the baby connection starts the baby unit with its own pairing.
        c.startConnection(Role.BABY, ONE)
        assertEquals(Role.BABY, c.app.value.role)
        assertTrue(c.app.value.monitoring)
        assertEquals(Role.PARENT, c.app.value.defaultRole)
        c.stopMonitoring()
        c.startConnection(Role.PARENT, ONE)
        assertEquals(Role.PARENT, c.app.value.role)
        c.stopMonitoring()
        assertEquals("parent-psk", u.pairings[Role.PARENT].load()?.pskB64url)
        assertEquals("baby-psk", u.pairings[Role.BABY].load()?.pskB64url)

        // The next start without monitoring opens in the parent role again.
        val next = unit("switch2", null, UnitOptions(settings = u.settings, pairings = u.pairings))
        assertEquals(Role.PARENT, next.controller.app.value.role)
    }

    @Test
    fun homeListsBothRolesAndOpensTheRoleUsedLast() {
        val u = unit("both", Role.PARENT)
        u.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        u.pairings.store(Role.BABY, ONE).save(pairing("two"))
        u.pairings.rename(Role.BABY, ONE, "Travel cot")
        val c =
            unit("both2", null, UnitOptions(settings = u.settings, pairings = u.pairings))
                .controller
        val app = c.app.value
        assertEquals("both paired: the role used last", Role.PARENT, app.role)
        assertEquals(Role.PARENT, app.lastRole)
        assertEquals(listOf("1"), app.parentConnections.map { it.id.value })
        assertEquals("Travel cot", app.babyConnections.single().name)
        // Settings still has a role to show.
        assertEquals(listOf("1"), app.connections.map { it.id.value })
    }

    /** A phone on Home with both roles paired: the parent role used last is the default. */
    private fun homeUnit(name: String): Unit2 {
        val first = unit(name, Role.PARENT)
        first.pairings.store(Role.PARENT, ONE).save(pairing("parent-one"))
        first.pairings.store(Role.PARENT, TWO).save(pairing("parent-two"))
        first.pairings.store(Role.BABY, ONE).save(pairing("baby-one"))
        first.pairings.store(Role.BABY, TWO).save(pairing("baby-two"))
        val home =
            unit(
                "$name-home",
                null,
                UnitOptions(settings = first.settings, pairings = first.pairings),
            )
        assertEquals(Role.PARENT, home.controller.app.value.role)
        assertEquals(Role.PARENT, home.controller.app.value.lastRole)
        return home
    }

    @Test
    fun settingsActionsActOnTheRowsOwnRoleNotTheSessionRole() {
        val u = homeUnit("row-actions")
        val c = u.controller
        // The parent role was used last, yet a baby row acts on the baby role.
        assertTrue(c.renameConnection(Role.BABY, TWO, "Cot"))
        assertEquals("Cot", u.pairings.list(Role.BABY).single { it.id == TWO }.name)
        assertNull("the parent role is untouched", u.pairings.list(Role.PARENT).first().name)

        assertTrue(c.renameConnection(Role.PARENT, TWO, "Grandma"))
        assertEquals("Grandma", u.pairings.list(Role.PARENT).single { it.id == TWO }.name)

        c.setDefaultConnection(Role.PARENT, TWO)
        assertEquals("2", c.app.value.parentConnections.single { it.isDefault }.id.value)
        c.setDefaultConnection(Role.BABY, TWO)
        assertEquals("2", c.app.value.babyConnections.single { it.isDefault }.id.value)
        c.clearDefaultConnection(Role.PARENT)
        assertTrue(c.app.value.parentConnections.none { it.isDefault })
        assertEquals(
            "the baby default stays",
            "2",
            c.app.value.babyConnections.single { it.isDefault }.id.value,
        )
        assertEquals(Role.PARENT, c.app.value.role)
    }

    // spec: pairing/other-role-kept
    @Test
    fun forgettingARowKeepsTheOtherRolesPairings() {
        val u = homeUnit("row-forget")
        u.controller.forgetConnection(Role.BABY, ONE)
        assertEquals(listOf("2"), u.controller.app.value.babyConnections.map { it.id.value })
        assertEquals(listOf("1", "2"), u.controller.app.value.parentConnections.map { it.id.value })
        assertEquals("parent-one", u.pairings.store(Role.PARENT, ONE).load()?.pskB64url)
        assertNull(u.pairings.store(Role.BABY, ONE).load())
    }

    // spec: pairing/both-directions-paired
    @Test
    fun theSessionChoiceOfOneRoleNeverSelectsAConnectionOfTheOther() {
        val u = homeUnit("active-isolation")
        val c = u.controller
        c.chooseRole(Role.PARENT)
        c.selectConnection(TWO)
        val app = c.app.value
        assertEquals("2", app.parentConnections.single { it.selected }.id.value)
        assertEquals(
            "the baby list keeps its own default",
            "1",
            app.babyConnections.single { it.selected }.id.value,
        )
    }

    @Test
    fun startConnectionIgnoresAnUnknownConnectionAndRunningMonitoring() {
        val u = unit("start-guard", Role.PARENT)
        val c = u.controller
        u.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        c.startConnection(Role.PARENT, TWO)
        assertFalse("nothing saved in slot 2", c.app.value.monitoring)
        c.startConnection(Role.PARENT, ONE)
        assertTrue(c.app.value.monitoring)
        u.pairings.store(Role.BABY, ONE).save(pairing("baby"))
        c.startConnection(Role.BABY, ONE)
        assertEquals("no switch while monitoring", Role.PARENT, c.app.value.role)
    }

    @Test
    fun setUpNewDevicesOpensThePairingOfThatRoleWithoutAnAutomaticStart() {
        val first = autoStartParent("setup-new", mark = false)
        val starts = java.util.concurrent.atomic.AtomicInteger()
        val c = restart("setup-new2", first, starts).controller
        c.onForeground()
        c.setUpNewDevices(Role.BABY)
        assertEquals(Role.BABY, c.app.value.role)
        assertNotNull(c.pairing.value)
        c.cancelPairing()
        c.setUpNewDevices(Role.PARENT)
        assertEquals(Role.PARENT, c.app.value.role)
        assertFalse(c.app.value.monitoring)
        assertEquals(0, starts.get())
    }

    @Test
    fun setUpNewDevicesIsIgnoredWhileMonitoring() {
        val u = unit("setup-monitoring", Role.PARENT)
        u.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        u.controller.startMonitoring()
        u.controller.setUpNewDevices(Role.BABY)
        assertEquals(Role.PARENT, u.controller.app.value.role)
        assertNull(u.controller.pairing.value)
    }

    @Test
    fun forgetDeletesOnlyThePairingOfTheCurrentRole() {
        val u = unit("forget", Role.PARENT)
        u.pairings[Role.PARENT].save(pairing("parent-psk"))
        u.pairings[Role.BABY].save(pairing("baby-psk"))
        u.controller.forgetPairing()
        assertNull(u.pairings[Role.PARENT].load())
        assertEquals("baby-psk", u.pairings[Role.BABY].load()?.pskB64url)
        assertFalse(u.controller.app.value.paired)
    }

    @Test
    fun twoSavedPairingsListTheDefaultPreselectedAndOneChoicePerSession() {
        val u = unit("choice", Role.PARENT)
        val c = u.controller
        u.pairings.store(Role.PARENT, ONE).save(pairing("home-psk"))
        u.pairings.store(Role.PARENT, TWO).save(pairing("travel-psk"))
        u.pairings.rename(Role.PARENT, ONE, "Home")
        u.pairings.rename(Role.PARENT, TWO, "Travel")
        c.chooseRole(Role.PARENT)

        val app = c.app.value
        assertEquals(listOf("1", "2"), app.connections.map { it.id.value })
        assertEquals("1", app.connections.single { it.selected }.id.value)
        assertEquals("Home", app.peerName)
        assertTrue(
            "two of five saved",
            app.connectionsOf(Role.PARENT).size < app.connectionCap(Role.PARENT),
        )

        c.selectConnection(TWO)
        assertEquals("Travel", c.app.value.peerName)
        assertTrue(u.pairings.store(Role.PARENT, ONE).exists())
        assertEquals("the default is unchanged", ONE, u.pairings.defaultId(Role.PARENT))

        c.startMonitoring()
        c.selectConnection(ONE)
        assertEquals(
            "not while monitoring",
            "2",
            c.app.value.connections.single { it.selected }.id.value,
        )
        c.stopMonitoring()
        assertEquals(
            "the next start preselects the default",
            "1",
            c.app.value.connections.single { it.selected }.id.value,
        )
    }

    @Test
    fun theParentStartPairingOpensTheScanScreenUntilTheCap() {
        val u = unit("parent-scan", Role.PARENT)
        val c = u.controller
        c.chooseRole(Role.PARENT)
        c.startPairing()
        assertEquals(PairingPhase.SCANNING, c.pairing.value?.phase)
        assertFalse("no run starts before a code", c.app.value.monitoring)
        c.cancelPairing()
        assertNull(c.pairing.value)

        u.pairings.ids(Role.PARENT).forEach { u.pairings.store(Role.PARENT, it).save(pairing("p")) }
        c.startPairing()
        assertNull("at the cap nothing opens", c.pairing.value)
    }

    @Test
    fun theParentStartPairingStopsAnActiveMonitoringFirst() {
        val u = unit("parent-scan-stop", Role.PARENT)
        val c = u.controller
        u.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        c.chooseRole(Role.PARENT)
        c.startMonitoring()
        assertTrue(c.app.value.monitoring)
        c.startPairing()
        assertFalse(c.app.value.monitoring)
        assertEquals(PairingPhase.SCANNING, c.pairing.value?.phase)

        // At the cap nothing changes, monitoring included.
        u.pairings.ids(Role.PARENT).forEach { u.pairings.store(Role.PARENT, it).save(pairing("p")) }
        c.cancelPairing()
        c.startMonitoring()
        c.startPairing()
        assertTrue(c.app.value.monitoring)
        assertNull(c.pairing.value)
    }

    @Test
    fun aSubmittedCodeAfterTheScanStillPairs() {
        val u = unit("parent-scan-submit", Role.PARENT)
        val c = u.controller
        c.chooseRole(Role.PARENT)
        c.startPairing()
        c.submitPairingCode("not a code")
        assertEquals(PairingPhase.FAILED, c.pairing.value?.phase)
    }

    /**
     * A parent phone with two pairings, the second marked, onboarding done. The only paired role is
     * the default role, so a cold start opens as parent.
     */
    private fun autoStartParent(
        name: String,
        mark: Boolean = true,
    ): Unit2 {
        val u = unit(name, Role.PARENT)
        u.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        u.pairings.store(Role.PARENT, TWO).save(pairing("two"))
        if (mark) u.pairings.setDefault(Role.PARENT, TWO)
        u.controller.completeOnboarding()
        return u
    }

    /** The same phone after a cold start; [role] null keeps whatever the settings persisted. */
    private fun restart(
        name: String,
        of: Unit2,
        starts: java.util.concurrent.atomic.AtomicInteger,
    ) =
        unit(
            name,
            null,
            UnitOptions(settings = of.settings, pairings = of.pairings, hostStarts = starts),
        )

    @Test
    fun aMarkedParentDefaultStartsOnceAndNotAgainAfterStopOrRotation() {
        val starts = java.util.concurrent.atomic.AtomicInteger()
        val c = restart("auto-once2", autoStartParent("auto-once"), starts).controller
        c.onForeground()
        assertTrue(c.app.value.monitoring)
        assertEquals("2", c.app.value.connections.single { it.selected }.id.value)
        assertEquals("one host start, no resume start on top", 1, starts.get())
        c.stopMonitoring()
        c.onForeground()
        assertFalse("rotation or resume after a stop", c.app.value.monitoring)
        assertEquals(1, starts.get())
    }

    @Test
    fun aStartTapStartsTheTappedConnectionOnceWithoutAMarkedDefault() {
        val first = autoStartParent("ask", mark = false)
        val starts = java.util.concurrent.atomic.AtomicInteger()
        val c = restart("ask2", first, starts).controller
        c.onForeground()
        assertFalse("Home waits, no connection is marked", c.app.value.monitoring)
        c.startConnection(Role.PARENT, ONE)
        assertTrue(c.app.value.monitoring)
        assertEquals(
            "the tapped one",
            "1",
            c.app.value.connections.single { it.selected }.id.value,
        )
        assertFalse("a tap is not an automatic start", c.app.value.autoStarted)
        assertEquals(1, starts.get())
        c.stopMonitoring()
        c.onForeground()
        assertFalse(c.app.value.monitoring)
        assertEquals(1, starts.get())
    }

    /**
     * A parent auto-start pair switched to the baby start mode, restarted and in the foreground.
     */
    private fun babyStartModeRestart(name: String): Pair<LinkController, AtomicInteger> {
        val first = autoStartParent(name, mark = false)
        first.pairings.store(Role.BABY, ONE).save(pairing("baby"))
        first.controller.setDefaultRole(Role.BABY)
        val starts = AtomicInteger()
        val c = restart(name + "2", first, starts).controller
        c.onForeground()
        return c to starts
    }

    @Test
    fun aBabyStartModeSwitchedToParentStartsTheDefaultWithOneTap() {
        val (c, starts) = babyStartModeRestart("baby-mode")
        assertEquals(Role.BABY, c.app.value.role)
        assertFalse(c.app.value.monitoring)
        // Back on Home, one tap on the parent default connection starts it.
        c.startConnection(Role.PARENT, TWO)
        assertTrue(c.app.value.monitoring)
        assertEquals(1, starts.get())
        c.stopMonitoring()
        c.onForeground()
        assertFalse("nothing starts by itself again", c.app.value.monitoring)
        assertEquals(1, starts.get())
    }

    @Test
    fun anInviteShownByTheBabyFirstUsesUpTheAutomaticStart() {
        val (c, starts) = babyStartModeRestart("baby-first")
        c.startPairing()
        assertNotNull(c.pairing.value)
        c.cancelPairing()
        c.chooseRole(Role.PARENT)
        c.onForeground()
        assertFalse(c.app.value.monitoring)
        assertEquals(0, starts.get())
    }

    @Test
    fun chooseAnotherConnectionStopsAnAutomaticStart() {
        val first = autoStartParent("choose-other")
        val c =
            restart("choose-other2", first, java.util.concurrent.atomic.AtomicInteger()).controller
        c.onForeground()
        assertTrue(c.app.value.autoStarted)
        c.chooseAnotherConnection()
        assertFalse(c.app.value.monitoring)
        assertFalse(c.app.value.autoStarted)
        c.selectConnection(ONE)
        c.startMonitoring()
        assertTrue(c.app.value.monitoring)
        assertFalse("a manual start is not automatic", c.app.value.autoStarted)
    }

    @Test
    fun noAutomaticStartWithoutMarkOrOnboardingOrForTheBabyOrWhilePairing() {
        val noMark =
            restart(
                "auto-nomark2",
                autoStartParent("auto-nomark", mark = false),
                java.util.concurrent.atomic.AtomicInteger(),
            )
        noMark.controller.onForeground()
        assertFalse(noMark.controller.app.value.monitoring)

        val fresh = unit("auto-fresh", Role.PARENT)
        fresh.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        fresh.pairings.setDefault(Role.PARENT, ONE)
        fresh.controller.setDefaultRole(Role.PARENT)
        val freshRestart =
            restart("auto-fresh2", fresh, java.util.concurrent.atomic.AtomicInteger())
        freshRestart.controller.onForeground()
        assertFalse(freshRestart.controller.app.value.monitoring)

        val baby = unit("auto-baby", Role.BABY)
        baby.pairings.store(Role.BABY, ONE).save(pairing("one"))
        baby.pairings.setDefault(Role.BABY, ONE)
        baby.controller.completeOnboarding()
        baby.controller.setDefaultRole(Role.BABY)
        val babyRestart = restart("auto-baby2", baby, java.util.concurrent.atomic.AtomicInteger())
        babyRestart.controller.onForeground()
        assertFalse(babyRestart.controller.app.value.monitoring)

        val pairing = autoStartParent("auto-pairing")
        pairing.pairings.forget(Role.PARENT, ONE)
        val pr = restart("auto-pairing2", pairing, java.util.concurrent.atomic.AtomicInteger())
        pr.controller.startPairing()
        pr.controller.onForeground()
        assertFalse(pr.controller.app.value.monitoring)
    }

    @Test
    fun clearingTheDefaultStopsTheAutomaticStart() {
        val u =
            restart(
                "auto-clear2",
                autoStartParent("auto-clear"),
                java.util.concurrent.atomic.AtomicInteger(),
            )
        u.controller.clearDefaultConnection(Role.PARENT)
        assertTrue(u.controller.app.value.connections.none { it.isDefault })
        u.controller.onForeground()
        assertFalse(u.controller.app.value.monitoring)
    }

    @Test
    fun aRestartWhileMonitoringKeepsTheChosenConnection() {
        val first = unit("resume-choice", Role.PARENT)
        first.pairings.store(Role.PARENT, ONE).save(pairing("home-psk"))
        first.pairings.store(Role.PARENT, TWO).save(pairing("travel-psk"))
        first.controller.chooseRole(Role.PARENT)
        first.controller.setDefaultRole(Role.PARENT)
        first.controller.selectConnection(TWO)
        first.controller.startMonitoring()

        val second =
            unit(
                "resume-choice2",
                null,
                UnitOptions(settings = first.settings, pairings = first.pairings),
            )
        assertEquals("2", second.controller.app.value.connections.single { it.selected }.id.value)
        second.controller.stopMonitoring()

        val third =
            unit(
                "resume-choice3",
                null,
                UnitOptions(settings = first.settings, pairings = first.pairings),
            )
        assertEquals("1", third.controller.app.value.connections.single { it.selected }.id.value)
    }

    /** A parent phone with the saved pairings "one" (slot 1) and "two" (slot 2), role chosen. */
    private fun twoParentPairings(name: String): Unit2 {
        val u = unit(name, Role.PARENT)
        u.pairings.store(Role.PARENT, ONE).save(pairing("one"))
        u.pairings.store(Role.PARENT, TWO).save(pairing("two"))
        u.controller.chooseRole(Role.PARENT)
        return u
    }

    @Test
    fun renamingAnUnknownConnectionChangesNothing() {
        val u = twoParentPairings("rename-unknown")
        val c = u.controller
        val before = c.app.value.connections

        assertFalse(c.renameConnection(Role.PARENT, ConnectionId("9"), "Ghost"))
        assertEquals(before, c.app.value.connections)
    }

    @Test
    fun renameAndDefaultAndForgetWorkPerPairing() {
        val u = twoParentPairings("manage")
        val c = u.controller

        assertTrue(c.renameConnection(Role.PARENT, TWO, "Travel"))
        assertFalse(c.renameConnection(Role.PARENT, TWO, ""))
        c.setDefaultConnection(Role.PARENT, TWO)
        assertEquals("2", c.app.value.connections.single { it.isDefault }.id.value)

        // The selected one is the default now; forgetting the other keeps monitoring untouched.
        c.forgetConnection(Role.PARENT, ONE)
        assertEquals(listOf("2"), c.app.value.connections.map { it.id.value })
        assertEquals("two", u.pairings.store(Role.PARENT, TWO).load()?.pskB64url)
        assertTrue(
            c.app.value.connectionsOf(Role.PARENT).size < c.app.value.connectionCap(Role.PARENT)
        )

        c.forgetConnection(Role.PARENT, TWO)
        assertFalse(c.app.value.paired)
    }

    // spec: device-setup/dialog-outdated-at-confirm-failure
    @Test
    fun forgettingTheConnectionInUseIsRefusedAndDeletesNothing() {
        val u = twoParentPairings("forget-refused")
        val c = u.controller
        // The dialog was opened while "2" was idle; then "2" started monitoring.
        c.selectConnection(TWO)
        c.startMonitoring()

        c.forgetConnection(Role.PARENT, TWO)

        assertTrue(c.app.value.monitoring)
        assertEquals(listOf("1", "2"), c.app.value.connections.map { it.id.value })
        assertEquals("one", u.pairings.store(Role.PARENT, ONE).load()?.pskB64url)
        assertEquals("two", u.pairings.store(Role.PARENT, TWO).load()?.pskB64url)
    }

    // spec: device-setup/controller-refuses-to-forget-the-connection-in-use-failure-guard
    @Test
    fun aForgetOfTheConnectionInUseDeletesNothingAndItStillConnects() {
        val u = twoParentPairings("forget-in-use")
        val c = u.controller
        c.renameConnection(Role.PARENT, ONE, "Nursery")
        c.selectConnection(ONE)
        c.startMonitoring()

        c.forgetConnection(Role.PARENT, ONE)

        assertEquals(listOf("1", "2"), c.app.value.connections.map { it.id.value })
        assertEquals("Nursery", c.app.value.connections.first { it.id == ONE }.name)
        assertEquals("one", u.pairings.store(Role.PARENT, ONE).load()?.pskB64url)
        c.stopMonitoring()
        c.startConnection(Role.PARENT, ONE)
        assertTrue("connects without a scan", c.app.value.monitoring)
    }

    /** A baby unit with [count] saved parent pairings, a pause set and quiet mode on. */
    private fun babyWithPause(name: String, count: Int): Unit2 {
        val u = unit(name, Role.BABY)
        listOf(ONE, TWO).take(count).forEach {
            u.pairings.store(Role.BABY, it).save(pairing("p${it.value}"))
        }
        u.controller.chooseRole(Role.BABY)
        u.settings.update { it.copy(pauseUntilWallMs = 42L, pauseNoiseSeen = true) }
        return u
    }

    // spec: pairing/forget-on-the-baby-unit
    @Test
    fun forgettingTheLastBabyPairingCancelsThePause() {
        val u = babyWithPause("forget-last-pause", 1)

        u.controller.forgetConnection(Role.BABY, ONE)

        assertNull(u.settings.current.pauseUntilWallMs)
        assertFalse(u.settings.current.pauseNoiseSeen)
    }

    // spec: pairing/forget-one-parent-device
    @Test
    fun forgettingOneOfTwoParentPairingsKeepsThePause() {
        val u = babyWithPause("forget-one-pause", 2)

        u.controller.forgetConnection(Role.BABY, ONE)

        assertEquals(42L, u.settings.current.pauseUntilWallMs)
        assertTrue(u.settings.current.pauseNoiseSeen)
    }

    // spec: device-setup/dialog-outdated-at-confirm-failure
    @Test
    fun theControllerIgnoresAConnectionThatIsNoLongerSaved() {
        val u = twoParentPairings("forget-gone")
        val c = u.controller
        c.forgetConnection(Role.PARENT, TWO)

        c.forgetConnection(Role.PARENT, TWO)

        assertEquals(listOf("1"), c.app.value.connections.map { it.id.value })
        assertEquals("one", u.pairings.store(Role.PARENT, ONE).load()?.pskB64url)
    }

    // spec: link-supervision/two-parent-pairings
    @Test
    fun aBabyWithTwoParentPairingsRunsBothAndKeepsTheDefaultSelected() {
        val u = unit("baby-two", Role.BABY)
        fun valid(n: Int) =
            StoredPairing(
                PairingPayload.b64(ByteArray(32) { n.toByte() }),
                listOf("wss://fake.example"),
                false,
                mailboxes = storedMailboxesFor(listOf("wss://fake.example")),
            )
        u.pairings.store(Role.BABY, ONE).save(valid(1))
        u.pairings.store(Role.BABY, TWO).save(valid(2))
        u.pairings.setDefault(Role.BABY, TWO)
        u.controller.chooseRole(Role.BABY)
        assertEquals("2", u.controller.app.value.connections.single { it.selected }.id.value)
        assertEquals(LinkController.EnsureRun.RUNNING, u.controller.ensureRun())
        await("one mailbox per pairing") { net.openedUrls.size == 2 }
    }

    @Test
    fun thePauseAndPeerNameBelongToTheirRole() {
        val u = unit("perrole", Role.PARENT)
        u.settings.update { it.copy(peerName = "Lena", pauseUntilWallMs = 42L) }
        u.controller.chooseRole(Role.BABY)
        assertNull(u.controller.app.value.peerName)
        u.controller.chooseRole(Role.PARENT)
        assertEquals("Lena", u.controller.app.value.peerName)
        assertEquals(42L, u.settings.current.pauseUntilWallMs)
    }

    // ---- Smart home availability (alert-outputs: shown on a device with a parent pairing) -----

    @Test
    fun smartHomeIsAvailableOnlyWithAParentPairing() {
        val u = unit("smart-home-flag", Role.PARENT)
        u.pairings[Role.BABY].save(pairing("baby-psk"))
        u.controller.setDefaultRole(Role.PARENT)
        assertFalse(u.controller.settings.value.smartHome.available)

        u.pairings[Role.PARENT].save(pairing("parent-psk"))
        u.controller.setDefaultRole(Role.PARENT)
        assertTrue(u.controller.settings.value.smartHome.available)

        u.controller.forgetConnection(Role.PARENT, ONE)
        assertFalse(u.controller.settings.value.smartHome.available)
    }
}
