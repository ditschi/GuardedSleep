package org.guardedsleep.app.ui.screens

import android.content.Context
import android.content.Intent
import androidx.compose.foundation.layout.Arrangement
import androidx.compose.foundation.layout.Column
import androidx.compose.runtime.Composable
import androidx.compose.runtime.LaunchedEffect
import androidx.compose.runtime.collectAsState
import androidx.compose.runtime.getValue
import androidx.compose.runtime.mutableStateOf
import androidx.compose.runtime.remember
import androidx.compose.runtime.setValue
import androidx.compose.ui.platform.LocalContext
import androidx.compose.ui.res.stringResource
import androidx.compose.ui.unit.dp
import org.guardedsleep.app.contract.R
import org.guardedsleep.app.ui.common.AlertAction
import org.guardedsleep.app.ui.common.AlertActionSpec
import org.guardedsleep.app.ui.common.AlertCounter
import org.guardedsleep.app.ui.common.AlertDetails
import org.guardedsleep.app.ui.common.AlertFrame
import org.guardedsleep.app.ui.common.AlertHeadline
import org.guardedsleep.app.ui.common.AlertNote
import org.guardedsleep.app.ui.common.AlertSentence
import org.guardedsleep.app.ui.common.AlertSlots
import org.guardedsleep.app.ui.common.AlertStripLine
import org.guardedsleep.app.ui.common.AlertTemplate
import org.guardedsleep.app.ui.common.ControlLabel
import org.guardedsleep.app.ui.common.Glyph
import org.guardedsleep.app.ui.common.ListenButton
import org.guardedsleep.app.ui.common.ListenUi
import org.guardedsleep.app.ui.common.PAUSE_TAP_MINUTES
import org.guardedsleep.app.ui.common.QuietButton
import org.guardedsleep.app.ui.common.ScreenRoot
import org.guardedsleep.app.ui.common.SecondaryButton
import org.guardedsleep.app.ui.common.SoundMeter
import org.guardedsleep.app.ui.common.SoundReading
import org.guardedsleep.app.ui.common.customPeerName
import org.guardedsleep.app.ui.common.formatClock
import org.guardedsleep.app.ui.common.formatTime
import org.guardedsleep.app.ui.common.rememberWallNow
import org.guardedsleep.app.ui.common.spokenDuration
import org.guardedsleep.app.ui.common.statusHeadlineText
import org.guardedsleep.app.ui.common.statusKindOf
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ClaimResultUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentMonitorState
import org.guardedsleep.app.ui.theme.AlertPalette
import org.guardedsleep.app.ui.theme.LocalSafetyColors
import org.guardedsleep.app.wiring.ScreenReader

/** Brings the app to the front, as the "open the app" and test-alert actions do. */
internal fun openApp(ctx: Context) {
    ctx.packageManager.getLaunchIntentForPackage(ctx.packageName)?.let {
        ctx.startActivity(Intent(it).addFlags(Intent.FLAG_ACTIVITY_NEW_TASK))
    }
}

/**
 * S10: the full-screen noise alert on the shared template (frame 08): a flat status strip, the caps
 * label that says what the phone does, the headline, the time since the sound began, one sentence,
 * the live level and one pinned "Stop sound" or "Stop vibration"; Listen comes first among the
 * quiet controls, then "Pause 10 min" and "Pause 30 min". The wine palette is fixed and never
 * follows the colour scheme, and no Undo is offered here: a pause from a running alert has
 * acknowledged the event (`parent-alerts` "Pause noise alerts").
 */
@Composable
fun NoiseAlertContent(controller: AppController, onClose: () -> Unit) {
    val p = controller.parent.collectAsState().value
    val testSeen = rememberTestSeen(p)
    if (showsTestAlert(p, testSeen)) {
        TestAlertContent(controller, onClose)
        return
    }
    RealNoiseAlert(controller, p, onClose)
}

private fun showsTestAlert(p: ParentMonitorState, testSeen: Boolean): Boolean =
    (testSeen || p.noiseIsTest) && !p.noiseAlertActive

