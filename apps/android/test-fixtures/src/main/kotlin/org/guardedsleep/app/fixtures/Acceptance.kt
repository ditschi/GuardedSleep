package org.guardedsleep.app.fixtures

import java.io.File
import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.tile.TileTapResult
import org.guardedsleep.app.tile.tapTile
import org.guardedsleep.app.ui.model.AlertPresetUi
import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SilenceRequest
import org.guardedsleep.app.ui.model.StartVolumeUi
import org.guardedsleep.app.ui.model.TalkUi

/**
 * Layer 2 of the acceptance tests (`dev-toolchain` "Acceptance tests at agreed seams"): domain
 * verbs and observations over a driver. Every public verb is a term of `openspec/glossary.md`; the
 * vocabulary test checks that. Contract types only, never a UniFFI type.
 */
class Acceptance private constructor(private val driver: AcceptanceDriver) {
    val baby = AcceptanceDevice(driver, Role.BABY)
    val parent = AcceptanceDevice(driver, Role.PARENT)

    /** Time passes on both devices. */
    fun passes(duration: Duration) = driver.advance(duration.inWholeMilliseconds)

    fun close() = driver.close()

    companion object {
        /** Two paired devices, both monitoring, the link verified. */
        fun pairedAndConnected(dir: File, babyDevSound: DevSoundHook? = null): Acceptance {
            val driver = TestPhonesDriver(TestPhones.create(dir, babyDevSound))
            driver.pairAndConnect()
            return Acceptance(driver).also {
                // What happened while pairing is not part of the test's story.
                it.baby.beginsHere()
                it.parent.beginsHere()
            }
        }

        /** As [pairedAndConnected], but the baby platform never has a device status to report. */
        fun pairedWithoutBabyStatus(dir: File): Acceptance {
            val phones = TestPhones.create(dir)
            phones.setBabyStatusAvailable(false)
            val driver = TestPhonesDriver(phones)
            driver.pairAndConnect()
            return Acceptance(driver)
        }

        /** The DSL over any driver (a driver test double, or a future runner). */
        fun over(driver: AcceptanceDriver) = Acceptance(driver)
    }
}

