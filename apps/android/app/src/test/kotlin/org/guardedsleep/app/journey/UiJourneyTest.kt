package org.guardedsleep.app.journey

import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.test.hasAnyAncestor
import androidx.compose.ui.test.hasTestTag
import androidx.compose.ui.test.performSemanticsAction
import org.guardedsleep.app.ui.model.DeviceCheck
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.FixMethodOrder
import org.junit.Ignore
import org.junit.Test
import org.junit.runners.MethodSorters

/**
 * The standard user flows on two real controllers (`ui-journey-tests`). All journeys live in one
 * class so the Robolectric start-up is paid once; the writer check runs last (method order by name)
 * and needs every journey to have run.
 */
@FixMethodOrder(MethodSorters.NAME_ASCENDING)
class UiJourneyTest : JourneyHost() {
    @Test
    fun aParentStartedAloneGetsTheConnectionPromptAndStopsFromIt() {
        firstRunAndPair()
        stopMonitoring(Device.PARENT)
        stopMonitoring(Device.BABY)

        // Only the parent starts: it never connects, so the quiet chain runs to its 5-minute card.
        startFromHome(Device.PARENT)
        stepUntil("the connection prompt card", timeoutMs = 400_000, stepMs = 1_000) {
            phones.parent.parent.value.connectionPrompt
        }
        assertShown(Device.PARENT, "parent_connection_prompt")

        // Stop from the prompt has no confirmation.
        tap(Device.PARENT, "parent_prompt_stop")
        awaitShown(Device.PARENT, "home")
        assertNotShown(Device.PARENT, "dialog_stop_confirm")
    }

    @Test
    fun firstRunPairsByPastedCodeAndBothMonitor() {
        firstRunAndPair()
        assertEquals(Role.BABY, phones.baby.app.value.role)
        assertTrue(phones.baby.app.value.paired)
        assertTrue(phones.parent.app.value.paired)
        assertTrue(phones.baby.app.value.monitoring)
        assertTrue(phones.parent.app.value.monitoring)
    }

    @Test
    fun startAndStopOnBothSides() {
        firstRunAndPair()
        stopMonitoring(Device.PARENT)
        stopMonitoring(Device.BABY)
        assertFalse(phones.baby.app.value.monitoring)
        assertFalse(phones.parent.app.value.monitoring)
        startFromHome(Device.BABY)
        startFromHome(Device.PARENT)
        awaitConnected()
        // The baby stops: the parent sees the deliberate stop, not a lost link.
        stopMonitoring(Device.BABY)
        stepUntil("the parent sees the baby stop") {
            phones.parent.parent.value.link.phase == LinkPhase.PEER_STOPPED
        }
    }

    @Test
    fun savedConnectionsDefaultAutomaticStartAndChooseAnother() {
        firstRunAndPair()
        // A second invite from the baby: the parent adds it as its second connection.
        stopMonitoring(Device.PARENT)
        stopMonitoring(Device.BABY)
        tap(Device.BABY, "home_new_pairing_baby")
        tap(Device.PARENT, "home_new_pairing_parent")
        pairWithPastedCode()
        awaitConnected()
        assertEquals(2, phones.parent.app.value.connections.size)
        stopMonitoring(Device.PARENT)
        stopMonitoring(Device.BABY)

        // Two saved connections: Home lists both, each with its own Start.
        awaitShown(Device.PARENT, "home_connections_parent")
        val chosen = phones.parent.app.value.connections.first { !it.selected }.id
        awaitShown(Device.PARENT, "connection_row_parent_$chosen")

        // Settings > Open at start: the parent role opens at start, and the chosen connection is
        // the default. Neither sits on Home any more.
        tap(Device.PARENT, "settings_gear")
        awaitShown(Device.PARENT, "settings_row_open_at_start")
        tap(Device.PARENT, "settings_row_open_at_start")
        awaitShown(Device.PARENT, "start_mode_parent")
        tap(Device.PARENT, "start_mode_parent")
        tap(Device.PARENT, "settings_connection_default_$chosen")
        assertEquals(Role.PARENT, phones.parent.app.value.defaultRole)
        assertEquals(chosen, phones.parent.app.value.connections.single { it.isDefault }.id)

        // The app starts again in the parent role: the first entry starts the default on its own.
        restart(Device.PARENT)
        awaitShown(Device.PARENT, "parent_monitor")
        assertTrue(phones.parent.app.value.autoStarted)

        // Wrong place: one tap leaves it and Home lists the connections again.
        awaitShown(Device.PARENT, "parent_choose_other_connection")
        tap(Device.PARENT, "parent_choose_other_connection")
        awaitShown(Device.PARENT, "home_connections_parent")
        assertFalse(phones.parent.app.value.monitoring)

        // Clearing the default in Settings > Open at start.
        tap(Device.PARENT, "settings_gear")
        awaitShown(Device.PARENT, "settings_row_open_at_start")
        tap(Device.PARENT, "settings_row_open_at_start")
        awaitShown(Device.PARENT, "settings_auto_none")
        tap(Device.PARENT, "settings_auto_none")
        assertTrue(phones.parent.app.value.connections.none { it.isDefault })
    }

