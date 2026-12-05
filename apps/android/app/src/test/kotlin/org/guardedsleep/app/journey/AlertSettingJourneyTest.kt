package org.guardedsleep.app.journey

import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The alert setting of the parent phone (`rework-noise-alerting` slice 4.1, `parent-alerts`): the
 * default in Settings, the state line, the risky chip and the quick switch. Real UI over real
 * controllers and cores ([TestPhones] through [JourneyHost]); the tests select by test id and
 * assert what the screen shows, the setting that reaches the core and what stays on the device.
 */
class AlertSettingJourneyTest : JourneyHost() {
    // spec: parent-alerts/default-chosen-in-settings
    @Test
    fun theDefaultChosenInSettingsIsUsedByTheNextStart() {
        firstRunAndPair()
        stopMonitoring(Device.PARENT)
        parentChoosesTheDefault(Preset.SCREEN_AND_SOUND)
        storedDefaultIs(Preset.SCREEN_AND_SOUND)

        parentStartsMonitoringNextDay()
        awaitConnected()

        coreRunsTheSetting(Preset.SCREEN_AND_SOUND)
        storedDefaultIs(Preset.SCREEN_AND_SOUND)
        babyPhoneKeepsTheBuiltInDefault()
    }

    // spec: parent-alerts/risky-default-needs-confirmation
    @Test
    fun aDefaultWithoutSoundIsKeptOnlyAfterTheParentConfirms() {
        firstRunAndPair()
        stopMonitoring(Device.PARENT)
        parentOpensTheAlertSettings()

        parentPicksTheDefault(Preset.VIBRATE_ONLY)
        awaitShown(Device.PARENT, "alert_setting_default_confirm")
        // Not confirmed yet: the previous default stays.
        storedDefaultIs(Preset.SOUND_AND_VIBRATION)

        parentConfirmsTheRiskyDefault()
        storedDefaultIs(Preset.VIBRATE_ONLY)
        // The confirmation is gone and the choice is on the screen.
        awaitGone(Device.PARENT, "alert_setting_default_confirm")
    }

    // spec: parent-alerts/state-line-names-the-effect
    @Test
    fun theMonitorNamesTheEffectOfVibrateFirst() {
        firstRunAndPair()
        val atOnce = parentSeesStateLine()
        stopMonitoring(Device.PARENT)
        parentChoosesTheDefault(Preset.VIBRATE_FIRST)

        startFromHome(Device.PARENT)
        awaitConnected()

        // "Alerts: screen, vibration, sound" at once; the delayed sound adds its delay to it.
        val delayed = parentSeesStateLine()
        assertTrue("the line names the effect: '$delayed'", atOnce.isNotBlank())
        assertTrue(
            "the Vibrate first line '$delayed' extends the line '$atOnce' of the sound at once",
            delayed.startsWith(atOnce) && delayed.length > atOnce.length,
        )
    }

    // spec: parent-alerts/hint-on-the-monitor-one-tap-to-switch
    @Test
    fun oneTapOnTheChipSwitchesAVibrateOnlyMonitorToSoundAndVibration() {
        firstRunAndPair()
        stopMonitoring(Device.PARENT)
        parentChoosesTheDefault(Preset.VIBRATE_ONLY)
        startFromHome(Device.PARENT)
        awaitConnected()
        coreRunsTheSetting(Preset.VIBRATE_ONLY)

        parentTapsTheRiskyChip()

        coreRunsTheSetting(Preset.SOUND_AND_VIBRATION)
        awaitGone(Device.PARENT, "alert_risky_chip")
        // The chip switches the running session; the stored default stays what the parent chose.
        storedDefaultIs(Preset.VIBRATE_ONLY)
    }

    // spec: parent-alerts/two-taps-to-vibrate-only
    @Test
    fun theStateChipAndOnePresetSwitchToVibrateOnly() {
        firstRunAndPair()

        parentSwitchesInTwoTaps(Preset.VIBRATE_ONLY)

        coreRunsTheSetting(Preset.VIBRATE_ONLY)
        // A setting without sound is risky: the chip offers the way back.
        awaitShown(Device.PARENT, "alert_risky_chip")
        storedDefaultIs(Preset.SOUND_AND_VIBRATION)
    }

    // spec: parent-alerts/switch-lasts-for-the-session-failure
    @Test
    fun theSwitchEndsWithTheSessionAndTheNextStartUsesTheDefault() {
        firstRunAndPair()
        parentSwitchesInTwoTaps(Preset.VIBRATE_ONLY)
        coreRunsTheSetting(Preset.VIBRATE_ONLY)

        parentStopsAndStartsMonitoringAgain()
        awaitConnected()

        coreRunsTheSetting(Preset.SOUND_AND_VIBRATION)
        assertFalse_riskyChipShown()
        storedDefaultIs(Preset.SOUND_AND_VIBRATION)
    }

    // spec: parent-alerts/back-to-normal-during-an-event
    @Test
    fun switchingBackDuringAnEventAppliesToTheRunningEvent() {
        firstRunAndPair()
        parentSwitchesInTwoTaps(Preset.VIBRATE_ONLY)
        coreRunsTheSetting(Preset.VIBRATE_ONLY)
        phones.injectNoise()
        stepUntil("the event starts on the parent phone", timeoutMs = 30_000) {
            phones.parentNoiseAlerts > 0
        }
        val eventStart = phones.elapsedMs()
        step(EVENT_SWITCH_MS - (phones.elapsedMs() - eventStart))

        parentSwitchesInTwoTaps(Preset.SOUND_AND_VIBRATION)

        // The running event takes the setting at once and continues: no second full alert. The
        // tone and the audio at 42 s are the core's sequence (Rust scenario) and the platform's
        // playback (slice 5.2).
        coreRunsTheSetting(Preset.SOUND_AND_VIBRATION)
        assertEquals(1, phones.parentFullNoiseAlerts)
        assertTrue(phones.parent.parent.value.noiseAlertActive)
    }

    private fun assertFalse_riskyChipShown() =
        org.junit.Assert.assertFalse(
            "the risky chip is shown on the next start",
            isShown(Device.PARENT, "alert_risky_chip"),
        )

    private companion object {
        const val EVENT_SWITCH_MS = 40_000L
    }
}