/** One device (baby or parent) as the acceptance tests talk about it. */
class AcceptanceDevice
internal constructor(private val driver: AcceptanceDriver, private val role: Role) {
    private val me: AppController
        get() = driver.controller(role)

    // Actions

    fun starts() {
        me.startMonitoring()
        beginsHere()
    }

    fun stops() = me.stopMonitoring()

    /**
     * Parent: taps "Stop monitoring" on the open prompt. The card button and the notification
     * action both call this one controller entry, with no confirmation in between.
     */
    fun tapsStopOnThePrompt() {
        seesPrompt()
        me.stopMonitoring()
    }

    fun acknowledgesAlarm() = me.acknowledgeAlarm()

    fun listens() = me.setListen(ListenMode.ON)

    /** The device's surroundings are at [rms] (0.0 to 1.0) whenever the app measures them. */
    fun measuresAmbientLevel(rms: Double) = driver.ambientLevel(role, rms)

    /** The setting "start the alert to fit the room" is switched on or off. */
    fun adaptsStartVolume(on: Boolean = true) = me.setAdaptStartVolume(on)

    /** The parent runs the test alert from its own sheet. */
    fun runsTestAlert() = me.requestTestAlert()

    /** The test alert sheet is closed (or left by rotation, which keeps nothing either). */
    fun closesTestSheet() = me.closeTestSheet()

    fun talks() = driver.talk(role, pressed = true)

    fun hearsNoise(rms: Double = NOISE_RMS) = driver.noise(rms)

    fun noiseStops() = driver.noise(null)

    /**
     * The baby hears short repeated sounds for [duration]: [LOUD_MS] loud, then [QUIET_MS] quiet,
     * so each sound is far below the noise hold time and the gaps outlast the gate release (2 s),
     * so they never join. Time passes; the microphone is quiet afterwards.
     */
    fun hearsShortSounds(duration: Duration) {
        var elapsed = 0L
        while (elapsed < duration.inWholeMilliseconds) {
            driver.noise(NOISE_RMS)
            driver.advance(LOUD_MS)
            driver.noise(null)
            driver.advance(QUIET_MS)
            elapsed += LOUD_MS + QUIET_MS
        }
    }

    fun pauses(duration: Duration) =
        me.startPause(duration.inWholeMinutes.toInt(), undoExtended = false)

    /** The parent asks the baby phone to silence itself. */
    fun requestsSilence() = me.requestSilenceBaby()

    /** The baby phone has no Do Not Disturb access. */
    fun lacksDoNotDisturbAccess() = driver.doNotDisturbAccess(granted = false)

    /** The system removed the baby phone's quiet-mode rule. */
    fun losesQuietRule() = driver.removeQuietRule()

    /**
     * The parent taps the Quick Settings tile; [screenReader] is whether a screen reader is active.
     * On a locked screen the pause waits for [unlocks].
     */
    fun tapsQuickSettingsTile(screenReader: Boolean = false) {
        val result =
            tapTile(me, driver.wallMs(), screenReader) { block ->
                if (locked) pendingUnlock = block else block.run()
            }
        if (result == TileTapResult.OPEN_APP) appOpened = true
    }

    fun locksScreen() {
        locked = true
    }

    /** The device is unlocked; what waited for the unlock runs now. */
    fun unlocks() {
        locked = false
        pendingUnlock?.run()
        pendingUnlock = null
    }

    fun networkDown() = driver.networkDown(role)

    fun networkUp() {
        attemptsAtRestore = driver.attemptsCreated(role)
        driver.networkUp(role)
    }

    /** The device's network is off for [duration] (time passes), then back. */
    fun losesNetwork(duration: Duration) {
        networkDown()
        driver.advance(duration.inWholeMilliseconds)
        networkUp()
    }

    fun isKilled() = driver.kill(role)

    /** From now on the device's sealed pairing record cannot be written. */
    fun sealedWriteFails() = driver.failSealedWrites(role, fail = true)

    fun restarts() {
        driver.restart(role)
        beginsHere()
    }

    /** Parent: taps "Keep trying" on the prompt; the tone chain counts from now on. */
    fun keepsTrying() {
        me.keepTrying()
        chainSinceMs = driver.elapsedMs()
    }

    /** The parent stores [preset] as the default for every start (Settings > Alerts). */
    fun choosesDefaultAlertSetting(preset: AlertPresetUi) {
        val setting = me.alertPreset(preset)
        me.updateSettings { it.copy(defaultAlertSetting = setting) }
    }

    /** The parent switches the running session to [preset] (the quick switch); it is not stored. */
    fun switchesAlertSetting(preset: AlertPresetUi) =
        me.switchSessionAlertSetting(me.alertPreset(preset))

    /** The parent taps dismiss on the risky chip. */
    fun dismissesRiskyChip() = me.dismissRiskyChip()

    // Observations

    private val link
        get() = if (role == Role.BABY) me.baby.value.link else me.parent.value.link

    fun sees(phase: LinkPhase) =
        check(link.phase == phase) { "$role sees ${link.phase}, not $phase" }

    fun seesLevel(level: Int) =
        check(link.level == level) { "$role sees level ${link.level}, not $level" }

    fun eventuallySees(phase: LinkPhase, within: Duration = 60.seconds) =
        driver.advanceUntil("$role sees $phase", within.inWholeMilliseconds) { link.phase == phase }

    fun hasLinkLostAlarm() =
        check(driver.linkLostAlarms(role) > 0) { "$role raised no link-lost alarm" }

    fun hasNoAlarm() = check(driver.linkLostAlarms(role) == 0) { "$role raised a link-lost alarm" }

    fun seesLinkRestored() =
        check(me.parent.value.restoredAfterMs != null) { "$role sees no link restored" }

    fun seesNoiseAlert() = check(me.parent.value.noiseAlertActive) { "$role sees no noise alert" }

    fun hasNoNoiseAlert() =
        check(driver.noiseAlerts(role) == 0) {
            "$role raised ${driver.noiseAlerts(role)} noise alerts"
        }

    fun hasRaisedFullNoiseAlerts(count: Int) =
        check(driver.alertStarts(role).screens == count) {
            "$role raised ${driver.alertStarts(role).screens} full noise alerts, expected $count"
        }

    /**
     * The alert sequence started once: one display alert, one vibration start, the warning tone.
     */
    fun hasStartedItsAlertOnce() {
        val a = driver.alertStarts(role)
        check(a.screens == 1 && a.vibrations == 1 && a.tones >= 1) {
            "$role started $a, expected one display alert, one vibration start and the warning tone"
        }
    }

    /** No display alert, vibration or warning tone started (a pause, or no noise). */
    fun hasStartedNoAlertChannel() {
        val a = driver.alertStarts(role)
        check(a == AlertStarts(0, 0, 0)) { "$role started $a, expected no alert channel" }
    }

    fun seesSilenceRequest(state: SilenceRequest) =
        check(me.parent.value.silenceRequest == state) {
            "$role sees the silence request ${me.parent.value.silenceRequest}, not $state"
        }

    /** The baby screen says quiet mode was turned on by the parent device. */
    fun seesQuietModeTurnedOnByParent() = checkQuietModeOwner(byParent = true)

    /** The baby screen says plainly that quiet mode is on, without naming the parent. */
    fun seesQuietModeTurnedOnByItself() = checkQuietModeOwner(byParent = false)

    private fun checkQuietModeOwner(byParent: Boolean) {
        val b = me.baby.value
        check(b.silenceApplied == true) { "$role shows quiet mode off" }
        check(b.silenceByParent == byParent) {
            "$role shows quiet mode turned on by the parent: ${b.silenceByParent}, not $byParent"
        }
    }

    fun seesMissedEventsNotice() =
        check(me.parent.value.missed != null) { "$role sees no missed-events notice" }

    fun seesRoomActivity() =
        check(me.parent.value.roomActiveSinceWallMs != null) { "$role sees no room activity" }

    fun seesNoRoomActivity() =
        check(me.parent.value.roomActiveSinceWallMs == null) {
            "$role sees room activity since ${me.parent.value.roomActiveSinceWallMs}"
        }

    fun seesPairingVerified() =
        check(link.phase == LinkPhase.CONNECTED) { "$role has no verified pairing: ${link.phase}" }

    fun seesWarning() =
        check(
            me.baby.value.securityWarning ||
                me.parent.value.securityWarning ||
                link.failureKey != null
        ) {
            "$role sees no failure or security warning"
        }

    fun seesTalk(state: TalkUi) =
        check(me.parent.value.talk == state) {
            "$role sees talk ${me.parent.value.talk}, not $state"
        }

    fun seesStartVolume(volume: StartVolumeUi) =
        check(me.parent.value.testStartVolume == volume) {
            "$role shows ${me.parent.value.testStartVolume}, not $volume"
        }

    fun seesNoStartVolume() =
        check(me.parent.value.testStartVolume == null) { "$role still shows a start volume" }

    /** The running setting is the one the core defines for [preset]. */
    fun hasAlertSetting(preset: AlertPresetUi) =
        check(runningAlertSetting() == me.alertPreset(preset)) {
            "$role runs ${runningAlertSetting()}, not $preset"
        }

    /** The risky chip is shown: a setting without sound runs and the chip was not dismissed. */
    fun seesRiskyChip() = check(riskyChipShown()) { "$role sees no risky chip" }

    fun seesNoRiskyChip() = check(!riskyChipShown()) { "$role sees the risky chip" }

    private fun runningAlertSetting(): AlertSettingUi =
        me.parent.value.alertSetting ?: me.settings.value.defaultAlertSetting

    private fun riskyChipShown() =
        me.alertSettingRisky(runningAlertSetting()) && !me.parent.value.riskyChipDismissed

    fun seesPeerStopped() = sees(LinkPhase.PEER_STOPPED)

    private val pauseUi
        get() = me.parent.value.pause

    fun seesPauseFor(duration: Duration) {
        val remaining = pauseUi?.let { it.untilWallMs - driver.wallMs() }
        check(remaining == duration.inWholeMilliseconds) {
            "$role sees a pause with $remaining ms left, not $duration"
        }
    }

    fun seesUndoFor(duration: Duration) {
        val left = pauseUi?.undoUntilWallMs?.let { it - driver.wallMs() }
        check(left == duration.inWholeMilliseconds) {
            "$role sees an undo of $left ms, not $duration"
        }
    }

    fun seesNoPause() = check(pauseUi == null) { "$role sees a pause: $pauseUi" }

    fun seesAppOpened() = check(appOpened) { "$role did not open the app" }

    fun seesNetworkAvailableSignals(times: Int) =
        check(driver.networkAvailableSignals(role) == times) {
            "$role got ${driver.networkAvailableSignals(role)} network-available signals, not $times"
        }

    /** A new attempt starts within [within] of the network coming back. */
    fun startsNewAttemptWithin(within: Duration) {
        var waited = 0L
        while (driver.attemptsCreated(role) <= attemptsAtRestore) {
            check(waited < within.inWholeMilliseconds) {
                "$role made no new attempt within $within"
            }
            driver.advance(POLL_MS)
            waited += POLL_MS
        }
    }

    /** No attempt of the device is left open next to the live one. */
    fun hasOneConnectionPerAttempt() =
        check(driver.liveAttempts(role) <= 1) {
            "$role has ${driver.liveAttempts(role)} open connections"
        }

    /**
     * The device tried the failing sealed write [times] often, all within [within] of the first.
     */
    fun hasTriedTheSealedWrite(times: IntRange, within: Duration) {
        val at = driver.failedSealedWriteTimesMs(role)
        check(at.size in times) { "$role tried the sealed write ${at.size} times, not $times" }
        check(at.isEmpty() || at.max() - at.min() <= within.inWholeMilliseconds) {
            "$role kept trying the sealed write for more than $within"
        }
    }

    // The feedback verbs count from the device's last start (or restart), and the chain tones from
    // the last "Keep trying", so a test reads like the owner's examples (20:00:15, 20:05:35, ...).
    private var runStartMs = 0L
    private var chainSinceMs = 0L

    internal fun beginsHere() {
        runStartMs = driver.elapsedMs()
        chainSinceMs = runStartMs
    }

    private val feedback
        get() = driver.feedback(role)

    /** The soft chain tones since the last start or "Keep trying" came at exactly [offsets]. */
    fun hasHeardSoftTonesAt(offsets: List<Duration>) = checkTones(urgent = false, offsets)

    /** The urgent tones since the last start or "Keep trying" came at exactly [offsets]. */
    fun hasHeardUrgentTonesAt(offsets: List<Duration>) = checkTones(urgent = true, offsets)

    private fun checkTones(urgent: Boolean, offsets: List<Duration>) {
        val heard =
            feedback.chainTones
                .filter { it.urgent == urgent && it.atMs >= chainSinceMs }
                .map { it.atMs - chainSinceMs }
        val wanted = offsets.map { it.inWholeMilliseconds }
        val kind = if (urgent) "urgent" else "soft"
        check(
            heard.size == wanted.size &&
                heard.zip(wanted).all { (h, w) -> kotlin.math.abs(h - w) <= TONE_TOLERANCE_MS }
        ) {
            "$role heard $kind tones at ${heard}ms after the last start or Keep trying, " +
                "expected ${wanted}ms"
        }
    }

    /** The device sounded no chain tone and no connection tone (the baby device never does). */
    fun hasHeardNothing() =
        check(feedback.chainTones.isEmpty() && feedback.chimes.isEmpty()) {
            "$role played ${feedback.chainTones.size} chain tones, ${feedback.chimes.size} chimes"
        }

    /** How many chain tones (soft and urgent) this device has sounded so far. */
    fun chainTonesHeard(): Int = feedback.chainTones.size

    /** The positive connection tone played this often since the last start. */
    fun hasHeardTheConnectedChime(times: Int) {
        val n = feedback.chimes.count { it.atMs >= runStartMs }
        check(n == times) { "$role heard the connected chime $n times, not $times" }
    }

    /** The 5-minute prompt was raised as a heads-up this often since the last start. */
    fun hasRaisedThePrompt(times: Int) {
        val n = feedback.prompts.count { it.atMs >= runStartMs }
        check(n == times) { "$role raised the prompt $n times, not $times" }
    }

    /** The monitor screen shows the prompt card ("Keep trying", "Stop monitoring"). */
    fun seesPrompt() = check(me.parent.value.connectionPrompt) { "$role sees no prompt card" }

    fun seesNoPrompt() = check(!me.parent.value.connectionPrompt) { "$role sees the prompt card" }

    /** The persistent "Not monitoring: no connection to the baby device" notification is up. */
    fun seesNotConnectedNotification() =
        check(feedback.notConnectedNotificationShown) {
            "$role shows no not-connected notification"
        }

    fun seesNoNotConnectedNotification() =
        check(!feedback.notConnectedNotificationShown) {
            "$role shows the not-connected notification"
        }

    /** The hint of the cause that the troubleshooter opens with. */
    fun seesCause(hint: CauseHint) =
        check(link.causeHint == hint) { "$role sees cause ${link.causeHint}, not $hint" }

    /** The outage clock still counts from the last start ("Keep trying" does not reset it). */
    fun seesOutageSinceStart() =
        check(link.downSinceElapsedMs == runStartMs) {
            "$role counts the outage from ${link.downSinceElapsedMs}, not from $runStartMs"
        }

    private var attemptsAtRestore = 0
    private var locked = false
    private var pendingUnlock: Runnable? = null
    private var appOpened = false

    private companion object {
        const val POLL_MS = 100L
        const val TONE_TOLERANCE_MS = 1_000L
        const val NOISE_RMS = 0.3
        const val LOUD_MS = 400L
        const val QUIET_MS = 2_100L
    }
}

