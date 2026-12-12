package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.ManageAnswerUi
import org.guardedsleep.app.ui.model.ManageEntryUi
import org.guardedsleep.app.ui.model.ManagePlaceUi
import org.guardedsleep.app.ui.model.ManagePlacesUi
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.ManageOutcome

/**
 * What the parent shows of `parent-manager-role`: the entry, the list and its last answer, and the
 * removal notice. The core decides everything (who may manage, how many changes are left); this
 * only maps its events and the baby unit's status. Memory only, nothing is stored.
 */
internal class ManageView(private val post: (Boolean) -> Unit) {
    var places: ManagePlacesUi? = null
        private set

    /** The change count the user has seen; the notice shows while the status is above it. */
    private var acknowledged = 0

    fun onPlaces(e: LinkEvent.ManagePlaces) {
        places =
            ManagePlacesUi(
                places =
                    e.places.mapIndexed { i, p ->
                        ManagePlaceUi(
                            p.id.toLong(),
                            p.name,
                            i + 1,
                            p.connected,
                            p.manager,
                            p.you,
                            p.removable,
                        )
                    },
                connected = e.connected.toInt(),
                changesLeft = e.changesLeft.toInt(),
            )
    }

    /** A removal's answer: a removed place leaves the list at once, the next list follows. */
    fun onResult(e: LinkEvent.ManageResult) {
        val shown = places ?: return
        val removed = e.outcome == ManageOutcome.REMOVED
        places =
            shown.copy(
                places =
                    if (removed) shown.places.filter { it.id != e.id.toLong() } else shown.places,
                changesLeft =
                    if (removed) (shown.changesLeft - 1).coerceAtLeast(0) else shown.changesLeft,
                answer = answerOf(e.outcome),
            )
    }

    /**
     * A status without the field is a baby unit that does not know the feature: no timer guesses. A
     * web baby never manages, so it offers nothing to ask about.
     */
    fun entry(status: DeviceStatus?, webClient: Boolean): ManageEntryUi =
        when {
            status == null || webClient -> ManageEntryUi.HIDDEN
            status.manager == null -> ManageEntryUi.NEEDS_UPDATE
            status.manager == true -> ManageEntryUi.AVAILABLE
            else -> ManageEntryUi.HIDDEN
        }

    private var posted = false

    /**
     * The changes of tonight that this device has not acknowledged; null when none. One quiet
     * notification per notice, none for a count the user already saw.
     */
    fun notice(status: DeviceStatus?): Int? {
        val count = status?.manageChanges?.toInt()?.takeIf { it > acknowledged }
        if ((count != null) != posted) {
            posted = count != null
            post(posted)
        }
        return count
    }

    /** OK on the notice: it returns only for a later change. */
    fun acknowledge(status: DeviceStatus?) {
        acknowledged = status?.manageChanges?.toInt() ?: acknowledged
    }

    fun clear() {
        places = null
        acknowledged = 0
        posted = false
    }

    private fun answerOf(outcome: ManageOutcome) =
        when (outcome) {
            ManageOutcome.REMOVED -> ManageAnswerUi.REMOVED
            ManageOutcome.ONLY_BABY_DEVICE -> ManageAnswerUi.ONLY_BABY_DEVICE
            ManageOutcome.NO_MORE_CHANGES -> ManageAnswerUi.NO_MORE_CHANGES
        }
}
