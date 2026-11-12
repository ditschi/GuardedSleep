@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.ParentDeviceState
import org.guardedsleep.app.ui.model.ParentDeviceUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.HomeScreen
import org.guardedsleep.app.ui.screens.NoiseAlertContent
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.ParentSheet
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Test

/** `multi-parent-pairings`: the baby unit's two parent devices and the shared acknowledgment. */
class MultiParentTests : ShotBase() {
    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    private val babyApp =
        AppState(
            role = Role.BABY,
            onboardingDone = true,
            paired = true,
            connections = listOf(ConnectionUi("1", "Mum", isDefault = true, selected = true)),
        )

    private val bothUp =
        BabyMonitorState(
            link = Connected,
            parentDevices =
                listOf(
                    ParentDeviceUi("Mum", ParentDeviceState.CONNECTED),
                    ParentDeviceUi(null, ParentDeviceState.RELEASED),
                ),
        )

    private val parentApp =
        AppState(role = Role.PARENT, onboardingDone = true, paired = true, monitoring = true)

    // ---- baby home ---------------------------------------------------------------------------

    @Test
    fun theBabyHomeOffersAddParentDeviceWhileFewerThanTwoAreSaved() = runComposeUiTest {
        val c = FakeAppController(app = babyApp)
        show { HomeScreen(c, {}) }
        onNodeWithTag("home_add_parent").performScrollTo().assertIsDisplayed()
        onNodeWithTag("home_new_pairing").assertDoesNotExist()
        onNodeWithTag("home_add_parent").performClick()
        assertEquals(listOf("startPairing"), c.calls)
    }

    @Test
    fun atTheCapNoParentDeviceCanBeAdded() = runComposeUiTest {
        show { HomeScreen(FakeAppController(app = babyApp.copy(canAddPairing = false)), {}) }
        onNodeWithTag("home_add_parent").assertDoesNotExist()
    }

    // ---- baby status -------------------------------------------------------------------------

    @Test
    fun touchWakeNamesHowManyParentDevicesAreConnectedAndTheStateOfEach() = runComposeUiTest {
        show {
            BabyKioskScreen(
                FakeAppController(app = babyApp, baby = bothUp.copy(kioskLocked = true))
            )
        }
        onNodeWithTag("baby_parents_count").assertTextContains("1 of 2", substring = true)
        onNodeWithTag("baby_parent_0").assertTextContains("Mum: connected")
        // The second pairing has no name yet: the numbered default names it.
        onNodeWithTag("baby_parent_1").assertTextContains("Parent device 2", substring = true)
    }

    @Test
    fun oneSavedPairingShowsNoCount() = runComposeUiTest {
        val one =
            BabyMonitorState(
                link = Connected,
                parentDevices = listOf(ParentDeviceUi("Mum", ParentDeviceState.CONNECTED)),
            )
        show {
            BabyKioskScreen(FakeAppController(app = babyApp, baby = one.copy(kioskLocked = true)))
        }
        onNodeWithTag("baby_parents_count").assertDoesNotExist()
    }

    @Test
    fun theUnlockedBabyScreenLetsTheOtherParentRejoin() = runComposeUiTest {
        val c = FakeAppController(app = babyApp, baby = bothUp.copy(canReopenJoin = true))
        show { BabyMonitorScreen(c, {}) }
        onNodeWithTag("baby_parents_count").assertTextContains("1 of 2", substring = true)
        onNodeWithTag("baby_reopen_join").performScrollTo().performClick()
        assertEquals(listOf("reopenJoin"), c.calls)
    }

    @Test
    fun withNothingReleasedThereIsNothingToReopen() = runComposeUiTest {
        show { BabyMonitorScreen(FakeAppController(app = babyApp, baby = bothUp), {}) }
        onNodeWithTag("baby_reopen_join").assertDoesNotExist()
    }

    // ---- parent ------------------------------------------------------------------------------

    @Test
    fun theOtherParentLineSaysConnectedOrNotConnectedAndIsHiddenWithoutStatus() = runComposeUiTest {
        val c =
            FakeAppController(
                app = parentApp,
                parent =
                    ParentMonitorState(link = Connected, otherParent = OtherParentUi.CONNECTED),
            )
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_other_parent").assertTextContains("connected", substring = true)
        c.parentFlow.value = c.parentFlow.value.copy(otherParent = OtherParentUi.ABSENT)
        waitForIdle()
        onNodeWithTag("parent_other_parent").assertTextContains("not connected", substring = true)
        c.parentFlow.value = c.parentFlow.value.copy(otherParent = OtherParentUi.NONE)
        waitForIdle()
        onNodeWithTag("parent_other_parent").assertDoesNotExist()
    }

    @Test
    fun theRejoinRequestIsInTheMenuOnlyWhileTheOtherParentIsAbsent() = runComposeUiTest {
        val c =
            FakeAppController(
                app = parentApp,
                parent =
                    ParentMonitorState(link = Connected, otherParent = OtherParentUi.CONNECTED),
            )
        show { ParentMonitorScreen(c, {}, initialSheet = ParentSheet.MORE) }
        onNodeWithTag("parent_rejoin_other").assertDoesNotExist()
    }

    @Test
    fun theMenuLetsTheOtherParentRejoin() = runComposeUiTest {
        val c =
            FakeAppController(
                app = parentApp,
                parent = ParentMonitorState(link = Connected, otherParent = OtherParentUi.ABSENT),
            )
        show { ParentMonitorScreen(c, {}, initialSheet = ParentSheet.MORE) }
        onNodeWithTag("parent_rejoin_other").performClick()
        assertEquals(listOf("requestOtherParentRejoin"), c.calls)
    }

    @Test
    fun anAcknowledgmentOnTheOtherParentShowsOnTheMonitor() = runComposeUiTest {
        val p = ParentMonitorState(link = Connected, noiseAlertActive = true, ackedElsewhere = true)
        val c = FakeAppController(app = parentApp, parent = p)
        show { ParentMonitorScreen(c, {}) }
        onNodeWithTag("parent_acked_elsewhere")
            .assertTextContains("other parent device", substring = true)
    }

    @Test
    fun theAlertScreenStopsOfferingStopSoundOnceTheOtherParentAcknowledged() = runComposeUiTest {
        val p = ParentMonitorState(link = Connected, noiseAlertActive = true)
        val c = FakeAppController(app = parentApp, parent = p)
        show { NoiseAlertContent(c) {} }
        onNodeWithTag("alert_stop_sound").assertIsDisplayed()
        c.parentFlow.value = p.copy(ackedElsewhere = true)
        waitForIdle()
        onNodeWithTag("alert_stop_sound").assertDoesNotExist()
        onNodeWithTag("alert_acked_elsewhere")
            .assertTextContains("other parent device", substring = true)
    }
}