/** An action a driver does not offer fails the test; it never passes silently. */
class UnsupportedActionException(val action: String) :
    IllegalStateException("unsupported action: $action")

private fun unsupported(action: String): Nothing = throw UnsupportedActionException(action)

/**
 * Layer 3: what the DSL needs from a device harness. An action it does not offer is unsupported.
 */
interface AcceptanceDriver {
    fun controller(role: Role): AppController

    fun advance(ms: Long)

    fun wallMs(): Long = unsupported("seesPauseFor")

    fun advanceUntil(what: String, timeoutMs: Long, cond: () -> Boolean)

    fun linkLostAlarms(role: Role): Int

    fun noiseAlerts(role: Role): Int = unsupported("hasNoNoiseAlert")

    fun alertStarts(role: Role): AlertStarts = unsupported("hasStartedItsAlertOnce")

    fun close() = Unit

    fun doNotDisturbAccess(granted: Boolean): Unit = unsupported("lacksDoNotDisturbAccess")

    fun removeQuietRule(): Unit = unsupported("losesQuietRule")

    fun noise(rms: Double?): Unit = unsupported("hearsNoise")

    fun networkDown(role: Role): Unit = unsupported("networkDown")

    fun networkUp(role: Role): Unit = unsupported("networkUp")

    fun networkAvailableSignals(role: Role): Int = unsupported("seesNetworkAvailableSignals")