    @Test
    fun pairAgainAfterTheRelayRefusesTheLink() {
        // Both phones know a pairing that never verified its peer (a first attempt).
        chooseRoleAndFinishSetup(Device.BABY, Role.BABY)
        chooseRoleAndFinishSetup(Device.PARENT, Role.PARENT)
        tap(Device.BABY, "baby_pair_cancel")
        tap(Device.PARENT, "parent_pair_cancel")
        phones.seedUnverifiedPairing()
        restart(Device.BABY)
        restart(Device.PARENT)
        // The relay refuses the protocol: such a link ends in a terminal failure, and both
        // phones offer "Pair again".
        phones.relayRejectsProtocol(true)
        startFromHome(Device.BABY)
        startFromHome(Device.PARENT)
        awaitShown(Device.BABY, "baby_pair_again")
        awaitShown(Device.PARENT, "parent_pair_again")
        phones.relayRejectsProtocol(false)
        tap(Device.BABY, "baby_pair_again")
        tap(Device.PARENT, "parent_pair_again")
        pairWithPastedCode()
        awaitConnected()
    }

    @Test
    fun noiseAlertPauseAndEndPause() {
        firstRunAndPair()
        raiseNoiseAlert()
        // The full-screen alert the notification opens.
        showAlert(AlertKind.NOISE)
        awaitShown(Device.PARENT, "alert_listen")
        // The monitor behind the alert has a Pause control with the same id: take the alert's.
        compose
            .onNode(
                hasTestTag("alert_pause_button") and
                    hasAnyAncestor(hasTestTag("noise_alert_template")) and
                    hasAnyAncestor(hasTestTag(Device.PARENT.tag))
            )
            .performSemanticsAction(SemanticsActions.OnClick)
        step(0)
        assertNotNull(phones.parent.parent.value.pause)
        // Ending the pause from the monitor's banner.
        // spec: parent-alerts/banner-ends-the-pause
        awaitShown(Device.PARENT, "pause_end_button")
        tap(Device.PARENT, "pause_end_button")
        assertNull(phones.parent.parent.value.pause)
        // The noise stops: the event ends and the parent keeps the last sound.
        phones.stopNoise()
        // The core ends an event after two quiet minutes.
        stepUntil("the noise event ends", timeoutMs = 5 * 60_000L, stepMs = 1_000) {
            !phones.parent.parent.value.noiseAlertActive
        }
        assertNotNull(phones.parent.parent.value.lastSound)
    }

    @Test
    fun kioskLockAndUnlock() {
        firstRunAndPair()
        // The parent listens (the hold gesture of the button is not driven here) and asks the baby
        // unit to silence itself.
        phones.parent.setListen(ListenMode.ON)
        stepUntil("the baby unit knows the parent listens") {
            phones.baby.baby.value.parentListening
        }
        // The baby's own battery reaches the contract; a pulled charger is remembered.
        stepUntil("the baby unit knows its battery") { phones.baby.baby.value.ownPlugged }
        assertTrue(phones.baby.baby.value.chargerSeen)
        phones.setBabyPlugged(false)
        stepUntil("the baby unit sees the charger pulled") { !phones.baby.baby.value.ownPlugged }
        assertTrue(phones.baby.baby.value.chargerSeen)
        tap(Device.BABY, "baby_lock")
        awaitShown(Device.BABY, "baby_kiosk")
        assertTrue(phones.baby.baby.value.kioskLocked)
        // The screen reader's action asks first; only the confirmation unlocks.
        customAction(Device.BABY, "baby_kiosk")
        awaitShown(Device.BABY, "dialog_unlock")
        assertTrue(phones.baby.baby.value.kioskLocked)
        tap(Device.BABY, "dialog_unlock_confirm")
        awaitShown(Device.BABY, "baby_monitor")
        assertFalse(phones.baby.baby.value.kioskLocked)
    }

