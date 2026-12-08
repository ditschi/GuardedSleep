package org.guardedsleep.app.acceptance

import java.io.File
import kotlin.time.Duration.Companion.hours
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.minutes
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.fixtures.AcceptanceDevice
import org.guardedsleep.app.fixtures.AcceptanceDriver
import org.guardedsleep.app.fixtures.UnsupportedActionException
import org.guardedsleep.app.ui.model.AppController
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SilenceRequest
import org.guardedsleep.app.ui.model.StartVolumeUi
import org.junit.After
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Assert.fail
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config
import org.robolectric.shadows.ShadowLog

/** The Kotlin acceptance DSL (`dev-toolchain` "Shared acceptance vocabulary"), layer 1. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class AcceptanceTest {
    @get:Rule val tmp = TemporaryFolder()
    private lateinit var world: Acceptance

    @Before
    fun setUp() {
        // The setup checklist reads the real permission state, as in the journeys.
        org.robolectric.Shadows.shadowOf(
                androidx.test.core.app.ApplicationProvider.getApplicationContext<
                    android.app.Application
                >()
            )
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
        world = Acceptance.pairedAndConnected(tmp.newFolder("phones"))
    }

    @After fun tearDown() = world.close()

    // spec: link-supervision/short-outage
    @Test
    fun aBabyWifiDropShorterThanTheAlarmTimeRecoversWithoutAnAlarm() {
        world.baby.losesNetwork(20.seconds)
        world.parent.sees(LinkPhase.RECONNECTING)
        world.parent.hasNoAlarm()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 60.seconds)
        world.parent.seesLevel(0)
        world.parent.hasNoAlarm()
        world.parent.seesLinkRestored()
    }

    // spec: audio-monitoring/parent-sees-room-activity
    @Test
    fun theParentSeesRoomActivityWhileTheBabyHearsShortRepeatedSounds() {
        world.baby.hearsShortSounds(60.seconds)
        world.passes(HEARTBEAT_INTERVAL)
        world.parent.seesRoomActivity()
        world.parent.hasNoNoiseAlert()
    }

    // spec: audio-monitoring/noise-alert-takes-precedence
    @Test
    fun aRunningNoiseAlertAndRoomActivityAreBothInTheParentModel() {
        // The precedence itself (alert over activity) is the status model's; see MonitorTests.
        world.baby.hearsNoise()
        world.passes(30.seconds)
        world.parent.seesNoiseAlert()
        world.parent.seesRoomActivity()
    }

    private fun noiseBurst() {
        world.baby.hearsNoise()
        world.passes(10.seconds)
        world.baby.noiseStops()
    }

    // spec: parent-alerts/noise-after-the-event-ended-failure
    @Test
    fun noiseJustAfterTheEventEndedIsANewFullAlert() {
        noiseBurst()
        world.parent.hasRaisedFullNoiseAlerts(1)
        world.passes(135.seconds)
        noiseBurst()
        world.parent.hasRaisedFullNoiseAlerts(2)
    }

    // spec: parent-alerts/noise-after-the-event-ended-failure
    @Test
    fun noiseLongAfterTheEventEndedIsANewFullAlertToo() {
        noiseBurst()
        world.passes(230.seconds)
        noiseBurst()
        world.parent.hasRaisedFullNoiseAlerts(2)
    }

    // spec: audio-monitoring/baby-still-crying-when-the-link-comes-up
    @Test
    fun aBabyStillCryingWhenTheLinkComesUpMakesTheParentAlert() {
        world.parent.stops()
        world.passes(5.seconds)
        world.baby.hearsNoise()
        world.passes(3.seconds)
        world.parent.starts()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 120.seconds)
        world.passes(10.seconds)
        world.parent.seesNoiseAlert()
    }

    // spec: audio-monitoring/noise-through-an-outage
    @Test
    fun noiseThroughAnOutageGivesTheMissedEventsNoticeTheAlertAndOneSound() {
        world.baby.networkDown()
        world.passes(45.seconds)
        world.baby.hearsNoise()
        world.passes(3.seconds)
        world.baby.networkUp()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 120.seconds)
        world.passes(10.seconds)
        world.parent.seesMissedEventsNotice()
        world.parent.seesNoiseAlert()
        world.parent.hasStartedItsAlertOnce()
    }

    // spec: audio-monitoring/paused-parent
    @Test
    fun aPausedParentGetsNoAlertChannelWhenTheRoomTurnsLoud() {
        world.parent.pauses(10.minutes)
        world.baby.hearsNoise()
        world.passes(8.seconds)
        world.parent.hasStartedNoAlertChannel()
    }

    // spec: audio-monitoring/no-do-not-disturb-access-on-the-baby
    @Test
    fun aRequestToABabyWithoutAccessFailsAtTheEndOfTheWindowNotBefore() {
        world.baby.lacksDoNotDisturbAccess()
        world.parent.requestsSilence()
        world.passes(10_999.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.PENDING)
        world.passes(1.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.FAILED)
    }

    // spec: audio-monitoring/request-while-the-link-is-down
    @Test
    fun aRequestWhileTheParentNetworkIsDownFailsAtTheEndOfTheWindow() {
        world.parent.networkDown()
        world.passes(30.seconds)
        world.parent.requestsSilence()
        world.passes(10_999.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.PENDING)
        world.passes(1.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.FAILED)
        world.parent.networkUp()
    }

    // spec: audio-monitoring/request-that-is-not-accepted-still-gets-an-answer
    @Test
    fun aSecondRequestFiveSecondsAfterAnAppliedOneIsAnsweredAtOnce() {
        world.parent.requestsSilence()
        world.passes(1.seconds)
        world.parent.seesSilenceRequest(SilenceRequest.APPLIED)
        world.passes(10.seconds)
        world.parent.seesSilenceRequest(SilenceRequest.IDLE)
        world.parent.requestsSilence()
        world.passes(5.seconds)
        world.parent.requestsSilence()
        world.parent.seesSilenceRequest(SilenceRequest.PENDING)
        world.passes(1.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.APPLIED)
    }

    // spec: audio-monitoring/failed-request-answer-and-a-wait-for-the-window
    @Test
    fun anAnswerWithoutQuietModeLeavesTheRequestPendingUntilTheWindowEnds() {
        world.baby.lacksDoNotDisturbAccess()
        world.parent.requestsSilence()
        world.passes(11.seconds)
        world.parent.seesSilenceRequest(SilenceRequest.FAILED)
        world.parent.requestsSilence()
        world.passes(10_999.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.PENDING)
        world.passes(1.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.FAILED)
    }

    // spec: audio-monitoring/request-before-the-first-platform-status
    @Test
    fun aRequestBeforeTheBabyReportedAnyStatusStaysPendingUntilTheWindowEnds() {
        world.close()
        world = Acceptance.pairedWithoutBabyStatus(tmp.newFolder("phones-no-status"))
        world.parent.requestsSilence()
        world.passes(10_999.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.PENDING)
        world.passes(1.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.FAILED)
    }

    // spec: audio-monitoring/silence-lost-during-the-night
    @Test
    fun aRequestAfterTheSystemRemovedTheQuietRuleIsAppliedInTheSameTick() {
        world.baby.losesQuietRule()
        world.parent.requestsSilence()
        world.parent.seesSilenceRequest(SilenceRequest.PENDING)
        world.passes(1.milliseconds)
        world.parent.seesSilenceRequest(SilenceRequest.APPLIED)
        world.baby.seesQuietModeTurnedOnByParent()
    }

    // spec: audio-monitoring/quiet-mode-switched-on-at-the-baby-phone-itself
    @Test
    fun quietModeSwitchedOnAtTheBabyPhoneNamesNoParent() {
        world.baby.seesQuietModeTurnedOnByItself()
    }

    // spec: audio-monitoring/request-while-quiet-mode-is-already-on
    @Test
    fun aRequestWhileQuietModeIsAlreadyOnStillEndsAsApplied() {
        world.parent.requestsSilence()
        world.passes(1.seconds)
        world.parent.seesSilenceRequest(SilenceRequest.APPLIED)
        world.passes(10.seconds)
        world.parent.requestsSilence()
        world.passes(1.seconds)
        world.parent.seesSilenceRequest(SilenceRequest.APPLIED)
        world.baby.seesQuietModeTurnedOnByItself()
    }

    // spec: audio-monitoring/activity-is-no-alarm
    @Test
    fun tenMinutesOfRoomActivityRaiseNoNotificationSoundOrVibration() {
        world.baby.hearsShortSounds(10.minutes)
        world.passes(HEARTBEAT_INTERVAL)
        world.parent.seesRoomActivity()
        world.parent.hasNoNoiseAlert()
        world.parent.hasNoAlarm()
    }

    // spec: audio-monitoring/activity-ends-with-the-link
    @Test
    fun theActivityLineDisappearsWhenTheLinkIsLost() {
        world.baby.hearsShortSounds(60.seconds)
        world.passes(HEARTBEAT_INTERVAL)
        world.parent.seesRoomActivity()
        world.parent.networkDown()
        world.passes(25.seconds)
        world.parent.sees(LinkPhase.RECONNECTING)
        world.parent.seesNoRoomActivity()
    }

    // spec: link-supervision/platform-loses-the-network
    @Test
    fun aRestoredNetworkIsReportedOnceAndStartsANewAttemptAtOnce() {
        world.parent.losesNetwork(40.seconds)
        world.parent.seesNetworkAvailableSignals(1)
        world.parent.startsNewAttemptWithin(1.seconds)
        world.parent.hasOneConnectionPerAttempt()
    }

    // spec: parent-alerts/test-shows-the-start-volume
    @Test
    fun theTestAlertNamesTheStartVolume() {
        world.parent.adaptsStartVolume()
        world.parent.measuresAmbientLevel(0.08)
        world.parent.runsTestAlert()
        world.passes(5.seconds)
        world.parent.seesStartVolume(StartVolumeUi.LOUD)
    }

    // spec: parent-alerts/test-shows-capture-not-working-failure
    @Test
    fun aSilentCaptureIsNotCalledQuiet() {
        world.parent.adaptsStartVolume()
        world.parent.measuresAmbientLevel(1e-7)
        world.parent.runsTestAlert()
        world.passes(5.seconds)
        world.parent.seesStartVolume(StartVolumeUi.NOT_WORKING)
    }

    // spec: parent-alerts/test-with-the-setting-off
    @Test
    fun withTheSettingOffTheTestSaysTheVolumeIsFixed() {
        world.parent.adaptsStartVolume(on = false)
        world.parent.measuresAmbientLevel(0.08)
        world.parent.runsTestAlert()
        world.passes(5.seconds)
        world.parent.seesStartVolume(StartVolumeUi.FIXED)
    }

    // spec: parent-alerts/band-cleared-with-the-sheet
    @Test
    fun theBandIsGoneOnceTheSheetCloses() {
        world.parent.adaptsStartVolume()
        world.parent.measuresAmbientLevel(0.08)
        world.parent.runsTestAlert()
        world.passes(5.seconds)
        world.parent.seesStartVolume(StartVolumeUi.LOUD)
        world.parent.closesTestSheet()
        world.parent.seesNoStartVolume()
    }

    // spec: parent-alerts/level-never-leaves-the-device-failure
    @Test
    fun theMeasuredLevelIsInNoStoredFileAndNoNotification() {
        val level = 0.0731
        world.parent.adaptsStartVolume()
        world.parent.measuresAmbientLevel(level)
        world.parent.runsTestAlert()
        world.passes(5.seconds)
        world.parent.seesStartVolume(StartVolumeUi.LOUD)
        val needles =
            listOf(
                    level.toString().toByteArray(),
                    "7.31".toByteArray(),
                    java.nio.ByteBuffer.allocate(8).putDouble(level).array(),
                    java.nio.ByteBuffer.allocate(8)
                        .order(java.nio.ByteOrder.LITTLE_ENDIAN)
                        .putDouble(level)
                        .array(),
                    java.nio.ByteBuffer.allocate(4).putFloat(level.toFloat()).array(),
                )
                .map { String(it, Charsets.ISO_8859_1) }
        val stored =
            File(tmp.root, "phones")
                .walkTopDown()
                .filter { it.isFile }
                .map {
                    it.path to String(it.readBytes(), Charsets.ISO_8859_1)
                }
        val app =
            androidx.test.core.app.ApplicationProvider.getApplicationContext<
                android.app.Application
            >()
        val posted =
            org.robolectric.Shadows.shadowOf(
                    app.getSystemService(android.app.NotificationManager::class.java)
                )
                .allNotifications
                .map { n ->
                    "notification" to n.extras.keySet().joinToString { k -> "${n.extras.get(k)}" }
                }
        val leaks =
            (stored + posted).filter { (_, text) -> needles.any { it in text } }.map { it.first }
        assertTrue("the level is held in: ${leaks.toList()}", leaks.toList().isEmpty())
    }

    /** The baby device is gone for good (never restarted), the parent's run starts afresh. */
    private fun parentResumesAfterTheProcessDied() {
        world.parent.isKilled()
        world.baby.isKilled()
        world.parent.restarts()
        world.passes(200.seconds)
    }

    // spec: link-supervision/app-killed-in-the-night-failure-guard
    @Test
    fun aResumedRunAfterAKilledProcessEscalatesFullyWhenTheBabyIsUnreachable() {
        world.passes(1.hours)
        parentResumesAfterTheProcessDied()
        world.parent.seesLevel(3)
        world.parent.hasLinkLostAlarm()
    }

    // spec: link-supervision/killed-right-after-connecting-failure-guard
    @Test
    fun aProcessKilledOneSecondAfterConnectedResumesAndEscalatesFully() {
        world.passes(1.seconds)
        parentResumesAfterTheProcessDied()
        world.parent.seesLevel(3)
        world.parent.hasLinkLostAlarm()
    }

    // spec: link-supervision/new-evening-new-quiet-phase
    @Test
    fun aNewStartAfterStopIsQuietUntilItsFirstConnection() {
        world.parent.stops()
        world.passes(1.minutes)
        world.baby.isKilled()
        world.parent.starts()
        world.passes(200.seconds)
        world.parent.seesLevel(1)
        world.parent.hasNoAlarm()
    }

    // spec: link-supervision/killed-right-after-connecting-failure-guard
    @Test
    fun aFailingSealedWriteIsRetriedBrieflyLoggedOnceAndConnectedStillShows() {
        world.parent.stops()
        world.passes(1.minutes)
        ShadowLog.clear()
        world.parent.sealedWriteFails()
        world.parent.starts()
        world.parent.eventuallySees(LinkPhase.CONNECTED, within = 60.seconds)
        world.passes(15.seconds)
        world.parent.hasTriedTheSealedWrite(1..3, within = 10.seconds)
        val lines =
            ShadowLog.getLogs().map { it.msg.orEmpty() }.filter { it.startsWith(PERSIST_FAILED) }
        // One line, fixed text: no pairing, device or error detail goes into it.
        assertEquals(lines.toString(), 1, lines.size)
        assertTrue(lines.single(), Regex("$PERSIST_FAILED t=\\d+").matches(lines.single()))
        world.parent.sees(LinkPhase.CONNECTED)
    }

    // spec: dev-toolchain/new-dsl-action
    @Test
    fun everyPublicDslActionIsDefinedInTheGlossary() {
        // One file per capability under openspec/glossary/, so parallel changes do not collide.
        val glossary =
            File(repoRoot(), "openspec/glossary")
                .listFiles { f -> f.extension == "md" }
                .orEmpty()
                .joinToString("\n") {
                    it.readText()
                }
        val terms = Regex("`([A-Za-z]+)`").findAll(glossary).map { it.groupValues[1] }.toSet()
        val verbs =
            // The device's public methods include the verbs of every per-capability interface.
            (Acceptance::class.java.declaredMethods.toList() +
                    AcceptanceDevice::class.java.methods.filter {
                        it.declaringClass != Any::class.java
                    })
                .filter { java.lang.reflect.Modifier.isPublic(it.modifiers) && !it.isSynthetic }
                .map { it.name.substringBefore('-') } // Duration parameters mangle the name
                .filter { '$' !in it && !it.startsWith("get") && !it.startsWith("set") }
                .toSet()
        val undefined = verbs - terms
        assertTrue(
            "DSL actions missing from openspec/glossary/*.md: $undefined",
            undefined.isEmpty(),
        )
    }

    // spec: dev-toolchain/unsupported-action
    @Test
    fun anActionTheDriverDoesNotSupportFailsAsUnsupported() {
        val bare = Acceptance.over(NoActionsDriver)
        try {
            bare.baby.networkDown()
            fail("the unsupported action passed")
        } catch (e: UnsupportedActionException) {
            assertTrue(e.message.orEmpty(), "unsupported action" in e.message.orEmpty())
            assertEquals("networkDown", e.action)
        }
    }

    private object NoActionsDriver : AcceptanceDriver {
        override fun controller(role: Role): AppController = error("no controller")

        override fun advance(ms: Long) = Unit

        override fun advanceUntil(what: String, timeoutMs: Long, cond: () -> Boolean) = Unit

        override fun linkLostAlarms(role: Role) = 0
    }

    private companion object {
        /** The baby heartbeat interval; activity reaches the parent within one. */
        val HEARTBEAT_INTERVAL = 10.seconds

        /** The log event a failed write of the connected flag leaves (a fixed name, no fields). */
        const val PERSIST_FAILED = "persist_connected_failed"
    }

    private fun repoRoot(): File {
        var d: File? = File("").absoluteFile
        while (d != null && !File(d, "openspec/config.yaml").exists()) d = d.parentFile
        return checkNotNull(d) { "repo root not found" }
    }

    // spec: alert-outputs/webhook-times-out-during-an-alert
    @Test
    fun aWebhookThatDoesNotAnswerNeverDelaysTheAlertAndIsGivenUpAfterThreeTries() {
        world.parent.turnsOnWebhook("http://192.168.1.20:8123/api/webhook/gs")
        world.parent.webhookDoesNotAnswer()
        world.baby.hearsNoise()
        world.passes(30.seconds)
        world.parent.seesNoiseAlert()
        world.parent.seesWebhookTriesAfter(listOf(0.seconds, 5.seconds, 15.seconds))
    }

    // spec: alert-outputs/broker-unreachable-all-night
    @Test
    fun aBrokerThatIsUnreachableAllNightNeverDelaysTheAlertAndIsTriedDuringIt() {
        world.parent.turnsOnMqtt("192.168.1.20")
        world.parent.mqttBrokerDoesNotAnswer()
        world.passes(61.seconds) // the reconnect limit of D4 has run out
        world.baby.hearsNoise()
        world.passes(30.seconds)
        world.parent.seesNoiseAlert()
        world.parent.hasStartedItsAlertOnce()
        world.parent.triesMqttDuringTheAlert()
    }

    // spec: alert-outputs/first-failed-alert-event-shows-the-time
    // spec: parent-alerts/failed-output-appears-in-the-readiness-list
    @Test
    fun aFailedAlertEventShowsItsTimeAndTheLowestReadinessHintWithoutExtraAlertChannels() {
        world.parent.turnsOnWebhook("http://192.168.1.20:8123/api/webhook/gs")
        world.parent.webhookDoesNotAnswer()
        world.baby.hearsNoise()
        world.parent.seesNoAlertChannelStartWhenTheDeliveryFails()
        world.parent.seesNoiseAlert()
        world.parent.seesLastDeliveryFailedAtTheThirdTry()
        world.parent.seesFailedOutputAsLowestReadinessHint()
        world.parent.hasStartedItsAlertOnce()
    }

    // spec: alert-outputs/first-failed-alert-event-shows-the-time
    // spec: parent-alerts/failed-output-appears-in-the-readiness-list
    @Test
    fun aLaterDeliveredTestEventClearsTheFailedDeliveryHint() {
        world.parent.turnsOnWebhook("http://192.168.1.20:8123/api/webhook/gs")
        world.parent.webhookDoesNotAnswer()
        world.baby.hearsNoise()
        world.passes(30.seconds)
        world.parent.seesLastDeliveryFailedAtTheThirdTry()
        world.parent.webhookAnswersAgain()
        world.parent.sendsTestEvent()
        world.parent.seesNoFailedDelivery()
    }

    // spec: alert-outputs/first-failed-alert-event-shows-the-time
    @Test
    fun aFailingTestEventDoesNotSetTheFailedDeliveryHint() {
        world.parent.turnsOnWebhook("http://192.168.1.20:8123/api/webhook/gs")
        world.parent.webhookDoesNotAnswer()
        world.parent.sendsTestEvent()
        world.parent.seesNoFailedDelivery()
    }

    // spec: alert-outputs/first-failed-alert-event-shows-the-time
    @Test
    fun aLaterDeliveredAlertEventClearsTheFailedDeliveryHint() {
        world.parent.turnsOnWebhook("http://192.168.1.20:8123/api/webhook/gs")
        world.parent.webhookDoesNotAnswer()
        world.baby.hearsNoise()
        world.passes(30.seconds)
        world.parent.seesLastDeliveryFailedAtTheThirdTry()
        world.parent.webhookAnswersAgain()
        world.baby.noiseStops()
        world.passes(60.seconds)
        world.parent.seesNoFailedDelivery()
    }
}
