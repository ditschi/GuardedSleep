package org.guardedsleep.app.ui

import org.guardedsleep.app.fixtures.ConnectionUi
import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.HomeScreen
import org.guardedsleep.app.ui.screens.SettingsCallbacks
import org.guardedsleep.app.ui.screens.SettingsPage
import org.guardedsleep.app.ui.screens.SettingsScreen
import org.junit.Test

class HomeSettingsShots : ShotBase() {
    private val parentApp =
        AppState(
            role = Role.PARENT,
            onboardingDone = true,
            paired = true,
            peerName = "Lena",
            parentConnections =
                listOf(ConnectionUi("1", "Lena", isDefault = false, selected = true)),
        )

    @Test
    fun home() {
        // Frame 01: a returning user with two parent connections and one baby connection.
        val returning =
            AppState(
                role = null,
                lastRole = Role.PARENT,
                onboardingDone = true,
                paired = true,
                peerName = "Nursery",
                parentConnections =
                    listOf(
                        ConnectionUi("1", "Nursery", isDefault = false, selected = true),
                        ConnectionUi("2", "Grandma's flat", isDefault = false, selected = false),
                    ),
                babyConnections = listOf(ConnectionUi("1", "Travel cot", false, true)),
                canAddParentPairing = false,
            )
        shot("home/returning") { HomeScreen(FakeAppController(app = returning), {}) }
        shot("home/returning", ShotLook(locale = "de")) {
            HomeScreen(FakeAppController(app = returning), {})
        }
        shot("home/returning_day", ShotLook(theme = Theme.LIGHT)) {
            HomeScreen(FakeAppController(app = returning), {})
        }
        shot("home/returning_font2", ShotLook(fontScale = 2f)) {
            HomeScreen(FakeAppController(app = returning), {})
        }
        shot("home/returning_vibrate_only") {
            HomeScreen(
                FakeAppController(
                    app = returning,
                    settings = SettingsState(alertStyle = AlertStyle.DISCREET),
                ),
                {},
            )
        }
        // One role only: the other role's header offers "Set up new devices".
        shot("home/parent_only") {
            HomeScreen(
                FakeAppController(
                    app =
                        returning.copy(
                            babyConnections = emptyList(),
                            canAddParentPairing = true,
                            defaultRole = Role.PARENT,
                        )
                ),
                {},
            )
        }
        // Nothing saved yet (the first-start choice was made, the pairing cancelled).
        shot("home/empty") {
            HomeScreen(
                FakeAppController(
                    app =
                        returning.copy(
                            role = Role.PARENT,
                            paired = false,
                            parentConnections = emptyList(),
                            babyConnections = emptyList(),
                            canAddParentPairing = true,
                        )
                ),
                {},
                autoScanned = true,
            )
        }
    }

    private fun twoConnections(app: AppState) =
        app.copy(
            peerName = "Home – old phone",
            parentConnections =
                listOf(
                    ConnectionUi("1", "Home – old phone", isDefault = true, selected = true),
                    ConnectionUi("2", null, isDefault = false, selected = false),
                ),
            connections =
                listOf(
                    ConnectionUi("1", "Home – old phone", isDefault = true, selected = true),
                    ConnectionUi("2", null, isDefault = false, selected = false),
                ),
            canAddParentPairing = false,
        )

    /** One test: the shots run in this order in one environment, which the baselines assume. */
    @Test
    fun settings() {
        settingsBasics()
        settingsPages()
        settingsDayAndLargeText()
    }

    private fun settingsBasics() {
        shot("settings/parent_basic") {
            SettingsScreen(
                FakeAppController(
                    app = parentApp,
                    settings = SettingsState(lastTestWallMs = WALL - 86_400_000L),
                ),
                SettingsCallbacks({}, {}, {}),
            )
        }
        shot("settings/parent_advanced") {
            SettingsScreen(
                FakeAppController(
                    app = parentApp,
                    settings =
                        SettingsState(
                            advancedEnabled = true,
                            signalingUrls =
                                listOf(
                                    "wss://signal.example.org/sig",
                                    "wss://backup.example.net/sig",
                                ),
                            turnUrl = "turn:relay.example.org:3478",
                            alertOutput = AlertOutput.SPEAKER_ONLY,
                            theme = Theme.LIGHT,
                        ),
                ),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.ADVANCED,
            )
        }
        shot("settings/baby_basic", ShotLook(locale = "en", role = Role.BABY)) {
            SettingsScreen(
                FakeAppController(
                    app = BabyApp,
                    settings = SettingsState(),
                    baby = BabyMonitorState(link = Connected, dndAccess = true, micLevel = 0.2f),
                ),
                SettingsCallbacks({}, {}, {}),
            )
        }
        shot("settings/parent_two_connections") {
            SettingsScreen(
                FakeAppController(app = twoConnections(parentApp)),
                SettingsCallbacks({}, {}, {}),
            )
        }
    }

    private fun settingsPages() {
        shot("settings/parent_basic", ShotLook(locale = "de")) {
            SettingsScreen(FakeAppController(app = parentApp), SettingsCallbacks({}, {}, {}))
        }
        shot("settings/parent_advanced", ShotLook(locale = "de")) {
            SettingsScreen(
                FakeAppController(
                    app = parentApp,
                    settings = SettingsState(advancedEnabled = true),
                ),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.ADVANCED,
            )
        }
        shot("settings/parent_alerts") {
            SettingsScreen(
                FakeAppController(app = parentApp),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.ALERTS,
            )
        }
        shot("settings/parent_open_at_start") {
            SettingsScreen(
                FakeAppController(app = twoConnections(parentApp)),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.OPEN_AT_START,
            )
        }
        shot("settings/parent_connections") {
            SettingsScreen(
                FakeAppController(app = twoConnections(parentApp)),
                SettingsCallbacks({}, {}, {}),
                initialPage = SettingsPage.CONNECTIONS,
            )
        }
        shot("settings/parent_monitoring") {
            SettingsScreen(
                FakeAppController(app = twoConnections(parentApp).copy(monitoring = true)),
                SettingsCallbacks({}, {}, {}),
            )
        }
    }

    private fun settingsDayAndLargeText() {
        shot("settings/parent_basic_day", ShotLook(theme = Theme.LIGHT)) {
            SettingsScreen(
                FakeAppController(app = twoConnections(parentApp)),
                SettingsCallbacks({}, {}, {}),
            )
        }
        shot("settings/parent_monitoring_day", ShotLook(theme = Theme.LIGHT)) {
            SettingsScreen(
                FakeAppController(app = twoConnections(parentApp).copy(monitoring = true)),
                SettingsCallbacks({}, {}, {}),
            )
        }
        shot("settings/parent_basic_font2", ShotLook(fontScale = 2f)) {
            SettingsScreen(FakeAppController(app = parentApp), SettingsCallbacks({}, {}, {}))
        }
    }
}