/**
 * A test is a confirmation, not a sound event (`parent-alerts` "Test alert"). The screen stays on
 * the test while it is open; a real alert, even during a test, takes it over.
 */
@Composable
private fun rememberTestSeen(p: ParentMonitorState): Boolean {
    var testSeen by remember { mutableStateOf(false) }
    LaunchedEffect(p.noiseIsTest, p.noiseAlertActive) {
        if (p.noiseAlertActive) testSeen = false else if (p.noiseIsTest) testSeen = true
    }
    return testSeen
}

/** The notion Listen and the room-sound label share: no audio plays without a connected link. */
private fun ParentMonitorState.linkConnected() = link.phase == LinkPhase.CONNECTED

/** What the real alert says right now: ended, and whether the sound channel is on at all. */
private class NoiseAlertFacts(
    val palette: AlertPalette,
    val ended: Boolean,
    val soundOn: Boolean,
    val connected: Boolean,
) {
    val labelRes =
        when {
            ended -> R.string.native_ui_noise_alert_label_stopped
            soundOn && connected -> R.string.native_ui_noise_alert_label_sound
            soundOn -> R.string.native_ui_noise_alert_label_no_sound
            else -> R.string.native_ui_noise_alert_label_vibrate
        }
    /**
     * No sentence while only the vibration runs or the link is down: "room sound is playing" would
     * be wrong.
     */
    val sentenceRes =
        when {
            ended -> R.string.native_ui_alert_ended
            soundOn && connected -> R.string.native_ui_noise_alert_sentence_sound
            else -> null
        }
}

@Composable
private fun RealNoiseAlert(controller: AppController, p: ParentMonitorState, onClose: () -> Unit) {
    val app = controller.app.collectAsState().value
    val settings = controller.settings.collectAsState().value
    val wall by rememberWallNow()
    val facts =
        NoiseAlertFacts(
            palette = LocalSafetyColors.current.noise,
            ended = !p.noiseAlertActive,
            soundOn = p.alertSetting?.sound?.on ?: true,
            connected = p.linkConnected(),
        )
    val palette = facts.palette
    val stripText = statusHeadlineText(statusKindOf(p.link), p.link, customPeerName(app.peerName))
    val threshold = p.babyThreshold ?: settings.threshold
    ScreenRoot("parent_noise_alert", background = palette.background) {
        AlertTemplate(
            AlertFrame("noise_alert_template", palette),
            AlertHeadline(
                stringResource(facts.labelRes),
                stringResource(R.string.native_ui_alert_title),
                "alert_title",
            ),
            details =
                AlertDetails(
                    counter = noiseCounter(p.noiseSinceWallMs ?: wall, wall),
                    sentence =
                        facts.sentenceRes?.let {
                            AlertSentence(stringResource(it), "alert_sentence")
                        },
                ),
            slots =
                AlertSlots(
                    strip = { AlertStripLine(palette, Glyph.LINK, stripText) },
                    body = { NoiseAlertBody(facts, SoundReading(p.level, threshold)) },
                    quiet = { NoiseQuietControls(controller, p, palette, onClose) },
                    action =
                        if (facts.ended) {
                            { NoiseAlertAction(facts, onClose) }
                        } else null,
                ),
        )
    }
}

@Composable
private fun noiseCounter(since: Long, wall: Long): AlertCounter {
    val down = (wall - since).coerceAtLeast(0L)
    val sinceText = formatTime(since)
    return AlertCounter(
        formatClock(down),
        stringResource(R.string.native_ui_noise_alert_counter_label, sinceText),
        stringResource(
            R.string.native_ui_noise_alert_counter_a11y,
            spokenDuration(down),
            sinceText,
        ),
        tag = "alert_since",
    )
}

@Composable
private fun NoiseAlertBody(facts: NoiseAlertFacts, reading: SoundReading) {
    SoundMeter(reading, live = true, alarm = true, tag = "alert_meter")
}

