package org.guardedsleep.app.ui

import android.Manifest
import android.app.Application
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.fixtures.ConnectionUi
import org.guardedsleep.app.ui.model.AlertOutput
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
import org.robolectric.Shadows.shadowOf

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
        // The baby card with the microphone allowed, the normal case.
        microphone(allowed = true)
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
        // The shots without a paired parent device keep the microphone warning in the set.
        microphone(allowed = false)
        // One role only: the other role's card offers only its add button.
        shot("home/parent_only") {
            HomeScreen(
                FakeAppController(
                    app =
                        returning.copy(
                            babyConnections = emptyList(),
                            defaultRole = Role.PARENT,
                        )
                ),
                {},
            )
        }
        microphone(allowed = true)
        roleCardShots(returning)
        microphone(allowed = false)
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
                        )
                ),
                {},
                autoScanned = true,
            )
        }
    }

    private fun microphone(allowed: Boolean) {
        val app = shadowOf(ApplicationProvider.getApplicationContext<Application>())
        if (allowed) app.grantPermissions(Manifest.permission.RECORD_AUDIO)
        else app.denyPermissions(Manifest.permission.RECORD_AUDIO)
    }

    private fun roleCardShots(returning: AppState) {
        // Home role cards: a baby role with one parent device, both roles with the star, and a
        // parent role at its cap of five (cap line above the add button). Dusk and Day each.
        val babyOnly1 =
            returning.copy(
                parentConnections = emptyList(),
                babyConnections = listOf(ConnectionUi("1", "Nursery phone", false, true)),
                defaultRole = Role.BABY,
            )
        val bothRoles = returning.copy(defaultRole = Role.PARENT)
        val parentFull =
            returning.copy(
                babyConnections = emptyList(),
                parentConnections =
                    (1..5).map { ConnectionUi("$it", "Baby device $it", false, it == 1) },
            )
        listOf("baby_only_1" to babyOnly1, "both_roles" to bothRoles, "cap" to parentFull)
            .forEach { (name, app) ->
                shot("home/$name") { HomeScreen(FakeAppController(app = app), {}) }
                shot("home/${name}_day", ShotLook(theme = Theme.LIGHT)) {
                    HomeScreen(FakeAppController(app = app), {})
                }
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