    fun attemptsCreated(role: Role): Int =
        0 // a baseline; only the observation verbs need a real count

    fun liveAttempts(role: Role): Int = unsupported("hasOneConnectionPerAttempt")

    fun talk(role: Role, pressed: Boolean): Unit = unsupported("talks")

    fun ambientLevel(role: Role, rms: Double): Unit = unsupported("measuresAmbientLevel")

    fun kill(role: Role): Unit = unsupported("isKilled")

    fun restart(role: Role): Unit = unsupported("restarts")

    fun failSealedWrites(role: Role, fail: Boolean): Unit = unsupported("sealedWriteFails")

    fun failedSealedWriteTimesMs(role: Role): List<Long> = unsupported("hasTriedTheSealedWrite")

    /** The elapsed clock of the harness; feedback verbs read times against it. */
    fun elapsedMs(): Long = unsupported("starts")

    /** What the device's alert layer was asked to play and show. */
    fun feedback(role: Role): RecordingSink = unsupported("hasHeardSoftTonesAt")
}

/** [AcceptanceDriver] over the two-device harness. */
class TestPhonesDriver(private val phones: TestPhones) : AcceptanceDriver {
    override fun controller(role: Role) = if (role == Role.BABY) phones.baby else phones.parent

    override fun advance(ms: Long) = phones.advance(ms)

