@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.ConnectionPath
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.ProjectServerUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.ParentSheet
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.junit.Test

/**
 * Roborazzi baselines for `alpha-connection-model` 5.3: the Connection disclosure with "Who runs
 * it?", the baby's connected-to line and security warning, the only-local switch, the connection
 * path line, and the `media_blocked` and `signal_oversized` copy. The parent's security warning,
 * the own relays and TURN, and "Make brighter" are in `ParentMonitorShots`, `HomeSettingsShots` and
 * `PairShots`.
 */
class ConnectionSettingsShots : ShotBase() {
    private val operator =
        ProjectServerUi("Example Operator", "DE", "https://p.example", "https://i.example")
    private val parentApp =
        AppState(role = Role.PARENT, onboardingDone = true, paired = true, projectServer = operator)

    @Test
    fun settingsDisclosureAndWhoRunsIt() {
        shotAfter(
            "connection/settings_disclosure",
            interact = { onNodeWithTag("settings_project_who").performScrollTo().performClick() },
        ) {
            SettingsScreen(FakeAppController(app = parentApp), SettingsCallbacks({}, {}, {}))
        }
    }

    @Test
    fun settingsOnlyLocalSwitch() {
        shot("connection/settings_only_local") {
            SettingsScreen(
                FakeAppController(
                    app = parentApp.copy(onlyLocalPeerHint = true),
                    settings = SettingsState(advancedEnabled = true, onlyLocal = true),
                ),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.ADVANCED,
            )
        }
    }
}

class ConnectionBabyShots : ShotBase() {
    private val babyLook = ShotLook(role = Role.BABY)

    @Test
    fun babyConnectedToAndSecurityWarning() {
        shot("connection/baby_connected_to", babyLook) {
            BabyMonitorScreen(
                FakeAppController(
                    app = BabyApp,
                    baby = BabyMonitorState(link = Connected, parentName = "Lena"),
                ),
                onSettings = {},
            )
        }
        shot("connection/baby_security_warning", babyLook) {
            BabyMonitorScreen(
                FakeAppController(
                    app = BabyApp,
                    baby = BabyMonitorState(link = Connected, securityWarning = true),
                ),
                onSettings = {},
            )
        }
        shot("connection/baby_signal_oversized", babyLook) {
            val link =
                LinkUi(
                    phase = LinkPhase.CONNECTING,
                    level = 1,
                    causeHint = CauseHint.SIGNAL_TOO_LARGE,
                )
            BabyMonitorScreen(
                FakeAppController(app = BabyApp, baby = BabyMonitorState(link = link)),
                onSettings = {},
            )
        }
    }
}

class ConnectionDiagnosticsShots : ShotBase() {
    @Test
    fun connectionPathInTheMoreSheet() {
        shot("connection/path_relayed") {
            ParentMonitorScreen(
                FakeAppController(
                    app = monitoringNursery,
                    parent =
                        ParentMonitorState(
                            link = Connected,
                            connectionPath = ConnectionPath.RELAYED,
                        ),
                ),
                onSettings = {},
                initialSheet = ParentSheet.MORE,
            )
        }
    }

    @Test
    fun alarmCauseCopy() {
        alarm(
            "media_blocked",
            link(LinkPhase.RECONNECTING, 2, 70_000, cause = CauseHint.MEDIA_BLOCKED),
        )
        // A first connection has no last contact, only the run start.
        alarm(
            "signal_oversized",
            link(LinkPhase.CONNECTING, 2, 70_000, cause = CauseHint.SIGNAL_TOO_LARGE)
                .copy(lastAliveElapsedMs = null),
        )
    }

    private fun alarm(name: String, link: LinkUi) =
        shot("connection/alarm_$name") {
            LinkAlarmScreen(
                FakeAppController(
                    app = monitoringNursery,
                    parent = ParentMonitorState(link = link),
                ),
                {},
            )
        }
}