    @Test
    fun linkLossAcknowledgeAndRecovery() {
        firstRunAndPair()
        // A quiet room: the baby's microphone delivers samples all along. Its "listened through the
        // whole outage" check (`complete` of the missed summary) needs samples at most 2 s apart; a
        // fake microphone that delivers none until the noise starts would leave the result to the
        // heartbeat phase of the virtual clock.
        phones.injectNoise(rms = QUIET_ROOM_RMS)
        phones.dropNetwork()
        // The baby hears something while nobody listens.
        phones.injectNoise()
        // The parent's alarm escalates while the link stays down; virtual time, no waiting.
        stepUntil("the link alarm escalates", timeoutMs = 120_000, stepMs = 500) {
            phones.parent.parent.value.link.level >= 2
        }
        // From level 2 both devices name a cause; wait for it before the network returns, because
        // a restored network reconnects at once.
        stepUntil("both devices name a cause", timeoutMs = 120_000, stepMs = 500) {
            phones.parent.parent.value.link.causeHint != null &&
                phones.baby.baby.value.link.causeHint != null
        }
        assertTrue(phones.parentLinkLostAlarms > 0)
        showAlert(AlertKind.LINK)
        awaitShown(Device.PARENT, "link_alarm_ack")
        tap(Device.PARENT, "link_alarm_ack")
        assertNotNull(phones.parent.parent.value.link.acknowledgedUntilElapsedMs)
        // The noise stops, the room stays quiet: samples keep coming until the link is back.
        phones.injectNoise(rms = QUIET_ROOM_RMS)
        // Network back: both phones reconnect without a tap.
        phones.restoreNetwork()
        stepUntil("the link recovers", timeoutMs = 120_000, stepMs = 500) {
            phones.parent.parent.value.link.phase == LinkPhase.CONNECTED &&
                phones.baby.baby.value.link.phase == LinkPhase.CONNECTED
        }
        assertEquals(0, phones.parent.parent.value.link.level)
    }

    @Test
    fun deviceCheckResultAndCheckAgain() {
        awaitShown(Device.BABY, "permissions_screen")
        tap(Device.BABY, "permissions_continue")
        awaitShown(Device.BABY, "role_baby")
        tap(Device.BABY, "role_baby")
        // The baby's first start opens its invite; the checklist (with the device check) is one
        // step away in Settings.
        awaitShown(Device.BABY, "baby_pair")
        tap(Device.BABY, "baby_pair_cancel")
        // Cancelling with nothing paired shows the role choice; a saved pairing gets Home.
        phones.seedSavedPairings(Role.BABY, 1)
        restart(Device.BABY)
        awaitShown(Device.BABY, "home")
        tap(Device.BABY, "settings_gear")
        awaitShown(Device.BABY, "settings_row_check_setup")
        tap(Device.BABY, "settings_row_check_setup")
        awaitShown(Device.BABY, "setup_title")
        stepUntil("the first device check finishes") {
            phones.baby.app.value.deviceCheck != DeviceCheck.UNKNOWN
        }
        assertEquals(DeviceCheck.OK, phones.baby.app.value.deviceCheck)
        // The mailbox cannot be reached: not recommended, with the reason on the screen.
        phones.babyDevice.reachable = false
        tap(Device.BABY, "setup_device_check_again")
        stepUntil("the new result") {
            phones.baby.app.value.deviceCheck == DeviceCheck.NOT_RECOMMENDED
        }
        awaitShown(Device.BABY, "setup_device_check_reason_no_mailbox_reachable")
        phones.babyDevice.reachable = true
        tap(Device.BABY, "setup_device_check_again")
        stepUntil("OK again") { phones.baby.app.value.deviceCheck == DeviceCheck.OK }
        assertNotShown(Device.BABY, "setup_device_check_reason_no_mailbox_reachable")
    }

