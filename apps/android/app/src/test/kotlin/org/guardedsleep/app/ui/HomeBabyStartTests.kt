@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import android.Manifest
import android.app.Application
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.performScrollTo
import androidx.compose.ui.test.runComposeUiTest
import androidx.test.core.app.ApplicationProvider
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.Shadows.shadowOf

/** `device-setup` "Start button on the baby role card". */
class HomeBabyStartTests : HomeRoleCardsBase() {
    private val parents =
        listOf(
            ConnectionUi(ConnectionId("1"), "Ben's phone", isDefault = true, selected = true),
            ConnectionUi(
                ConnectionId("2"),
                "Anna's phone",
                isDefault = false,
                selected = false,
                lastUsedDay = 20_000,
            ),
        )

    private val babyOnly =
        noConnectionsApp.copy(role = Role.BABY, paired = true, babyConnections = parents)

    private fun grantMicrophone() =
        shadowOf(ApplicationProvider.getApplicationContext<Application>())
            .grantPermissions(Manifest.permission.RECORD_AUDIO)

    // spec: device-setup/baby-only-device
    @Test
    fun theBabyCardStartsTheLastUsedParentDeviceFromAButtonUnderItsHeader() = runComposeUiTest {
        grantMicrophone()
        val c = home(babyOnly)

        assertTrue("above the rows", top("home_baby_start") < top("connection_row_baby_1"))
        onNodeWithTag("home_baby_start")
            .performScrollTo()
            .assertTextEquals("Start as baby device")
            .performClick()
        assertEquals(listOf("startConnection:BABY:2"), c.calls)
    }

    // spec: device-setup/both-roles-with-the-parent-card-first
    @Test
    fun aDeviceWithBothRolesKeepsTheParentCardFirstAndHasTheButtonOnTheBabyCard() =
        runComposeUiTest {
            grantMicrophone()
            home(
                bothRolesConnectionsApp.copy(
                    defaultRole = Role.PARENT,
                    babyConnections = parents,
                )
            )

            assertTrue("parent first", top("home_role_card_parent") < top("home_role_card_baby"))
            assertTrue(
                "in the baby card",
                top("home_role_card_baby") < top("home_baby_start"),
            )
        }

    // spec: device-setup/microphone-missing-on-the-baby-card-failure
    @Test
    fun withoutTheMicrophoneTheButtonAsksForItAndStartsNothing() = runComposeUiTest {
        val c = home(babyOnly.copy(microphoneNeeded = true))

        onNodeWithTag("home_baby_start")
            .performScrollTo()
            .assertTextEquals("Allow microphone")
            .performClick()
        assertEquals(emptyList<String>(), c.calls)
    }

    // spec: device-setup/microphone-missing-on-the-baby-card-failure
    @Test
    fun aDeviceThatLastListenedAsParentAlsoAsksForTheMicrophoneFirst() = runComposeUiTest {
        val c = home(bothRolesConnectionsApp.copy(role = Role.PARENT, babyConnections = parents))

        onNodeWithTag("home_baby_start")
            .performScrollTo()
            .assertTextEquals("Allow microphone")
            .performClick()
        assertEquals(emptyList<String>(), c.calls)
    }

    // spec: device-setup/no-parent-device-paired-failure
    @Test
    fun withoutAPairedParentDeviceThereIsNoStartButton() = runComposeUiTest {
        home(babyOnly.copy(babyConnections = emptyList()))

        onNodeWithTag("home_baby_start").assertDoesNotExist()
        onNodeWithTag("home_new_pairing_baby").assertExists()
    }
}
