@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.Composable
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Test

/**
 * `manage-saved-connections` slice 8a (`connection-status`): the troubleshooter's step for a
 * forgotten connection and the monitor naming the baby device it monitors.
 */
class ForgottenStatusTests : ShotBase() {
    private fun ComposeUiTest.show(content: @Composable () -> Unit) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK, content = content)
        }
    }

    /** "Nursery" is monitored, "Leo's room" is saved too. */
    private val twoChildren =
        monitoringNursery.copy(
            connections =
                listOf(
                    ConnectionUi(ConnectionId("1"), "Nursery", isDefault = true, selected = true),
                    ConnectionUi(
                        ConnectionId("2"),
                        "Leo's room",
                        isDefault = false,
                        selected = false,
                    ),
                )
        )

    private fun monitor(app: AppState, phase: LinkPhase) =
        FakeAppController(
            app = app,
            parent =
                ParentMonitorState(
                    link = if (phase == LinkPhase.CONNECTED) Connected else link(phase, 1, 30_000)
                ),
            settings = SettingsState(talkCoachSeen = true),
        )

    // spec: connection-status/baby-device-forgot-this-parent
    @Test
    fun theTroubleshooterListsTheForgottenStepForPeerAbsent() = runComposeUiTest {
        val c =
            FakeAppController(
                parent =
                    ParentMonitorState(
                        link =
                            link(LinkPhase.RECONNECTING, 2, 95_000, cause = CauseHint.PEER_ABSENT)
                    )
            )
        show { LinkAlarmScreen(c, {}) }
        onNodeWithTag("link_alarm_more_steps").performClick()
        onNodeWithText(FORGOTTEN_STEP).assertIsDisplayed()
    }

    // spec: connection-status/two-children-one-monitored
    @Test
    fun theMonitorNamesTheMonitoredDeviceWhileConnected() = runComposeUiTest {
        show { ParentMonitorScreen(monitor(twoChildren, LinkPhase.CONNECTED), {}) }
        onNodeWithTag("monitor_monitored_name").assertTextEquals("Monitoring Nursery")
    }

    // spec: connection-status/monitor-names-the-device-while-reconnecting
    @Test
    fun theMonitorNamesTheMonitoredDeviceWhileReconnecting() = runComposeUiTest {
        show { ParentMonitorScreen(monitor(twoChildren, LinkPhase.RECONNECTING), {}) }
        onNodeWithTag("monitor_monitored_name").assertTextEquals("Monitoring Nursery")
    }

    private companion object {
        const val FORGOTTEN_STEP =
            "If the other device was reset or forgot this connection, forget it here too and set it up again."
    }
}