    @Test
    fun aWrongPairingCodeIsRefusedAndTheRightOneWorks() {
        chooseRoleAndFinishSetup(Device.BABY, Role.BABY)
        chooseRoleAndFinishSetup(Device.PARENT, Role.PARENT)
        awaitShown(Device.PARENT, "parent_pair")
        type(Device.PARENT, "parent_pair_paste_field", "this is not a pairing code")
        tap(Device.PARENT, "parent_pair_paste_submit")
        awaitShown(Device.PARENT, "parent_pair_error")
        assertNotNull(phones.parent.pairing.value?.error)
        pairWithPastedCode()
        awaitConnected()
    }

    @Test
    fun testAlertReachesTheParentPhoneAsATest() {
        firstRunAndPair()
        tap(Device.PARENT, "parent_overflow")
        awaitShown(Device.PARENT, "parent_probe")
        tap(Device.PARENT, "parent_probe")
        awaitShown(Device.PARENT, "sheet_probe_run")
        tap(Device.PARENT, "sheet_probe_run")
        stepUntil("the test alert arrives", timeoutMs = 30_000) {
            phones.parent.parent.value.noiseIsTest
        }
    }

    @Test
    fun startingTheOtherRoleOnHomeKeepsBothPairings() {
        firstRunAndPair()
        stopMonitoring(Device.PARENT)
        stopMonitoring(Device.BABY)
        // The baby phone also becomes a parent phone: the line "Use this device as a parent device
        // too" opens the parent's own pairing entry (it has no parent connection yet).
        tap(Device.BABY, "role_other_line")
        awaitShown(Device.BABY, "parent_pair")
        assertEquals(Role.PARENT, phones.baby.app.value.role)
        assertEquals(Role.BABY, phones.baby.app.value.defaultRole)
        // Cancelled: Home again, and the baby connection starts the baby role with its pairing.
        tap(Device.BABY, "parent_pair_cancel")
        awaitShown(Device.BABY, "home")
        startFromHome(Device.BABY)
        assertEquals(Role.BABY, phones.baby.app.value.role)
        assertTrue(phones.baby.app.value.paired)
    }

    // ---- exposed product gaps: written, ignored until the owner decides (backlog) -----------

    @Ignore(
        "What the test alert answer does is not specified: docs/backlog.md IDEA \"What the test " +
            "alert answer does\" (ui-journey-tests)"
    )
    @Test
    fun testAlertAnswerHasAnEffect() {
        firstRunAndPair()
        tap(Device.PARENT, "parent_overflow")
        awaitShown(Device.PARENT, "parent_probe")
        tap(Device.PARENT, "parent_probe")
        awaitShown(Device.PARENT, "sheet_probe_run")
        tap(Device.PARENT, "sheet_probe_run")
        awaitShown(Device.PARENT, "sheet_probe_yes")
        tap(Device.PARENT, "sheet_probe_yes")
        // Expected once specified: the test counts as passed (a visible readiness state change).
        assertNotNull(phones.parent.settings.value.lastTestWallMs)
        assertNotEquals(0L, phones.parent.settings.value.lastTestWallMs)
    }

    @Ignore(
        "The first-run coach is only in alpha-ux-flows: docs/backlog.md IDEA about the first-run " +
            "coach (ui-journey-tests)"
    )
    @Test
    fun firstRunCoachIsShownAndDismissed() {
        firstRunAndPair()
        awaitShown(Device.PARENT, "coach_first_run")
        tap(Device.PARENT, "coach_later")
        assertNotShown(Device.PARENT, "coach_first_run")
        assertFalse(phones.parent.app.value.coachPending)
    }

    @Ignore(
        "Settings test alert while not monitoring does nothing: docs/backlog.md IDEA \"Settings " +
            "→ Test alert while not monitoring\" (ui-journey-tests)"
    )
    @Test
    fun settingsTestAlertWhileNotMonitoringSaysConnectFirst() {
        firstRunAndPair()
        stopMonitoring(Device.PARENT)
        tap(Device.PARENT, "settings_gear")
        tap(Device.PARENT, "settings_row_alerts")
        awaitShown(Device.PARENT, "settings_test_alert")
        tap(Device.PARENT, "settings_test_alert")
        // Expected once specified: a visible "connect first" message, not silence.
        assertShown(Device.PARENT, "settings_test_alert_connect_first")
    }

    private companion object {
        // Well under the lowest threshold the core accepts (0.0015), so the gate never fires.
        const val QUIET_ROOM_RMS = 0.0005
    }
}
