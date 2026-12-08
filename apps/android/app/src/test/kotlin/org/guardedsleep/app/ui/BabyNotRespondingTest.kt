@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTouchInput
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyKioskScreen
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Test
import org.robolectric.RuntimeEnvironment

/**
 * `connection-status` "Adult checks the baby phone": the touch-woken kiosk of an unreachable
 * parent.
 */
class BabyNotRespondingTest : ShotBase() {
    // spec: connection-status/adult-checks-the-baby-phone
    @Test
    fun theTouchWokenKioskSaysTheParentDeviceIsNotRespondingAndTheAppIsStillTrying() =
        runComposeUiTest {
            val text =
                RuntimeEnvironment.getApplication()
                    .getString(R.string.native_ui_baby_status_not_responding)
            setContent {
                CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                    GuardedSleepTheme(Theme.DARK, forceDark = true) {
                        BabyKioskScreen(
                            FakeAppController(
                                app = BabyApp.copy(role = Role.BABY),
                                baby =
                                    BabyMonitorState(
                                        link = link(LinkPhase.RECONNECTING, 1, 120_000),
                                        kioskLocked = true,
                                    ),
                            )
                        )
                    }
                }
            }
            onNodeWithTag("baby_kiosk").performTouchInput {
                down(center)
                up()
            }
            waitForIdle()
            onNodeWithTag("baby_kiosk_headline").assertIsDisplayed().assertTextEquals(text)
        }
}
