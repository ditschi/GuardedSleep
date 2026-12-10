@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollTo
import org.guardedsleep.app.ui.model.AppState
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.screens.HomeScreen

/** Shared set-up of the Home role card tests (`device-setup`, light track "Home role cards"). */
abstract class HomeRoleCardsBase : ShotBase() {
    protected fun rows(n: Int) =
        (1..n).map {
            ConnectionUi(ConnectionId("$it"), "Dev $it", isDefault = it == 1, selected = it == 1)
        }

    protected val both = bothRolesConnectionsApp.copy(defaultRole = Role.BABY)

    protected fun ComposeUiTest.home(app: AppState): FakeAppController {
        val c = FakeAppController(app = app)
        show { HomeScreen(c, {}) }
        return c
    }

    protected fun ComposeUiTest.top(tag: String) =
        onNodeWithTag(tag, useUnmergedTree = true).performScrollTo().getUnclippedBoundsInRoot().top
}
