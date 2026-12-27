package org.guardedsleep.app.fixtures

import kotlin.time.Duration
import kotlin.time.Duration.Companion.milliseconds
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.ui.model.CauseHint
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.OtherParentUi
import org.guardedsleep.app.ui.model.ParentChipUi
import org.guardedsleep.app.ui.model.ParentDevicesUi
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable

/**
 * Acceptance verbs of the `connection-status` capability (Chain tones, the 5-minute prompt,
 * notification and cause hint). Adding a verb for this capability touches this file and
 * `openspec/glossary/connection-status.md` only.
 */
interface ConnectionStatusVerbs : DeviceContext {
    /** The monitor is in its level 1 warning stage: the link is not up and escalation is 1. */
    fun seesTheWarningStage() {
        check(link.level == 1 && link.phase in OUTAGE_PHASES) {
            "$role sees ${link.phase} at level ${link.level}, not the level 1 stage"
        }
    }

    /** The outage the monitor counts has lasted [expected], within [OUTAGE_TOLERANCE]. */
    fun seesTheOutageFor(expected: Duration) {
        val start = link.downSinceElapsedMs ?: link.lastAliveElapsedMs
        checkNotNull(start) { "$role counts no outage" }
        val shown = (driver.elapsedMs() - start).milliseconds
        check((shown - expected).absoluteValue <= OUTAGE_TOLERANCE) {
            "$role counts an outage of $shown, not $expected"
        }
    }

    /** Listen and Talk are off: the link is down and Talk says it is not connected. */
    fun cannotListenOrTalk() {
        check(link.phase != LinkPhase.CONNECTED) { "$role can listen" }
        val talk = me.parent.value.talk
        check(talk == TalkUi.Unavailable(TalkUnavailable.NOT_CONNECTED)) {
            "$role sees talk $talk, not unavailable because not connected"
        }
    }

    /** Parent: a Quiet is running. */
    fun seesQuietRunning() {
        val until = me.parent.value.pause?.untilWallMs
        check(until != null && until > driver.wallMs()) { "$role runs no Quiet" }
    }

    /**
     * Parent: taps "Stop monitoring" on the open prompt. The card button and the notification
     * action both call this one controller entry, with no confirmation in between.
     */
    fun tapsStopOnThePrompt() {
        seesPrompt()
        me.stopMonitoring()
    }

    /** Parent: taps "Keep trying" on the prompt; the tone chain counts from now on. */
    fun keepsTrying() {
        me.keepTrying()
        chainSinceMs = driver.elapsedMs()
    }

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

    /** Baby: the kiosk's parent chip says [chip] (green, grey or orange). */
    fun seesParentChip(chip: ParentChipUi) {
        val shown = me.baby.value.parentChip
        check(shown == chip) { "$role sees the parent chip $shown, not $chip" }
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

    /** The "places full" notice is up: two other parent devices are using the baby device. */
    fun seesPlacesFullNotice() =
        check(me.parent.value.placesFull) { "$role sees no places-full notice" }

    /** The notice shows within [within] of the start (the attempt, the refusal and the stop). */
    fun eventuallySeesPlacesFullNotice(within: Duration = 60.seconds) =
        driver.advanceUntil("$role sees the places-full notice", within.inWholeMilliseconds) {
            me.parent.value.placesFull
        }

    fun seesNoPlacesFullNotice() =
        check(!me.parent.value.placesFull) { "$role sees the places-full notice" }

    /** Parent: OK on the notice. */
    fun acknowledgesPlacesFull() = me.acknowledgePlacesFull()

    /** The one soft "places full" notification is up (kept until OK, no connection name). */
    fun seesPlacesFullNotification() =
        check(feedback.placesFullNotificationShown) { "$role shows no places-full notification" }

    fun seesNoPlacesFullNotification() =
        check(!feedback.placesFullNotificationShown) { "$role shows the places-full notification" }

    /** The device is monitoring: the monitoring screen would show. */
    fun isMonitoring() = check(me.app.value.monitoring) { "$role is not monitoring" }

    fun isNotMonitoring() = check(!me.app.value.monitoring) { "$role is monitoring" }

    /** The alarm's cause line says the places are taken, without a connection name. */
    fun seesPlacesTakenCause() = check(link.placesTaken) { "$role sees no places-taken cause line" }

    /**
     * Baby touch-wake: the screen says "[connected] of 2 parent devices connected"; the 2 is the
     * number of places, never the number of saved parent devices.
     */
    fun seesParentDevicesConnected(connected: Int) {
        val shown = me.baby.value.parentDevices
        check(shown == ParentDevicesUi(connected, PARENT_PLACES)) {
            "$role says $shown, not $connected of $PARENT_PLACES parent devices connected"
        }
    }

    /** Baby touch-wake: the unauthenticated screen names no parent device. */
    fun seesNoParentNamesOnTouchWake() =
        check(me.baby.value.parentName.isNullOrEmpty()) { "$role shows a parent device name" }

    /** Baby: the connection list marks exactly the connections called [names] as connected. */
    fun seesConnectedMarkedOn(vararg names: String) {
        val marked = me.app.value.connections.filter { it.connected }.map { it.name }
        check(marked.toSet() == names.toSet()) {
            "$role marks $marked connected, not ${names.toList()}"
        }
    }

    /** Parent: the quiet line says whether another parent device is connected. */
    fun seesOtherParentLine(line: OtherParentUi) =
        check(me.parent.value.otherParent == line) {
            "$role shows the other-parent line ${me.parent.value.otherParent}, not $line"
        }

    /** Parent: no other-parent line shows. */
    fun seesNoOtherParentLine() =
        check(me.parent.value.otherParent == null) {
            "$role shows the other-parent line ${me.parent.value.otherParent}"
        }

    /** Time passes; the device shows "Connected" at every moment of it. */
    fun staysConnectedFor(duration: Duration) {
        var left = duration.inWholeMilliseconds
        while (left > 0) {
            val step = minOf(left, CONNECTED_STEP_MS)
            driver.advance(step)
            left -= step
            check(link.phase == LinkPhase.CONNECTED) { "$role showed ${link.phase}" }
        }
    }

    private companion object {
        const val PARENT_PLACES = 2
        const val CONNECTED_STEP_MS = 5_000L
    }
}

private val OUTAGE_PHASES = setOf(LinkPhase.CONNECTING, LinkPhase.RECONNECTING)

/** The loss is noticed at the next heartbeat, so the counted outage may start a little late. */
private val OUTAGE_TOLERANCE = 6.seconds
