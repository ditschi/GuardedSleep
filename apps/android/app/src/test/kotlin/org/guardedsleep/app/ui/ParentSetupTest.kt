@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.common.RowState
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.SetupActions
import org.guardedsleep.app.ui.screens.SetupChecks
import org.guardedsleep.app.ui.screens.SetupContent
import org.guardedsleep.app.ui.screens.SetupRow
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Ignore
import org.junit.Test

/** `link-supervision` "Onboarding names the single point of failure" on the parent setup. */
class ParentSetupTest : ShotBase() {
    @Ignore("red: 9.1 onboarding-names-the-single-point-of-failure, green is 9.2")
    @Test
    fun theParentSetupNamesTheSinglePointOfFailure() = runComposeUiTest {
        // spec: link-supervision/onboarding-names-the-single-point-of-failure
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK) {
                    SetupContent(
                        Role.PARENT,
                        SetupChecks(SetupRow.values().associateWith { RowState.DONE }),
                        SetupActions({}, {}),
                    )
                }
            }
        }
        onNodeWithTag("parent_single_point_of_failure").assertExists()
    }
}
