package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.GateRelationUi
import org.guardedsleep.app.ui.model.GateRequestUi
import org.guardedsleep.app.ui.model.GateValuesUi
import org.guardedsleep.app.ui.model.GateWarningUi
import org.guardedsleep.app.ui.model.SensitivityButtonUi
import org.guardedsleep.app.ui.model.SensitivityUi
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.GateRelation
import uniffi.guardedsleep_core.GateRequestState
import uniffi.guardedsleep_core.GateWarning
import uniffi.guardedsleep_core.OtherParent
import uniffi.guardedsleep_core.gateWarning

/**
 * What the parent shows of its "Sensitivity" control (`parent-adjusts-sensitivity`): the request
 * state, "too soon", Undo and whether the core lets this device change the gate at all. Every
 * decision (the 1 s limit, the 11 s window, the warning lines, the relation) is the core's; this
 * only keeps the last word it said.
 */
internal class SensitivityView {
    private var request: GateRequestUi? = null
    private var tooSoon = false
    private var undo = false
    private var control = GateControl.UNKNOWN

    fun onRequest(state: GateRequestState) {
        request =
            when (state) {
                GateRequestState.PENDING -> GateRequestUi.PENDING
                GateRequestState.APPLIED -> GateRequestUi.APPLIED
                GateRequestState.FAILED -> GateRequestUi.FAILED
            }
        tooSoon = false
    }

    fun onTooSoon() {
        tooSoon = true
    }

    fun onUndo(available: Boolean) {
        undo = available
    }

    fun onGateControl(allowed: Boolean) {
        control = if (allowed) GateControl.ALLOWED else GateControl.DENIED
    }

    fun reset() {
        request = null
        tooSoon = false
        undo = false
        control = GateControl.UNKNOWN
    }

    fun ui(connected: Boolean, status: DeviceStatus?): SensitivityUi {
        val threshold = status?.noiseThreshold
        val hold = status?.noiseHoldMs
        val known = threshold != null && hold != null
        val other = status?.otherParent
        return SensitivityUi(
            button = button(connected),
            // The request stays: the core ends a pending one in 11 s even on a lost link
            // (`audio-monitoring/not-confirmed-failure`); a model reset forgets it.
            request = request,
            tooSoon = tooSoon && connected,
            values =
                if (known)
                    GateValuesUi.of(threshold, hold.toLong(), status?.noiseWindowMs?.toLong())
                else null,
            warning = if (known) warning(threshold, hold.toLong()) else GateWarningUi.NONE,
            relation = relation(status?.otherParentGate).takeIf { connected },
            ownSettingStatement =
                connected && (other == OtherParent.CONNECTED || other == OtherParent.ABSENT),
            undoAvailable = undo && connected,
        )
    }

    /** Not offered until the core has said so for this attempt. */
    private fun button(connected: Boolean): SensitivityButtonUi =
        when {
            !connected -> SensitivityButtonUi.HIDDEN
            else ->
                when (control) {
                    GateControl.ALLOWED -> SensitivityButtonUi.ENABLED
                    GateControl.DENIED -> SensitivityButtonUi.DISABLED_NEEDS_RECONNECT
                    GateControl.UNKNOWN -> SensitivityButtonUi.HIDDEN
                }
        }

    private fun relation(r: GateRelation?): GateRelationUi? =
        when (r) {
            GateRelation.MORE_SENSITIVE -> GateRelationUi.MORE_SENSITIVE
            GateRelation.SAME -> GateRelationUi.SAME
            GateRelation.LESS_SENSITIVE -> GateRelationUi.LESS_SENSITIVE
            null -> null
        }

    companion object {
        /** The core's warning for a value pair; the clients never repeat its lines. */
        fun warning(threshold: Double, holdMs: Long): GateWarningUi =
            when (gateWarning(threshold, holdMs.toULong())) {
                GateWarning.NONE -> GateWarningUi.NONE
                GateWarning.ALERTS_LATE -> GateWarningUi.ALERTS_LATE
                GateWarning.MAY_NOT_HEAR_QUIET_CRYING -> GateWarningUi.MAY_NOT_HEAR_QUIET_CRYING
            }
    }
}

/** What the core said about this device changing the gate; unknown is never allowed. */
private enum class GateControl {
    UNKNOWN,
    ALLOWED,
    DENIED,
}
