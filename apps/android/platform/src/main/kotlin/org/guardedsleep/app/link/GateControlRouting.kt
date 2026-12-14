package org.guardedsleep.app.link

import org.guardedsleep.app.ui.model.GateWarningUi
import org.guardedsleep.app.ui.model.SensitivityButtonUi
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput

/**
 * The parent's gate requests (`parent-adjusts-sensitivity`): a request or an Undo goes to the core
 * only while the control is offered (connected, and the core said this device may), so nothing is
 * sent or queued otherwise.
 */
internal class GateControlRouting(
    private val parentModel: ParentModel,
    private val intents: ParentIntents,
    private val clock: Clock,
) {
    fun request(threshold: Double?, holdMs: Long?) {
        if (offered()) intents.manageInput(LinkInput.RequestNoiseGate(threshold, holdMs?.toULong()))
    }

    fun undo() {
        if (offered()) intents.manageInput(LinkInput.UndoNoiseGate)
    }

    fun warning(threshold: Double, holdMs: Long): GateWarningUi =
        SensitivityView.warning(threshold, holdMs)

    /**
     * Test seam: tells the parent model what the core would say about the gate control. A parent
     * that stays unpinned cannot be made through the harness (a link without a pin is refused with
     * "pair again").
     */
    fun tellForTest(allowed: Boolean) =
        parentModel.onEvent(LinkEvent.GateControl(allowed), ElapsedMs(clock.elapsedMs()))

    private fun offered() =
        parentModel.state.value.sensitivity.button == SensitivityButtonUi.ENABLED
}
