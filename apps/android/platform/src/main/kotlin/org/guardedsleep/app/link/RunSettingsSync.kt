package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.AlertOutput
import org.guardedsleep.app.ui.model.NoiseChoices
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.effectiveWindowSeconds
import uniffi.guardedsleep_core.LinkInput

/** Pushes changed settings to the running core and media; the core decides what they mean. */
internal class RunSettingsSync(private val applySilence: (Boolean) -> Unit) {
    fun apply(r: Run, before: SettingsState, after: SettingsState) {
        if (r.role == Role.BABY) pushBaby(r, before, after)
        if (after.alertGainPct != before.alertGainPct) {
            r.runner.media { it.setPlaybackGainPct(after.alertGainPct) }
        }
        // The route is the parent's alert output only: the baby's talk-back plays on the alarm
        // stream, and `setSpeakerphoneOn` does not move it (design §4; it never helped).
        if (r.role == Role.PARENT && after.alertOutput != before.alertOutput) {
            r.runner.media { it.setSpeakerOnly(after.alertOutput == AlertOutput.SPEAKER_ONLY) }
        }
        if (r.role == Role.BABY) pushSilence(r, before, after)
    }

    private fun pushBaby(r: Run, before: SettingsState, after: SettingsState) {
        if (after.noiseGateChangedFrom(before)) {
            r.runner.input(
                LinkInput.SetNoiseGate(
                    NoiseLimits.clamp(after.threshold),
                    (after.holdSeconds * 1000L).toULong(),
                    // A hold-only change raises the window to twice the hold (the core's rule).
                    (effectiveWindowSeconds(after) * 1000L).toULong(),
                )
            )
        }
        if (after.audioTailChangedFrom(before)) {
            r.runner.input(LinkInput.SetAudioTail(audioTailMsOf(after)))
        }
        if (after.talkBackChoice != before.talkBackChoice) sendTalkBack(r.runner, after)
    }

    private fun pushSilence(r: Run, before: SettingsState, after: SettingsState) {
        if (r.monitoring && after.silenceWhileMonitoring != before.silenceWhileMonitoring) {
            applySilence(after.silenceWhileMonitoring)
        }
    }

    fun sendTalkBack(runner: LinkRunner, s: SettingsState) {
        runner.input(
            LinkInput.SetTalkBack(
                s.talkBackEnabled,
                TalkMapping.level(s.talkVolumePct),
                s.talkChime,
            )
        )
    }
}

/** The audio tail the core is told for [s], kept inside 2..=60 s (the core ignores others). */
internal fun audioTailMsOf(s: SettingsState): ULong =
    (s.audioTailSeconds.coerceIn(NoiseChoices.MIN_TAIL_SECONDS, NoiseChoices.MAX_TAIL_SECONDS) *
            1000L)
        .toULong()
