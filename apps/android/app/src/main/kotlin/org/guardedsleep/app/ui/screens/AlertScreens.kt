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
import org.guardedsleep.app.ui.model.AlertStyle
import org.guardedsleep.app.ui.model.AppController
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

/** What the real alert says right now: ended, discreet (vibration only) and sound stopped. */
private class NoiseAlertFacts(
    val palette: AlertPalette,
    val ended: Boolean,
    val discreet: Boolean,
    val soundStopped: Boolean,
    val escalatedAfter: Int?,
) {
    val labelRes =
        when {
            ended || soundStopped -> R.string.native_ui_noise_alert_label_stopped
            discreet -> R.string.native_ui_noise_alert_label_vibrate
            else -> R.string.native_ui_noise_alert_label_sound
        }
    val sentenceRes =
        when {
            ended -> R.string.native_ui_alert_ended
            discreet -> R.string.native_ui_alert_discreet_hint
            else -> R.string.native_ui_noise_alert_sentence_sound
        }
    val sentenceTag = if (discreet && !ended) "alert_discreet_hint" else "alert_sentence"
    val stopRes =
        if (discreet) R.string.native_ui_alert_stop_vibration
        else R.string.native_ui_alert_stop_sound
    val stopSubRes =
        if (discreet) R.string.native_ui_noise_alert_stop_vibration_sub
        else R.string.native_ui_noise_alert_stop_sound_sub
    val stoppedNoteRes =
        if (discreet) R.string.native_ui_alert_vibration_stopped
        else R.string.native_ui_alert_sound_stopped
}

@Composable
private fun RealNoiseAlert(controller: AppController, p: ParentMonitorState, onClose: () -> Unit) {
    val app = controller.app.collectAsState().value
    val settings = controller.settings.collectAsState().value
    val wall by rememberWallNow()
    var soundStopped by remember { mutableStateOf(false) }
    val escalatedAfter = p.noiseEscalatedAfterMin
    val facts =
        NoiseAlertFacts(
            palette = LocalSafetyColors.current.noise,
            ended = !p.noiseAlertActive,
            // Once the core switched the event to sound, the screen speaks of sound again.
            discreet = settings.alertStyle == AlertStyle.DISCREET && escalatedAfter == null,
            soundStopped = soundStopped,
            escalatedAfter = escalatedAfter,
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
                    sentence = AlertSentence(stringResource(facts.sentenceRes), facts.sentenceTag),
                ),
            slots =
                AlertSlots(
                    strip = { AlertStripLine(palette, Glyph.LINK, stripText) },
                    body = { NoiseAlertBody(facts, SoundReading(p.level, threshold)) },
                    quiet = { NoiseQuietControls(controller, p, onClose) },
                    action =
                        if (facts.soundStopped && !facts.ended) null
                        else {
                            {
                                NoiseAlertAction(facts, controller, onClose) {
                                    soundStopped = true
                                }
                            }
                        },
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
    val palette = facts.palette
    SoundMeter(reading, live = true, alarm = true, tag = "alert_meter")
    if (facts.escalatedAfter != null && !facts.ended) {
        AlertNote(
            stringResource(
                R.string.native_ui_parent_discreet_escalated,
                facts.escalatedAfter.toString(),
            ),
            "alert_escalated",
            palette,
        )
    }
    if (facts.soundStopped && !facts.ended) {
        AlertNote(stringResource(facts.stoppedNoteRes), "alert_sound_stopped", palette)
    }
}

@Composable
private fun NoiseQuietControls(
    controller: AppController,
    p: ParentMonitorState,
    onClose: () -> Unit,
) {
    val ctx = LocalContext.current
    Column(verticalArrangement = Arrangement.spacedBy(10.dp)) {
        ListenButton(
            ListenUi(p.listen, p.link.phase == LinkPhase.CONNECTED),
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
 * One tap pauses for the default time; the screen-reader flag lengthens the core's undo window. The
 * banner then changes the duration.
 */
@Composable
private fun PauseButton(controller: AppController, onClose: () -> Unit) {
    val ctx = LocalContext.current
    SecondaryButton(
        ControlLabel(stringResource(R.string.native_ui_snooze_button), "alert_pause_button"),
        {
            controller.startPause(PAUSE_TAP_MINUTES, ScreenReader.active(ctx))
            onClose()
        },
    )
}

/** "OK" once the alert ended, else the pinned stop action (the caller hides it after the stop). */
@Composable
private fun NoiseAlertAction(
    facts: NoiseAlertFacts,
    controller: AppController,
    onClose: () -> Unit,
    onStopped: () -> Unit,
) {
    if (facts.ended) {
        AlertAction(
            AlertActionSpec(stringResource(R.string.native_ui_common_ok), "alert_close"),
            facts.palette,
            onClose,
        )
        return
    }
    AlertAction(
        AlertActionSpec(
            stringResource(facts.stopRes),
            "alert_stop_sound",
            sub = stringResource(facts.stopSubRes),
        ),
        facts.palette,
        {
            onStopped()
            controller.stopAlertSound()
        },
    )
}

/**
 * The test variant of the noise alert: the same template, palette, channel and full-screen path as
 * a real alert, but the words of a confirmation. The baby device stayed silent; OK ends the test
 * (sound and vibration stop) and returns to the app, where the "did you hear and feel it?" question
 * of the test sheet waits.
 */
@Composable
private fun TestAlertContent(controller: AppController, onClose: () -> Unit) {
    val app = controller.app.collectAsState().value
    val p = controller.parent.collectAsState().value
    val settings = controller.settings.collectAsState().value
    val ctx = LocalContext.current
    val palette = LocalSafetyColors.current.noise
    val stripText = statusHeadlineText(statusKindOf(p.link), p.link, customPeerName(app.peerName))
    val styleRes =
        if (settings.alertStyle == AlertStyle.DISCREET) R.string.native_ui_probe_style_discreet
        else R.string.native_ui_probe_style_sound
    ScreenRoot("parent_test_alert", background = palette.background) {
        AlertTemplate(
            AlertFrame("test_alert_template", palette),
            AlertHeadline(
                stringResource(R.string.native_ui_alert_test_badge),
                stringResource(R.string.native_ui_noise_alert_test_headline),
                "test_alert_title",
            ),
            details =
                AlertDetails(
                    sentence = AlertSentence(stringResource(styleRes), "test_alert_style")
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
                                controller.stopAlertSound()
                                openApp(ctx)
                                onClose()
                            },
                        )
                    },
                ),
        )
    }
}
