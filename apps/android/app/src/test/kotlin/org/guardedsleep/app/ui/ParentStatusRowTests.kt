@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performClick
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.ConnectionUi
import org.guardedsleep.app.ui.model.ParentDeviceStatus
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.screens.ConnectionRow
import org.guardedsleep.app.ui.screens.ConnectionRowActions
import org.guardedsleep.app.ui.screens.ConnectionRowSpec
import org.guardedsleep.app.ui.screens.RowDialogs
import org.junit.Assert.assertEquals
import org.junit.Test

/**
 * The baby unit's parent device rows (`baby-parent-devices-list`): every status gets its one
 * sentence, and "Allow" is on the "Not connected" row only. The copy is the English master.
 */
class ParentStatusRowTests : ShotBase() {
    private val expected =
        mapOf(
            ParentDeviceStatus.CONNECTED to
                "Connected now. You can forget it when it is not connected.",
            ParentDeviceStatus.PLACES_FULL to
                "Not connected. Two devices are connected; only two can be at once.",
            ParentDeviceStatus.ALLOWED to "Can connect for 2 minutes. Open GuardedSleep on Dad.",
            ParentDeviceStatus.NOT_CONNECTED to "Not connected.",
            ParentDeviceStatus.RECONNECTING to "Reconnecting by itself.",
            ParentDeviceStatus.WAITING to "Waiting for this device.",
            ParentDeviceStatus.STOPPED_ON_PARENT to "Monitoring has stopped on this device.",
            ParentDeviceStatus.NEEDS_PAIR_AGAIN to "Not connected. Pair this device again.",
            ParentDeviceStatus.FAILED to "Not connected.",
        )

    // spec: link-supervision/dad-drops-past-his-grace-period
    // spec: link-supervision/needs-pairing-again
    // spec: link-supervision/lasting-failure-has-no-allow-failure-guard
    @Test
    fun everyStatusHasItsSentenceAndOnlyNotConnectedOffersAllow() {
        assertEquals(ParentDeviceStatus.entries.toSet(), expected.keys)
        expected.forEach { (status, sentence) ->
            runComposeUiTest {
                var allowed = 0
                val row =
                    ConnectionUi(
                        ConnectionId("2"),
                        "Dad",
                        false,
                        false,
                        connected = status == ParentDeviceStatus.CONNECTED,
                        status = status,
                    )
                show {
                    ConnectionRow(
                        ConnectionRowSpec(Role.BABY, row, "Dad", 0),
                        ConnectionRowActions(RowDialogs(), {}, {}, onAllow = { allowed++ }),
                    )
                }
                val tag =
                    if (status == ParentDeviceStatus.CONNECTED) "connection_connected_note_baby_2"
                    else "connection_status_baby_2"
                onNodeWithTag(tag).assertTextEquals(sentence)
                if (status.offersAllow) {
                    onNodeWithTag("connection_allow_button_baby_2").performClick()
                    assertEquals("$status: one tap", 1, allowed)
                } else {
                    onNodeWithTag("connection_allow_button_baby_2").assertDoesNotExist()
                }
            }
        }
    }
}
