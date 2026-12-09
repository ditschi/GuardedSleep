package org.guardedsleep.app.outputs

import org.guardedsleep.app.link.OwnBattery
import org.guardedsleep.app.link.ReadinessProvider
import org.guardedsleep.app.ui.model.ReadinessIssue

/**
 * The readiness check plus the last item: an output whose alert event was given up (`parent-alerts`
 * "Failed output appears in the readiness list"). It is the lowest priority, so it comes after
 * everything [base] reports.
 */
class OutputHealthReadiness(private val base: ReadinessProvider, private val health: OutputHealth) :
    ReadinessProvider {
    override fun check(): List<ReadinessIssue> =
        base.check() +
            listOfNotNull(
                ReadinessIssue.OUTPUT_DELIVERY_FAILED.takeIf { health.lastFailureWallMs != null }
            )

    override fun ownBattery(): OwnBattery? = base.ownBattery()

    override fun ownBatteryPct(): Int? = base.ownBatteryPct()

    override fun keepBluetooth() = base.keepBluetooth()
}
