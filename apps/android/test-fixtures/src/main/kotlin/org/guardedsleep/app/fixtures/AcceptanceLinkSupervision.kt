package org.guardedsleep.app.fixtures

import kotlin.time.Duration
import kotlin.time.Duration.Companion.seconds
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.ParentDeviceStatus

/**
 * Acceptance verbs of the `link-supervision` capability (Link phase, escalation, alarms, network
 * and attempt verbs). Adding a verb for this capability touches this file and
 * `openspec/glossary/link-supervision.md` only.
 */
interface LinkSupervisionVerbs : DeviceContext {
    fun acknowledgesAlarm() = me.acknowledgeAlarm()

    /** A connected parent, or the unlocked baby device, opens the places for a rejoin window. */
    fun letsAnotherParentJoin() = me.letAnotherParentJoin()

    /**
     * The baby unit's Parent devices list shows [status] for the parent device at [place] (1 is the
     * first paired).
     */
    fun seesParentDevice(place: Int, status: ParentDeviceStatus?) {
        val row = parentRow(place)
        check(row.status == status) { "$role lists place $place as ${row.status}, not $status" }
    }

    /** The list offers "Allow" on the parent device at [place] (only a released row does). */
    fun offersAllowOn(place: Int) =
        check(parentRow(place).status?.offersAllow == true) {
            "$role offers no Allow on place $place (${parentRow(place).status})"
        }

    /** The list offers no "Allow" on the parent device at [place]. */
    fun offersNoAllowOn(place: Int) =
        check(parentRow(place).status?.offersAllow != true) { "$role offers Allow on place $place" }

    /** The unlocked baby unit taps "Allow" on the row at [place]. */
    fun allowsParentDevice(place: Int) {
        offersAllowOn(place)
        me.letAnotherParentJoin()
        driver.advance(1_000) // the runner thread handles the tap
    }

    /** The list shows no status line on any row (the baby unit is not monitoring). */
    fun seesNoParentDeviceStatus() =
        check(me.app.value.connections.all { it.status == null }) {
            "$role still shows a parent device status"
        }

    private fun parentRow(place: Int) =
        me.app.value.connections.getOrNull(place - 1)
            ?: error("$role lists no parent device at place $place")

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

    /** From now on the device's sealed pairing record cannot be written. */
    fun sealedWriteFails() = driver.failSealedWrites(role, fail = true)

    /** Time passes; the device shows no connected link at any moment of it. */
    fun staysAwayFor(duration: Duration) {
        var left = duration.inWholeMilliseconds
        while (left > 0) {
            val step = minOf(left, AWAY_STEP_MS)
            driver.advance(step)
            left -= step
            check(link.phase != LinkPhase.CONNECTED) { "$role connected after all" }
        }
    }

    fun sees(phase: LinkPhase) =
        check(link.phase == phase) { "$role sees ${link.phase}, not $phase" }

    fun seesLevel(level: Int) =
        check(link.level == level) { "$role sees level ${link.level}, not $level" }

    fun seesLevelAtLeast(level: Int) =
        check(link.level >= level) { "$role sees level ${link.level}, not $level or more" }

    fun eventuallySees(phase: LinkPhase, within: Duration = 60.seconds) =
        driver.advanceUntil("$role sees $phase", within.inWholeMilliseconds) { link.phase == phase }

    fun hasLinkLostAlarm() =
        check(driver.linkLostAlarms(role) > 0) { "$role raised no link-lost alarm" }

    fun hasNoAlarm() = check(driver.linkLostAlarms(role) == 0) { "$role raised a link-lost alarm" }

    fun seesLinkRestored() =
        check(me.parent.value.restoredAfterMs != null) { "$role sees no link restored" }

    fun seesMissedEventsNotice() =
        check(me.parent.value.missed != null) { "$role sees no missed-events notice" }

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

    fun seesPeerStopped() = sees(LinkPhase.PEER_STOPPED)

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
}

private const val AWAY_STEP_MS = 5_000L