@Composable
private fun NoiseQuietControls(
    controller: AppController,
    p: ParentMonitorState,
    palette: AlertPalette,
    onClose: () -> Unit,
) {
    val ctx = LocalContext.current
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        ClaimControls(controller, p, palette)
        ListenButton(
            ListenUi(p.listen, p.linkConnected()),
            { controller.setListen(it) },
            tag = "alert_listen",
            compact = true,
        )
        PauseButton(controller, onClose)
        QuietButton(
            ControlLabel(stringResource(R.string.native_ui_alert_open_app), "alert_open_app"),
            {
                openApp(ctx)
                onClose()
            },
        )
    }
}

/**
 * The going-to-the-baby claim (`parent-alerts`, `multi-parent-pairings` 7.3): the button while it
 * is offered, the answer once sent, and the line on the other phone. Listen stays below it.
 */
@Composable
private fun ClaimControls(controller: AppController, p: ParentMonitorState, palette: AlertPalette) {
    val elsewhere = p.claimedElsewhere
    if (elsewhere != null) {
        val name =
            elsewhere.name
                ?: stringResource(R.string.native_ui_noise_alert_other_parent_default_name)
        AlertNote(
            stringResource(
                R.string.native_ui_noise_alert_other_going_to_baby,
                name,
                formatTime(elsewhere.sinceWallMs),
            ),
            "claim_elsewhere",
            palette,
        )
    }
    p.claimResult?.let {
        val text =
            when (it) {
                ClaimResultUi.DELIVERED -> R.string.native_ui_noise_alert_claim_delivered
                ClaimResultUi.NOT_DELIVERED -> R.string.native_ui_noise_alert_claim_not_delivered
            }
        AlertNote(stringResource(text), "claim_result", palette)
    }
    if (p.claimOffered) {
        SecondaryButton(
            ControlLabel(
                stringResource(R.string.native_ui_noise_alert_claim_action),
                "claim_action",
            ),
            { controller.claimNoise() },
        )
    }
}

/**
 * One tap pauses for the default time; the screen-reader flag lengthens the core's undo window. The
 * banner then changes the duration.
 */
@Composable
private fun PauseButton(controller: AppController, onClose: () -> Unit) {
    val ctx = LocalContext.current
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_pause_button), "alert_pause_button"),
        {
            controller.startPause(PAUSE_TAP_MINUTES, ScreenReader.active(ctx))
            onClose()
        },
    )
}

/** "OK" once the alert ended; while it runs the alert has Listen, Pause and Open instead. */
@Composable
private fun NoiseAlertAction(facts: NoiseAlertFacts, onClose: () -> Unit) {
    AlertAction(
        AlertActionSpec(stringResource(R.string.native_ui_common_ok), "alert_close"),
        facts.palette,
        onClose,
    )
}

/**
 * The test variant of the noise alert: the same template, palette, channel and full-screen path as
 * a real alert, but the words of a confirmation. The baby device stayed silent; OK returns to the
 * app, where the "did you hear and feel it?" question of the test sheet waits.
 */
@Composable
private fun TestAlertContent(controller: AppController, onClose: () -> Unit) {
    val app = controller.app.collectAsState().value
    val p = controller.parent.collectAsState().value
    val ctx = LocalContext.current
    val palette = LocalSafetyColors.current.noise
    val stripText = statusHeadlineText(statusKindOf(p.link), p.link, customPeerName(app.peerName))
    ScreenRoot("parent_test_alert", background = palette.background) {
        AlertTemplate(
            AlertFrame("test_alert_template", palette),
            AlertHeadline(
                stringResource(R.string.native_ui_alert_test_badge),
                stringResource(R.string.native_ui_noise_alert_test_headline),
                "test_alert_title",
            ),
            slots =
                AlertSlots(
                    strip = { AlertStripLine(palette, Glyph.LINK, stripText) },
                    body = {
                        AlertNote(
                            stringResource(R.string.native_ui_noise_alert_test_silent),
                            "test_alert_silent",
                            palette,
                        )
                    },
                    action = {
                        AlertAction(
                            AlertActionSpec(
                                stringResource(R.string.native_ui_common_ok),
                                "test_alert_ok",
                            ),
                            palette,
                            {
                                openApp(ctx)
                                onClose()
                            },
                        )
                    },
                ),
        )
    }
}
