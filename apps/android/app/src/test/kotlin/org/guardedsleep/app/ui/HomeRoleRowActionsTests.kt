@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.getUnclippedBoundsInRoot
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import androidx.compose.ui.unit.dp
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/** The row buttons of the Home role cards sit on the name line and stay 48 dp at large font. */
class HomeRoleRowActionsTests : HomeRoleCardsBase() {
    // spec: device-setup/buttons-in-the-connection-row
    @Test
    fun theRowActionsSitOnTheNameLineAtNormalFontScale() = runComposeUiTest {
        home(both)

        val name =
            onNodeWithTag("home_connection_name_parent_1", useUnmergedTree = true)
                .performScrollTo()
                .getUnclippedBoundsInRoot()
        listOf("rename", "forget").forEach {
            val b =
                onNodeWithTag("connection_${it}_button_parent_1", useUnmergedTree = true)
                    .getUnclippedBoundsInRoot()
            assertTrue("$it starts on the name line: $b vs $name", b.top < name.bottom)
        }
    }

    // spec: device-setup/buttons-in-the-connection-row
    @Test
    fun theRowActionsStayAtLeast48DpAtDoubleFontScale() {
        RuntimeEnvironment.setFontScale(2f)
        runComposeUiTest {
            home(both)
            listOf("rename", "forget").forEach {
                val n =
                    onNodeWithTag("connection_${it}_button_parent_1", useUnmergedTree = true)
                        .performScrollTo()
                        .getUnclippedBoundsInRoot()
                assertTrue(
                    "$it is 48 dp wide and high: $n",
                    n.right - n.left >= 47.9.dp && n.bottom - n.top >= 47.9.dp,
                )
            }
        }
    }
}
