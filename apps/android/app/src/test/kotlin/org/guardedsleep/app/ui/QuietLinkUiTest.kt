@file:OptIn(ExperimentalTestApi::class)

package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.test.ComposeUiTest
import androidx.compose.ui.test.ExperimentalTestApi
import androidx.compose.ui.test.assertIsDisplayed
import androidx.compose.ui.test.assertTextEquals
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.runComposeUiTest
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.model.BabyMonitorState
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkQuality
import org.guardedsleep.app.ui.model.LinkUi
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.SlowCause
import org.guardedsleep.app.ui.model.Theme
import org.guardedsleep.app.ui.screens.BabyMonitorScreen
import org.guardedsleep.app.ui.screens.ParentMonitorScreen
import org.guardedsleep.app.ui.screens.livenessSeconds
import org.guardedsleep.app.ui.theme.GuardedSleepTheme
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

/**
 * Liveness line, slow chip, no-sound line, quiet-send notice and diagnostics (`quiet-link-no-rtp`
 * 2.5).
 */
class QuietLinkUiTest : ShotBase() {
    private fun ComposeUiTest.parent(p: ParentMonitorState) = setContent {
        CompositionLocalProvider(LocalUiEnv provides TestEnv) {
            GuardedSleepTheme(Theme.DARK) {
                ParentMonitorScreen(
                    // Not connectedMonitor(): it replaces the link these tests set.
                    FakeAppController(
                        app = monitoringNursery,
                        parent = p,
                        settings = SettingsState(talkCoachSeen = true),
                    ),
                    {},
                )
            }
        }
    }

    private fun connected(link: org.guardedsleep.app.ui.model.LinkUi) =
        ParentMonitorState(link = link)

    // spec: connection-status/quiet-room
    @Test
    fun theLivenessLineCountsSecondsSinceTheLastContact() = runComposeUiTest {
        parent(connected(Connected.copy(lastAliveElapsedMs = ELAPSED - 7_000)))
        onNodeWithTag("link_liveness")
            .assertIsDisplayed()
            .assertTextEquals(str(R.string.native_ui_link_liveness, 7))
    }

    // spec: connection-status/slow-link
    @Test
    fun aSlowLinkOverMobileDataShowsTheChipWithItsCause() = runComposeUiTest {
        val link =
            Connected.copy(
                quality = LinkQuality.SLOW,
                slowDelaySeconds = 3,
                slowCause = SlowCause.MOBILE_DATA,
            )
        parent(connected(link))
        onNodeWithTag("link_slow_chip")
            .assertIsDisplayed()
            .assertTextEquals(str(R.string.native_ui_link_slow_mobile_data, 3))
    }

    @Test
    fun aRelayedSlowLinkNamesTheRelay() = runComposeUiTest {
        val link =
            Connected.copy(
                quality = LinkQuality.SLOW,
                slowDelaySeconds = 2,
                slowCause = SlowCause.RELAYED,
            )
        parent(connected(link))
        onNodeWithTag("link_slow_chip")
            .assertTextEquals(str(R.string.native_ui_link_slow_relayed, 2))
    }

    @Test
    fun aSlowLinkWithoutACauseUsesTheShortText() = runComposeUiTest {
        parent(connected(Connected.copy(quality = LinkQuality.SLOW, slowDelaySeconds = 2)))
        onNodeWithTag("link_slow_chip").assertTextEquals(str(R.string.native_ui_link_slow, 2))
    }

    @Test
    fun aGoodLinkShowsNoChip() = runComposeUiTest {
        parent(connected(Connected.copy(quality = LinkQuality.GOOD)))
        onNodeWithTag("link_slow_chip").assertDoesNotExist()
        onNodeWithTag("link_weak_chip").assertDoesNotExist()
    }

    // spec: connection-status/poor-quality-while-connected
    @Test
    fun aPoorLinkShowsTheWeakChip() = runComposeUiTest {
        parent(connected(Connected.copy(quality = LinkQuality.POOR)))
        onNodeWithTag("link_weak_chip").assertIsDisplayed()
        onNodeWithTag("link_slow_chip").assertDoesNotExist()
    }

    // spec: audio-monitoring/audio-does-not-resume
    @Test
    fun noSoundFromTheBabyShowsItsLine() = runComposeUiTest {
        parent(ParentMonitorState(link = Connected, peer = PeerStatusUi(noSound = true)))
        onNodeWithTag("link_no_sound")
            .assertIsDisplayed()
            .assertTextEquals(str(R.string.native_ui_link_no_sound))
    }

    @Test
    fun theDiagnosticsShowRoundTripTimeAndTheQuietSendRate() = runComposeUiTest {
        parent(
            ParentMonitorState(
                link = Connected.copy(rttMs = 42),
                peer = PeerStatusUi(sendLeakKbps = 40),
            )
        )
        onNodeWithTag("diag_rtt").assertTextEquals(str(R.string.native_ui_link_diagnostics_rtt, 42))
        onNodeWithTag("diag_send_leak")
            .assertTextEquals(str(R.string.native_ui_link_diagnostics_send_leak, 180))
    }

    // spec: audio-monitoring/browser-that-keeps-sending
    @Test
    fun theBabyShowsTheQuietSendNoticeWithMegabytesPerNight() = runComposeUiTest {
        setContent {
            CompositionLocalProvider(LocalUiEnv provides TestEnv) {
                GuardedSleepTheme(Theme.DARK, forceDark = true) {
                    BabyMonitorScreen(
                        FakeAppController(
                            app = BabyApp,
                            baby = BabyMonitorState(quietSendMegabytes = 144),
                        ),
                        {},
                    )
                }
            }
        }
        onNodeWithTag("quiet_send_notice").assertIsDisplayed()
    }

    // spec: connection-status/quiet-room
    @Test
    fun livenessCountsWholeSecondsSinceTheLastContactWhileConnected() {
        val link = LinkUi(phase = LinkPhase.CONNECTED, lastAliveElapsedMs = 10_000)
        assertEquals(7, livenessSeconds(link, 17_900))
        assertEquals(0, livenessSeconds(link, 9_000))
        assertNull(livenessSeconds(link.copy(phase = LinkPhase.RECONNECTING), 17_900))
        assertNull(livenessSeconds(link.copy(lastAliveElapsedMs = null), 17_900))
    }
}
