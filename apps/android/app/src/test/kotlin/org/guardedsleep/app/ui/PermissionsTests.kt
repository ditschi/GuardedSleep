@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.Manifest
import android.app.Application
import android.app.NotificationManager
import android.provider.Settings
import androidx.activity.ComponentActivity
import androidx.compose.foundation.layout.Box
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.platform.testTag
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextContains
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.onNodeWithText
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runAndroidComposeUiTest
import androidx.compose.ui.test.runComposeUiTest
import androidx.lifecycle.Lifecycle
import androidx.lifecycle.LifecycleOwner
import androidx.lifecycle.LifecycleRegistry
import androidx.lifecycle.compose.LocalLifecycleOwner
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.RowState
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.LocalScannerView
import org.guardedsleep.app.ui.screens.PairParentScreen
import org.guardedsleep.app.ui.screens.PermissionActions
import org.guardedsleep.app.ui.screens.PermissionRow
import org.guardedsleep.app.ui.screens.PermissionsContent
import org.guardedsleep.app.ui.screens.PermissionsScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.Shadows.shadowOf

/** `device-setup` "Permissions on first start" and "No later permission prompts". */
class PermissionsTests : ShotBase() {
    private val allRows = PermissionRow.entries

    // spec: device-setup/fresh-install
    @Test
    fun aFreshInstallShowsThePermissionScreenBeforeTheRoleChoice() = runComposeUiTest {
        val app = ApplicationProvider.getApplicationContext<Application>()
        val c = FakeAppController(app = AppState())
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
        }
        onNodeWithTag("permissions_screen").assertIsDisplayed()
        onNodeWithTag("role_title").assertDoesNotExist()
        // All six, each with its own reason on the row.
        val reasons =
            mapOf(
                "microphone" to R.string.native_ui_permissions_mic_why,
                "camera" to R.string.native_ui_permissions_camera_why,
                "notifications" to R.string.native_ui_setup_notifications_why,
                "full_screen" to R.string.native_ui_setup_lock_screen_why,
                "dnd" to R.string.native_ui_permissions_dnd_why,
                "background" to R.string.native_ui_setup_background_why,
            )
        for ((tag, why) in reasons) {
            onNodeWithTag("permission_row_$tag")
                .performScrollTo()
                .assertTextContains(app.getString(why))
        }
        onNodeWithTag("permissions_continue").performScrollTo().performClick()
        assertTrue(c.calls.contains("completePermissionsIntro"))
        // The app state then moves on: the role choice, with no checklist in between.
        onNodeWithTag("permissions_screen").assertDoesNotExist()
        onNodeWithTag("role_title").assertIsDisplayed()
    }

    @Test
    fun theScreenListsEveryPermissionWithItsReasonAndAction() = runComposeUiTest {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    PermissionsContent(
                        allRows,
                        allRows.associateWith { RowState.TODO },
                        emptySet(),
                        PermissionActions({}, {}, {}),
                    )
                }
            }
        }
        for (row in allRows) {
            onNodeWithTag("permission_row_${row.tag}").performScrollTo().assertIsDisplayed()
            onNodeWithTag("permission_row_${row.tag}_allow").assertExists()
            onNodeWithTag("permission_row_${row.tag}_later").assertExists()
        }
    }

    @Test
    fun laterAndAllowAreReportedPerRowAndAllowedRowsOfferNothing() = runComposeUiTest {
        val allowed = mutableListOf<PermissionRow>()
        val later = mutableListOf<PermissionRow>()
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    PermissionsContent(
                        allRows,
                        allRows.associateWith {
                            if (it == PermissionRow.CAMERA) RowState.DONE else RowState.TODO
                        },
                        emptySet(),
                        PermissionActions({ allowed += it }, { later += it }, {}),
                    )
                }
            }
        }
        onNodeWithTag("permission_row_camera_allow").assertDoesNotExist()
        onNodeWithTag("permission_row_microphone_allow").performScrollTo().performClick()
        onNodeWithTag("permission_row_dnd_later").performScrollTo().performClick()
        assertEquals(listOf(PermissionRow.MICROPHONE), allowed)
        assertEquals(listOf(PermissionRow.DND), later)
    }

    @Test
    fun withEverythingAllowedContinueLeads() = runComposeUiTest {
        var continued = false
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    PermissionsContent(
                        allRows,
                        allRows.associateWith { RowState.DONE },
                        emptySet(),
                        PermissionActions({}, {}, { continued = true }),
                    )
                }
            }
        }
        onNodeWithTag("permissions_count").assertTextEquals("6 of 6 allowed")
        onNodeWithTag("permissions_continue").performScrollTo().performClick()
        assertTrue(continued)
    }

    // spec: device-setup/allow-all
    @Test
    fun thereIsNoAllowAllEveryOpenRowHasItsOwnAllowAndTheCountSaysHowFarItIs() = runComposeUiTest {
        val done = setOf(PermissionRow.MICROPHONE, PermissionRow.CAMERA)
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    PermissionsContent(
                        allRows,
                        allRows.associateWith { if (it in done) RowState.DONE else RowState.TODO },
                        emptySet(),
                        PermissionActions({}, {}, {}),
                    )
                }
            }
        }
        onNodeWithTag("permissions_allow_all").assertDoesNotExist()
        onNodeWithText("Allow all").assertDoesNotExist()
        for (row in allRows - done) {
            onNodeWithTag("permission_row_${row.tag}_allow").assertExists()
        }
        onNodeWithTag("permissions_count").assertTextEquals("2 of 6 allowed")
    }

    // spec: device-setup/one-row-at-a-time
    @Test
    fun allowOnOneRowOpensOnlyThatSettingAndTheRowAndCountFollowOnReturn() {
        val app = ApplicationProvider.getApplicationContext<Application>()
        shadowOf(app).grantPermissions(Manifest.permission.RECORD_AUDIO, Manifest.permission.CAMERA)
        val notifications = shadowOf(app.getSystemService(NotificationManager::class.java))
        notifications.setNotificationsEnabled(false)
        val owner = Resumable()
        runComposeUiTest {
            setContent {
                CompositionLocalProvider(
                    LocalUiEnv provides TestEnv,
                    LocalLifecycleOwner provides owner,
                ) {
                    GuardedSleepTheme(Theme.DARK) { PermissionsScreen(FakeAppController()) }
                }
            }
            onNodeWithTag("permissions_count").assertTextEquals("2 of 6 allowed")
            while (shadowOf(app).nextStartedActivity != null) Unit

            onNodeWithTag("permission_row_dnd_allow").performScrollTo().performClick()
            assertEquals(
                Settings.ACTION_NOTIFICATION_POLICY_ACCESS_SETTINGS,
                shadowOf(app).nextStartedActivity?.action,
            )

            notifications.setNotificationPolicyAccessGranted(true)
            runOnIdle { owner.leaveAndReturn() }
            onNodeWithTag("permission_row_dnd_allow").assertDoesNotExist()
            onNodeWithTag("permissions_count").assertTextEquals("3 of 6 allowed")
            assertNull("no further setting opens by itself", shadowOf(app).nextStartedActivity)
        }
    }

    // spec: device-setup/continue-with-rows-open-failure
    @Test
    fun continueWithFourRowsOpenLeadsToTheRoleChoice() = runComposeUiTest {
        val app = ApplicationProvider.getApplicationContext<Application>()
        shadowOf(app).grantPermissions(Manifest.permission.RECORD_AUDIO, Manifest.permission.CAMERA)
        shadowOf(app.getSystemService(NotificationManager::class.java))
            .setNotificationsEnabled(false)
        val c = FakeAppController(app = AppState())
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) { GuardedSleepRoot(c) }
        }
        onNodeWithTag("permissions_count").assertTextEquals("2 of 6 allowed")
        onNodeWithTag("permissions_continue").performScrollTo().performClick()
        onNodeWithTag("role_title").assertIsDisplayed()
    }

    // spec: device-setup/everything-allowed-up-front
    @Test
    fun aCameraAllowedOnTheFirstStartIsNotAskedForAgainOnTheScanScreen() =
        runAndroidComposeUiTest<ComponentActivity> {
            val app = ApplicationProvider.getApplicationContext<Application>()
            shadowOf(app).grantPermissions(Manifest.permission.CAMERA)
            showScanScreen()
            onNodeWithTag("pair_scanner").assertExists()
            assertNull(shadowOf(activity).lastRequestedPermission)
        }

    /** The guard above reads a live probe: without the camera the same screen does ask. */
    @Test
    fun aMissingCameraIsAskedForOnTheScanScreen() =
        runAndroidComposeUiTest<ComponentActivity> {
            showScanScreen()
            waitForIdle()
            assertNotNull(shadowOf(activity).lastRequestedPermission)
        }

    /** The scan screen reading the real camera permission, not the fixed answer of [TestEnv]. */
    private fun ComposeUiTest.showScanScreen() = setContent {
        CompositionLocalProvider(
            LocalUiEnv provides TestEnv.copy(cameraGranted = null),
            LocalScannerView provides { _, m -> Box(m.testTag("pair_scanner")) },
        ) {
            GuardedSleepTheme(Theme.DARK) { PairParentScreen(FakeAppController()) }
        }
    }

    /**
     * A screen's lifecycle that the test pauses and resumes, as a trip to a system setting does.
     */
    private class Resumable : LifecycleOwner {
        private val registry = LifecycleRegistry.createUnsafe(this)
        override val lifecycle: Lifecycle = registry

        init {
            registry.currentState = Lifecycle.State.RESUMED
        }

        fun leaveAndReturn() {
            registry.currentState = Lifecycle.State.STARTED
            registry.currentState = Lifecycle.State.RESUMED
        }
    }
}
