package org.guardedsleep.app.fixtures

import java.io.File
import kotlin.time.Duration
import org.guardedsleep.app.devsound.DevSoundHook
import org.guardedsleep.app.outputs.MqttConfig
import org.guardedsleep.app.outputs.MqttEndpoint
import org.guardedsleep.app.outputs.OutputDestination
import org.guardedsleep.app.outputs.SendOutcome
import org.guardedsleep.app.pairing.PairingId
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.ConnectionCap
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.RoleCaps

/**
 * Layer 2 of the acceptance tests (`dev-toolchain` "Acceptance tests at agreed seams"): domain
 * verbs and observations over a driver. Every public verb is a term of `openspec/glossary.md`; the
 * vocabulary test checks that. Contract types only, never a UniFFI type.
 */
class Acceptance private constructor(private val driver: AcceptanceDriver) {
    val baby = AcceptanceDevice(driver, Role.BABY)
    val parent = AcceptanceDevice(driver, Role.PARENT)

    /**
     * Every parent phone, in pairing order; [parent] is the first. Each is its own device over its
     * own view of the same harness (`baby-hub-five-parents`).
     */
    val parents: List<AcceptanceDevice> =
        listOf(parent) +
            (driver as? TestPhonesDriver)
                ?.let { d ->
                    List(d.otherParentCount) { i ->
                        AcceptanceDevice(TestPhonesDriver(d.phones, i + 1), Role.PARENT)
                    }
                }
                .orEmpty()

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

        /**
         * As [pairedAndConnected], but the baby has not pinned the parent device (a pairing from
         * before pinning): the parent's core says it may not change the gate.
         */
        fun pairedWithAnUnpinnedParent(dir: File): Acceptance {
            val phones = TestPhones.create(dir)
            val driver = TestPhonesDriver(phones)
            driver.pairAndConnect()
            return Acceptance(driver).also {
                it.baby.beginsHere()
                it.parent.beginsHere()
                phones.tellParentGateControl(false)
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

        /** Both devices were just installed: no role chosen, nothing saved (`device-setup`). */
        fun freshInstall(dir: File): Acceptance =
            Acceptance(TestPhonesDriver(TestPhones.create(dir)))

        /**
         * Both devices have their role chosen but are not paired with each other; each already
         * holds the given number of saved pairings with other devices.
         */
        fun withSavedConnections(
            dir: File,
            babySaved: Int,
            parentSaved: Int,
            pinned: Boolean = false,
        ): Acceptance {
            val phones = TestPhones.create(dir)
            phones.seedSavedPairings(Role.BABY, babySaved, pinned = pinned)
            phones.seedSavedPairings(Role.PARENT, parentSaved)
            val driver = TestPhonesDriver(phones)
            driver.chooseRoles()
            return Acceptance(driver)
        }

        /**
         * [device] is a device given away: its role is chosen and it holds [parentDevices] saved
         * parent devices and [babyDevices] saved baby devices (both roles in one storage). The
         * other phone is idle.
         */
        fun withSavedConnectionsOfBothRoles(
            dir: File,
            device: Role,
            parentDevices: Int,
            babyDevices: Int,
        ): Acceptance {
            val phones = TestPhones.create(dir)
            // The slots of the baby role hold parent devices, those of the parent role baby
            // devices.
            phones.seedSavedPairings(Role.BABY, parentDevices, onDeviceOf = device)
            phones.seedSavedPairings(Role.PARENT, babyDevices, onDeviceOf = device)
            val driver = TestPhonesDriver(phones)
            driver.chooseRoles()
            return Acceptance(driver)
        }

        /**
         * The baby device holds [otherParents] saved parent pairings with made-up devices, then
         * pairs with the parent phone as one more; both monitor, the link verified.
         */
        fun babyWithSavedParentsAndConnected(dir: File, otherParents: Int): Acceptance {
            val phones = TestPhones.create(dir)
            phones.seedSavedPairings(Role.BABY, otherParents)
            val driver = TestPhonesDriver(phones)
            driver.pairAndConnect()
            return Acceptance(driver).also {
                it.baby.beginsHere()
                it.parent.beginsHere()
            }
        }

        /**
         * One baby phone paired with [count] parent phones (under a raised cap) and holding
         * [alsoSaved] more saved parent pairings with made-up devices; nobody is connected yet.
         * Parent phones are [Acceptance.parents], in pairing order.
         */
        fun withSeveralParents(dir: File, count: Int, alsoSaved: Int = 0): Acceptance {
            val phones =
                TestPhones.create(
                    dir,
                    parentCount = count,
                    caps = RoleCaps(RolePairings.CAPS.parent, ConnectionCap(count + alsoSaved)),
                )
            phones.seedSavedPairings(Role.BABY, alsoSaved)
            val driver = TestPhonesDriver(phones)
            driver.pairAndConnectAll()
            return Acceptance(driver).also { a ->
                a.baby.beginsHere()
                a.parents.forEach { it.beginsHere() }
            }
        }

        /** The DSL over any driver (a driver test double, or a future runner). */
        fun over(driver: AcceptanceDriver) = Acceptance(driver)
    }
}

/**
 * What the per-capability verb interfaces (`Acceptance<Capability>.kt`) need from a device. The
 * members are public only because Kotlin interface members cannot be internal: tests use the verbs,
 * never these (the glossary test skips this interface).
 */
interface DeviceContext {
    val driver: AcceptanceDriver
    val role: Role