    override fun wallMs() = phones.wallMs()

    override fun advanceUntil(what: String, timeoutMs: Long, cond: () -> Boolean) {
        var waited = 0L
        while (!cond()) {
            check(waited < timeoutMs) { "not within ${timeoutMs}ms: $what" }
            phones.advance(STEP_MS)
            waited += STEP_MS
        }
    }

    override fun linkLostAlarms(role: Role): Int {
        check(role == Role.PARENT) { "only the parent raises alarms" }
        return phones.parentLinkLostAlarms
    }

    override fun noiseAlerts(role: Role): Int {
        check(role == Role.PARENT) { "only the parent raises alerts" }
        return phones.parentNoiseAlerts
    }

    override fun close() = phones.close()

    override fun doNotDisturbAccess(granted: Boolean) = phones.setBabyDoNotDisturbAccess(granted)

    override fun removeQuietRule() = phones.setBabyQuiet(false)

    override fun alertStarts(role: Role): AlertStarts {
        check(role == Role.PARENT) { "only the parent raises alerts" }
        return AlertStarts(
            screens = phones.parentFullNoiseAlerts,
            vibrations = phones.parentVibrations,
            tones = phones.parentWarningTones,
        )
    }

    override fun noise(rms: Double?) =
        if (rms == null) phones.stopNoise() else phones.injectNoise(rms)

