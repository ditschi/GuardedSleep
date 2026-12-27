@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.activity.ComponentActivity
import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.AndroidComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertHeightIsEqualTo
import androidx.compose.ui.test.assertWidthIsEqualTo
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runAndroidComposeUiTest
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.Role
import org.junit.Test

/** `redesign-horizon-ui` slice 9 (`ui-appearance`): the mark in the app. */
class BrandMarkTests : ShotBase() {
    private fun AndroidComposeUiTest<ComponentActivity>.open(app: AppState) {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepRoot(FakeAppController(app = app))
            }
        }
        waitForIdle()
    }

    private fun AndroidComposeUiTest<ComponentActivity>.assertMark() {
        onNodeWithTag("brand_mark", useUnmergedTree = true)
            .assertWidthIsEqualTo(28.dp)
            .assertHeightIsEqualTo(28.dp)
        onNodeWithTag("brand_name", useUnmergedTree = true).assertExists()
    }

    // spec: ui-appearance/mark-in-the-app
    @Test
    fun homeShowsTheMarkNextToTheName() =
        runAndroidComposeUiTest<ComponentActivity> {
            open(twoConnectionsApp.copy(role = null))
            onNodeWithTag("home_title").assertExists()
            assertMark()
        }

    // spec: ui-appearance/mark-in-the-app
    @Test
    fun theRoleChoiceShowsTheMarkNextToTheName() =
        runAndroidComposeUiTest<ComponentActivity> {
            open(AppState(permissionsIntroDone = true))
            onNodeWithTag("role_title").assertExists()
            assertMark()
        }

    // spec: ui-appearance/mark-in-the-app
    @Test
    fun theMonitorShowsNoMark() =
        runAndroidComposeUiTest<ComponentActivity> {
            open(twoConnectionsApp.copy(role = Role.PARENT, monitoring = true))
            onNodeWithTag("parent_headline", useUnmergedTree = true).assertExists()
            onNodeWithTag("brand_mark", useUnmergedTree = true).assertDoesNotExist()
        }
}