    val me: AppController
        get() = driver.controller(role)

    /** What the last "forget all" answered; null before the user asked. */
    var forgetAllResult: Boolean?

    /** The screen-reader arming of "staying" on this device (`parent-alerts`). */
    val stayArming: org.guardedsleep.app.ui.model.StayArming

    val link
        get() = if (role == Role.BABY) me.baby.value.link else me.parent.value.link

    val feedback
        get() = driver.feedback(role)

    // The feedback verbs count from the device's last start (or restart), and the chain tones from
    // the last "Keep trying", so a test reads like the owner's examples (20:00:15, 20:05:35, ...).
    var runStartMs: Long
    var chainSinceMs: Long
    var attemptsAtRestore: Int
    var locked: Boolean
    var pendingUnlock: Runnable?
    var appOpened: Boolean
}

internal const val POLL_MS = 100L
internal const val TONE_TOLERANCE_MS = 1_000L
internal const val NOISE_RMS = 0.3
internal const val LOUD_MS = 400L
internal const val QUIET_MS = 2_100L

/**
 * One device (baby or parent) as the acceptance tests talk about it. Its verbs live in one
 * interface per capability, each in its own file, so parallel changes do not collide.
 */
class AcceptanceDevice
internal constructor(override val driver: AcceptanceDriver, override val role: Role) :
    DeviceContext,
    LinkSupervisionVerbs,
    ConnectionStatusVerbs,
    ParentAlertsVerbs,
    AudioMonitoringVerbs,
    AlertOutputsVerbs,
    PairingVerbs,
    LockScreenVerbs,
    ParentManagerVerbs,
    ParentInviteVerbs {
    override val stayArming = org.guardedsleep.app.ui.model.StayArming()
    override var runStartMs = 0L
    override var chainSinceMs = 0L
    override var attemptsAtRestore = 0
    override var locked = false
    override var pendingUnlock: Runnable? = null
    override var appOpened = false
    override var forgetAllResult: Boolean? = null

    internal fun beginsHere() {
        runStartMs = driver.elapsedMs()
        chainSinceMs = runStartMs
    }

    fun starts() {
        me.startMonitoring()
        beginsHere()
    }

    fun stops() = me.stopMonitoring()

    fun isKilled() = driver.kill(role)

    fun restarts() {
        driver.restart(role)
        beginsHere()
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

    fun wallMs(): Long = unsupported("seesQuietUntil")

    fun advanceUntil(what: String, timeoutMs: Long, cond: () -> Boolean)

    fun linkLostAlarms(role: Role): Int

    fun noiseAlerts(role: Role): Int = unsupported("hasNoNoiseAlert")

    fun alertStarts(role: Role): AlertStarts = unsupported("hasStartedItsAlertOnce")

    fun close() = Unit

    fun doNotDisturbAccess(granted: Boolean): Unit = unsupported("lacksDoNotDisturbAccess")

    fun removeQuietRule(): Unit = unsupported("losesQuietRule")

    /** The baby phone's quiet-mode rule is on or off (as if the baby had switched it). */
    fun quietRule(on: Boolean): Unit = unsupported("hasQuietModeOn")

    fun quietRuleOn(): Boolean = unsupported("seesQuietModeRestored")

    fun noise(rms: Double?): Unit = unsupported("hearsNoise")

    fun networkDown(role: Role): Unit = unsupported("networkDown")

    fun networkUp(role: Role): Unit = unsupported("networkUp")

    fun networkAvailableSignals(role: Role): Int = unsupported("seesNetworkAvailableSignals")

    fun attemptsCreated(role: Role): Int =
        0 // a baseline; only the observation verbs need a real count

    fun liveAttempts(role: Role): Int = unsupported("hasOneConnectionPerAttempt")

    fun talk(role: Role, pressed: Boolean): Unit = unsupported("talks")

    fun keyguardLocked(role: Role, locked: Boolean): Unit = unsupported("locksThePhone")

    fun monitorOverKeyguard(role: Role, shown: Boolean): Unit =
        unsupported("showsMonitorOverKeyguard")

    fun ambientLevel(role: Role, rms: Double): Unit = unsupported("measuresAmbientLevel")

    fun kill(role: Role): Unit = unsupported("isKilled")

    fun restart(role: Role): Unit = unsupported("restarts")

    fun turnOnWebhook(url: String): Unit = unsupported("turnsOnWebhook")

    fun webhookAnswers(outcome: SendOutcome): Unit = unsupported("webhookDoesNotAnswer")

    fun webhookTries(): List<SendTry> = unsupported("seesWebhookTriesAfter")

    fun webhookDelivers(): Unit = unsupported("webhookAnswersAgain")

    fun sendTestEvent(): Unit = unsupported("sendsTestEvent")

    fun turnOnMqtt(host: String, port: Int): Unit = unsupported("turnsOnMqtt")

    fun mqttBrokerDown(): Unit = unsupported("mqttBrokerDoesNotAnswer")

    fun mqttTries(): List<MqttTry> = unsupported("triesMqttDuringTheAlert")

    fun failSealedWrites(role: Role, fail: Boolean): Unit = unsupported("sealedWriteFails")

    fun failedSealedWriteTimesMs(role: Role): List<Long> = unsupported("hasTriedTheSealedWrite")

    /** The last used day (epoch day) the device's saved pairing holds, null while none. */
    fun lastUsedDay(role: Role): Int? = unsupported("recordsTodayAsLastUsed")

    /** Breaks the device's pairing storage as [damage] says. */
    fun damageStorage(role: Role, damage: StorageDamage): Unit =
        unsupported("hasALegacyPairingFile")

    /**
     * The pairing record files (and `.tmp` siblings, and the legacy file) in the device's storage.
     */
    fun pairingFiles(role: Role): List<String> = unsupported("seesPairingFiles")

    /** Every Keystore key the device used for a pairing is deleted. */
    fun allKeysDeleted(role: Role): Boolean = unsupported("seesAllKeysDeleted")

    /** The PSK and pin of each saved pairing of the device (secret: never printed). */
    fun savedSecrets(role: Role): List<SavedSecret> = unsupported("seesSavedPairingsKept")

    /** How many sealed pairing records the device's storage holds. */
    fun storedPairings(role: Role): Int = unsupported("hasStoredPairings")

    fun crashAfterForgetMarker(role: Role): Unit = unsupported("diesAfterTheForgetMarker")

    fun pendingForgetMarkers(role: Role): Set<PairingId> = unsupported("hasAForgetMarker")

    fun replaceSlotWithNewPairing(role: Role, id: ConnectionId): Unit =
        unsupported("getsANewPairingInTheSlotOf")

    /** The slot numbers (1 first) of the device's pairings whose Keystore key was deleted. */
    fun deletedKeySlots(role: Role): Set<Int> = unsupported("seesKeyDeletedAt")

    /** The elapsed clock of the harness; feedback verbs read times against it. */
    fun elapsedMs(): Long = unsupported("starts")

    /** What the device's alert layer was asked to play and show. */
    fun feedback(role: Role): RecordingSink = unsupported("hasHeardSoftTonesAt")
}

/** [AcceptanceDriver] over the two-device harness. */
class TestPhonesDriver(internal val phones: TestPhones, private val parentIndex: Int = 0) :
    AcceptanceDriver {
    /** How many parent phones the harness has besides the first (for [Acceptance.parents]). */
    internal val otherParentCount: Int
        get() = phones.parents.size - 1

    override fun controller(role: Role) =
        if (role == Role.BABY) phones.baby else phones.parents[parentIndex]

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
        return phones.linkLostAlarmsOf(parentIndex)
    }

    override fun noiseAlerts(role: Role): Int {
        check(role == Role.PARENT) { "only the parent raises alerts" }
        return phones.parentNoiseAlerts
    }

    override fun close() = phones.close()

    override fun doNotDisturbAccess(granted: Boolean) = phones.setBabyDoNotDisturbAccess(granted)

    override fun removeQuietRule() = phones.setBabyQuiet(false)

    override fun quietRule(on: Boolean) = phones.setBabyQuiet(on)

    override fun quietRuleOn() = phones.babyQuietOn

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

    override fun talk(role: Role, pressed: Boolean) = controller(role).setTalk(pressed)

    override fun keyguardLocked(role: Role, locked: Boolean) =
        phones.setKeyguardLocked(role, locked)

    override fun monitorOverKeyguard(role: Role, shown: Boolean) =
        phones.setMonitorOverKeyguard(role, shown)

    override fun networkDown(role: Role) = phones.dropDeviceNetwork(role)

    override fun networkUp(role: Role) = phones.restoreDeviceNetwork(role)

    override fun networkAvailableSignals(role: Role) = phones.networkAvailableSignals(role)

    override fun attemptsCreated(role: Role) = phones.attemptsCreated(role)

    override fun liveAttempts(role: Role) = phones.liveAttempts(role)

    override fun kill(role: Role) = phones.killDevice(role, parentIndex)

    override fun failSealedWrites(role: Role, fail: Boolean) = phones.failSealedWrites(role, fail)

    override fun failedSealedWriteTimesMs(role: Role) = phones.failedSealedWriteTimesMs(role)

    override fun lastUsedDay(role: Role) = phones.lastUsedDayOf(role)

    override fun storedPairings(role: Role) = phones.storedPairingsOf(role)

    override fun crashAfterForgetMarker(role: Role) = phones.crashAfterForgetMarker(role)

    override fun pendingForgetMarkers(role: Role) = phones.pendingForgetMarkers(role)

    override fun replaceSlotWithNewPairing(role: Role, id: ConnectionId) =
        phones.replaceSlotWithNewPairing(role, id)

    override fun savedSecrets(role: Role) = phones.savedSecretsOf(role)

    override fun damageStorage(role: Role, damage: StorageDamage) =
        phones.damageStorage(role, damage)

    override fun pairingFiles(role: Role) = phones.pairingFiles(role)

    override fun allKeysDeleted(role: Role) = phones.allKeysDeleted(role)

    override fun deletedKeySlots(role: Role) = phones.deletedKeySlotsOf(role)

    override fun elapsedMs() = phones.elapsedMs()

    override fun feedback(role: Role) = phones.feedbackOf(role, parentIndex)

    override fun restart(role: Role) =
        if (role == Role.BABY) phones.restartBaby() else phones.restartParent(parentIndex)

    override fun turnOnWebhook(url: String) = phones.parentOutputs.configure(OutputDestination(url))

    override fun webhookAnswers(outcome: SendOutcome) {
        phones.outputSender.outcome = outcome
    }

    override fun webhookTries() = phones.outputSender.tries

    override fun webhookDelivers() {
        phones.outputSender.outcome = SendOutcome.Delivered
    }

    override fun sendTestEvent() {
        phones.parentOutputs.sendTest()
    }

    override fun turnOnMqtt(host: String, port: Int) {
        phones.parentMqttOutput.configure(
            MqttConfig(
                MqttEndpoint(host, port, tls = false),
                "user",
                "secret",
                installId = "a".repeat(26),
            )
        )
    }

    override fun mqttBrokerDown() {
        phones.mqttTransport.down = true
    }

    override fun mqttTries() = phones.mqttTransport.attempts

    /** The headless version of the pasted-code journey. */
    fun pairAndConnect() {
        chooseRoles()
        phones.baby.startPairing()
        val code = checkNotNull(phones.baby.pairing.value?.codePayload) { "the baby shows no code" }
        phones.parent.submitPairingCode(code)
        advanceUntil("both sides connected", CONNECT_TIMEOUT_MS) {
            phones.baby.baby.value.link.phase == LinkPhase.CONNECTED &&
                phones.parent.parent.value.link.phase == LinkPhase.CONNECTED
        }
    }

    /**
     * As [pairAndConnect] for every parent phone, one after the other, without waiting for a
     * connection: each new invite ended the baby's session, and the baby serves only two parents at
     * once, so what is connected afterwards is the test's story.
     */
    fun pairAndConnectAll() {
        chooseRoles()
        phones.parents.drop(1).forEach {
            it.completePermissionsIntro()
            it.chooseRole(Role.PARENT)
        }
        phones.parents.forEach { parent ->
            phones.baby.startPairing()
            val code =
                checkNotNull(phones.baby.pairing.value?.codePayload) { "the baby shows no code" }
            parent.submitPairingCode(code)
            phones.advance(PAIRING_WINDOW_MS)
        }
    }

    /** Both phones leave the first-start screens as their role. */
    fun chooseRoles() {
        listOf(phones.baby to Role.BABY, phones.parent to Role.PARENT).forEach { (c, r) ->
            c.completePermissionsIntro()
            c.chooseRole(r)
        }
    }

    private companion object {
        const val STEP_MS = 500L
        const val CONNECT_TIMEOUT_MS = 30_000L
        const val PAIRING_WINDOW_MS = 30_000L
    }
}

/** What the parent's alert sequence started: display alerts, vibration starts, warning tones. */
data class AlertStarts(val screens: Int, val vibrations: Int, val tones: Int)

/** What went wrong in a device's pairing storage over the years (acceptance setup only). */
enum class StorageDamage {
    /** The oldest layout's single `pairing.bin` was never cleaned up. */
    LEGACY_FILE,

    /** A `.tmp` file lies next to every record, from a write that was cut off. */
    TEMP_SIBLINGS,

    /** The second parent device's record cannot be read now (the Keystore is busy). */
    UNREADABLE_PARENT_DEVICE,

    /** The third baby device's file cannot be deleted. */
    UNDELETABLE_BABY_DEVICE,
}

/** The PSK and the pinned parent secret of one saved pairing; [toString] never shows them. */
data class SavedSecret(val pskB64url: String, val pinB64url: String?) {
    override fun toString(): String = "SavedSecret(<redacted>)"
}