    override fun ambientLevel(role: Role, rms: Double) = phones.setAmbientLevel(rms)

    override fun networkDown(role: Role) = phones.dropDeviceNetwork(role)

    override fun networkUp(role: Role) = phones.restoreDeviceNetwork(role)

    override fun networkAvailableSignals(role: Role) = phones.networkAvailableSignals(role)

    override fun attemptsCreated(role: Role) = phones.attemptsCreated(role)

    override fun liveAttempts(role: Role) = phones.liveAttempts(role)

    override fun kill(role: Role) = phones.killDevice(role)

    override fun failSealedWrites(role: Role, fail: Boolean) = phones.failSealedWrites(role, fail)

    override fun failedSealedWriteTimesMs(role: Role) = phones.failedSealedWriteTimesMs(role)

    override fun elapsedMs() = phones.elapsedMs()

    override fun feedback(role: Role) = phones.feedbackOf(role)

    override fun restart(role: Role) =
        if (role == Role.BABY) phones.restartBaby() else phones.restartParent()

    /** The headless version of the pasted-code journey. */
    fun pairAndConnect() {
        listOf(phones.baby to Role.BABY, phones.parent to Role.PARENT).forEach { (c, r) ->
            c.completePermissionsIntro()
            c.chooseRole(r)
        }
        phones.baby.startPairing()
        val code = checkNotNull(phones.baby.pairing.value?.codePayload) { "the baby shows no code" }
        phones.parent.submitPairingCode(code)
        advanceUntil("both sides connected", CONNECT_TIMEOUT_MS) {
            phones.baby.baby.value.link.phase == LinkPhase.CONNECTED &&
                phones.parent.parent.value.link.phase == LinkPhase.CONNECTED
        }
    }

    private companion object {
        const val STEP_MS = 500L
        const val CONNECT_TIMEOUT_MS = 30_000L
    }
}

/** What the parent's alert sequence started: display alerts, vibration starts, warning tones. */
data class AlertStarts(val screens: Int, val vibrations: Int, val tones: Int)
