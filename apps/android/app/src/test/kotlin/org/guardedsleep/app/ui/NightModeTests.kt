@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.Manifest
import android.app.Application
import androidx.activity.ComponentActivity
import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertIsSelected
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.captureToImage
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.onRoot
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import androidx.compose.ui.test.runComposeUiTest
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.fixtures.ConnectionUi
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.StatusBar
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.NightMode
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.ReadinessIssue
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.HomeScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.guardedsleep.app.ui.theme.AppScheme
import org.guardedsleep.app.ui.theme.DuskScheme
import org.guardedsleep.app.ui.theme.EmberScheme
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.guardedsleep.app.ui.theme.SafetyColors
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.Shadows.shadowOf

/**
 * Night mode (`ui-appearance` "Night mode", "Night mode never hides safety signals"): the Display
 * page, the scheme the root picks, and that the status bar keeps its safety colours in Ember.
 */
class NightModeTests : ShotBase() {
    private val parentApp =
        AppState(
            role = Role.PARENT,
            onboardingDone = true,
            permissionsIntroDone = true,
            paired = true,
            peerName = "Nursery",
        )

    private fun ComposeUiTest.showEmber(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, scheme = AppScheme.EMBER, content = content)
        }
    }

    private fun dominantColor(node: SemanticsNodeInteraction): Color = node.dominantColor()

    /** The screen's background: the colour most pixels have (text and icons are few). */
    private fun ComposeUiTest.rootColor(): Color = dominantColor(onRoot())

    /** The bar's background, by the same rule. */
    private fun ComposeUiTest.barColor(tag: String = "parent_bar"): Color =
        dominantColor(onNodeWithTag(tag))

    private fun assertSameColor(expected: Color, actual: Color) =
        assertEquals(expected.toArgb().toUInt().toString(16), actual.toArgb().toUInt().toString(16))

    private fun bar(phase: LinkPhase, level: Int, agoMs: Long) =
        link(phase, level, agoMs).let {
            if (phase == LinkPhase.CONNECTING) it.copy(lastAliveElapsedMs = null) else it
        }

    // ---- safety colours stay -------------------------------------------------------------------

    // spec: ui-appearance/orange-stage-at-night-failure
    @Test
    fun theBarAtLevelOneKeepsTheSafetyOrangeInNightMode() = runComposeUiTest {
        val app = ApplicationProvider.getApplicationContext<Application>()
        showEmber { StatusBar(bar(LinkPhase.RECONNECTING, 1, 25_000), "Nursery") }
        val shown = barColor()
        assertSameColor(SafetyColors.warnContainer, shown)
        assertNotEquals(EmberScheme.surfaceContainer.toArgb(), shown.toArgb())
        // Outline: the frame pixel at the bar's left edge, not only the fill.
        val image = onNodeWithTag("parent_bar").captureToImage().toPixelMap()
        assertSameColor(SafetyColors.warn, image[1, image.height / 2])
        val symbol = onNodeWithTag("parent_bar_symbol", useUnmergedTree = true)
        assertTrue("the symbol is not the safety orange", symbol.hasPixel(SafetyColors.warn))
        val state = app.getString(R.string.native_ui_status_cant_reach)
        onNodeWithText(app.getString(R.string.native_ui_status_with_name, state, "Nursery"))
            .assertIsDisplayed()
    }

    @Test
    fun everyColouredStageAndTheGreyOneUseTheFixedSafetyColoursInNightMode() {
        val stages =
            listOf(
                bar(LinkPhase.RECONNECTING, 0, 10_000) to SafetyColors.infoContainer,
                bar(LinkPhase.RECONNECTING, 1, 25_000) to SafetyColors.warnContainer,
                bar(LinkPhase.RECONNECTING, 2, 72_000) to SafetyColors.alertContainer,
                bar(LinkPhase.RECONNECTING, 3, 200_000) to SafetyColors.alertContainer,
                link(LinkPhase.PEER_STOPPED, 0, 3_000) to SafetyColors.greyContainer,
            )
        for ((l, expected) in stages) {
            runComposeUiTest {
                showEmber { StatusBar(l, "Nursery") }
                assertSameColor(expected, barColor())
            }
        }
    }

    // spec: ui-appearance/green-bar-at-night
    @Test
    fun theConnectedBarKeepsTheSafetyGreenInNightMode() = runComposeUiTest {
        showEmber { StatusBar(Connected, "Nursery") }
        assertNotEquals(SafetyColors.okContainer.toArgb(), barColor().toArgb())
        val symbol = onNodeWithTag("parent_bar_symbol", useUnmergedTree = true)
        assertTrue("the symbol is not the safety green", symbol.hasPixel(SafetyColors.ok))
    }

    // ---- the root picks the scheme
    // ---------------------------------------------------------------

    private fun schemeOf(settings: SettingsState): Color {
        var color = Color.Unspecified
        runAndroidComposeUiTest<ComponentActivity> {
            val c =
                FakeAppController(
                    app = parentApp.copy(monitoring = true),
                    settings = settings,
                    parent = ParentMonitorState(link = Connected),
                )
            setContent {
                CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
            }
            waitForIdle()
            // The bar is green in every scheme now; the screen behind it shows the scheme.
            color = rootColor()
        }
        return color
    }

    @Test
    fun nightModeOnMakesTheRootUseEmberAndOffKeepsDusk() {
        assertSameColor(
            EmberScheme.background,
            schemeOf(SettingsState(nightMode = NightMode.ON)),
        )
        assertSameColor(
            DuskScheme.background,
            schemeOf(SettingsState(nightMode = NightMode.OFF)),
        )
    }

    @Test
    fun automaticFollowsTheWindowAtTheTestClock() {
        // The fake's clock is 02:14 UTC: inside the default window 21:00 to 07:00.
        assertSameColor(
            EmberScheme.background,
            schemeOf(SettingsState(nightMode = NightMode.AUTO)),
        )
        assertSameColor(
            DuskScheme.background,
            schemeOf(
                SettingsState(
                    nightMode = NightMode.AUTO,
                    nightFromMinute = 20 * 60,
                    nightToMinute = 22 * 60,
                )
            ),
        )
    }

    @Test
    fun theBabyDeviceStaysOutOfEmberWhateverTheParentChose() {
        var color = Color.Unspecified
        runAndroidComposeUiTest<ComponentActivity> {
            val c =
                FakeAppController(
                    app =
                        AppState(
                            role = Role.BABY,
                            onboardingDone = true,
                            permissionsIntroDone = true,
                            paired = true,
                        ),
                    settings = SettingsState(nightMode = NightMode.ON),
                )
            setContent {
                CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
            }
            waitForIdle()
            // The role screen's background is the scheme background: Ember is pure black, Dusk is
            // not.
            color = onRoot().captureToImage().toPixelMap().let { it[it.width / 2, 2] }
        }
        assertSameColor(DuskScheme.background, color)
    }

    // ---- Settings › Display ---------------------------------------------------------------------

    private fun ComposeUiTest.showDisplay(c: FakeAppController) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) {
                SettingsScreen(c, SettingsCallbacks({}, {}, {}), initialPage = SettingsPage.DISPLAY)
            }
        }
    }

    @Test
    fun theDisplayPageOffersOffOnAndAutomaticAndStoresTheChoice() = runComposeUiTest {
        val c = FakeAppController(app = parentApp)
        showDisplay(c)
        onNodeWithTag("settings_night_off").performScrollTo().assertIsSelected()
        onNodeWithTag("settings_night_window").assertDoesNotExist()
        onNodeWithTag("settings_night_on").performScrollTo().performClick()
        assertEquals(NightMode.ON, c.settingsFlow.value.nightMode)
        onNodeWithTag("settings_night_on").assertIsSelected()
        onNodeWithTag("settings_night_auto").performScrollTo().performClick()
        assertEquals(NightMode.AUTO, c.settingsFlow.value.nightMode)
        onNodeWithTag("settings_night_window").performScrollTo().assertIsDisplayed()
        onNodeWithTag("settings_night_from").assertIsDisplayed()
        onNodeWithTag("settings_night_to").assertIsDisplayed()
        onNodeWithTag("settings_night_note").performScrollTo().assertIsDisplayed()
    }

    @Test
    fun theWindowRowsAreUnderAutomaticOnlyAndTheStatusNamesTheNextChange() = runComposeUiTest {
        val c =
            FakeAppController(app = parentApp, settings = SettingsState(nightMode = NightMode.AUTO))
        showDisplay(c)
        // 02:14 UTC, window 21:00 to 07:00: on now, off at 07:00.
        onNodeWithTag("settings_night_status")
            .performScrollTo()
            .assertTextContains("Now on", substring = true)
        onNodeWithTag("settings_night_status").assertTextContains("turns off at", substring = true)
        onNodeWithTag("settings_night_off").performScrollTo().performClick()
        onNodeWithTag("settings_night_window").assertDoesNotExist()
        onNodeWithTag("settings_night_status").assertTextContains("Now off", substring = true)
    }

    @Test
    fun aTimeChipOpensThePickerAndCancelLeavesTheWindowAlone() = runComposeUiTest {
        val c =
            FakeAppController(app = parentApp, settings = SettingsState(nightMode = NightMode.AUTO))
        showDisplay(c)
        onNodeWithTag("settings_night_from").performScrollTo().performClick()
        onNodeWithTag("settings_night_from_picker").assertIsDisplayed()
        onNodeWithTag("settings_night_from_cancel").performClick()
        onNodeWithTag("settings_night_from_picker").assertDoesNotExist()
        assertEquals(21 * 60, c.settingsFlow.value.nightFromMinute)
    }

    // ---- the monitor: toggle, More sheet, safety colours in Ember
    // ---------------------------------

    private val monitoring = parentApp.copy(monitoring = true)

    private fun monitor(
        settings: SettingsState,
        parent: ParentMonitorState = ParentMonitorState(),
    ) =
        FakeAppController(
            app = monitoring,
            settings = settings.copy(talkCoachSeen = true),
            parent = parent.copy(link = Connected),
        )

    // spec: ui-appearance/monitor-without-the-choice
    @Test
    fun theMonitorHasNoNightControlSettingsIsTheOnlyEntry() = runComposeUiTest {
        val c = monitor(SettingsState())
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) { ParentMonitorScreen(c, {}) }
            }
        }
        onNodeWithTag("tool_night").assertDoesNotExist()
    }

    private fun assertEmberBanner(
        tag: String,
        expected: Color,
        settings: SettingsState,
        parent: ParentMonitorState = ParentMonitorState(),
    ) = runComposeUiTest {
        val c = monitor(settings.copy(nightMode = NightMode.ON), parent)
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, scheme = AppScheme.EMBER) {
                    ParentMonitorScreen(c, {})
                }
            }
        }
        onNodeWithTag(tag).assertIsDisplayed()
        assertSameColor(expected, barColor(tag))
    }

    @Test
    fun aWarningBannerKeepsTheSafetyPaletteInEmber() =
        assertEmberBanner(
            "parent_banner_alarm_volume_zero",
            SafetyColors.warnContainer,
            SettingsState(),
            ParentMonitorState(readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO)),
        )

    // ---- shots (recorded in the pinned image only) ----------------------------------------------

    @Test
    fun emberShots() {
        // The shot shows the baby card with the microphone allowed, the normal case.
        shadowOf(ApplicationProvider.getApplicationContext<Application>())
            .grantPermissions(Manifest.permission.RECORD_AUDIO)
        shot("home/returning_ember", ShotLook(scheme = AppScheme.EMBER)) {
            HomeScreen(
                FakeAppController(
                    app =
                        parentApp.copy(
                            parentConnections =
                                listOf(
                                    ConnectionUi("1", "Nursery", isDefault = false, selected = true)
                                ),
                            babyConnections = listOf(ConnectionUi("1", "Travel cot", false, true)),
                        )
                ),
                {},
            )
        }
        shot("settings/display_ember", ShotLook(scheme = AppScheme.EMBER)) {
            SettingsScreen(
                FakeAppController(
                    app = parentApp,
                    settings = SettingsState(nightMode = NightMode.AUTO),
                ),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.DISPLAY,
            )
        }
        shot("parent_bar/cant_reach_ember", ShotLook(scheme = AppScheme.EMBER)) {
            StatusBar(bar(LinkPhase.RECONNECTING, 1, 25_000), "Nursery")
        }
        shot("parent_bar/stopped_ember", ShotLook(scheme = AppScheme.EMBER)) {
            StatusBar(link(LinkPhase.PEER_STOPPED, 0, 3_000), "Nursery")
        }
        shot("parent_monitor/connected_ember", ShotLook(scheme = AppScheme.EMBER)) {
            ParentMonitorScreen(
                monitor(
                    SettingsState(nightMode = NightMode.ON),
                    ParentMonitorState(quietSinceWallMs = WALL - 3_600_000L),
                ),
                {},
            )
        }
        shot("parent_monitor/banner_ember", ShotLook(scheme = AppScheme.EMBER)) {
            ParentMonitorScreen(
                monitor(
                    SettingsState(nightMode = NightMode.ON),
                    ParentMonitorState(
                        quietSinceWallMs = WALL - 3_600_000L,
                        readiness = listOf(ReadinessIssue.ALARM_VOLUME_ZERO),
                    ),
                ),
                {},
            )
        }
    }
}
