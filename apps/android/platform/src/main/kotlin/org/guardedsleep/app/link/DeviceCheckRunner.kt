package org.guardedsleep.app.link

import java.util.concurrent.ExecutorService
import org.guardedsleep.app.diag.PocLog
import org.guardedsleep.app.readiness.DeviceCheckRequest
import org.guardedsleep.app.readiness.DeviceCheckResult
import org.guardedsleep.app.readiness.DeviceChecker

/** Runs the baby's device check off the caller's thread and publishes a still-valid result. */
internal class DeviceCheckRunner(
    private val state: DeviceCheckState,
    private val checker: DeviceChecker,
    private val io: ExecutorService,
    private val onChanged: () -> Unit,
) {
    fun run(force: Boolean, request: () -> DeviceCheckRequest) {
        val gen = state.begin(force) ?: return
        onChanged()
        val req = request()
        val stale = { state.isStale(gen) }
        io.execute {
            val result = checker.check(req, stale)
            if (!state.publish(gen, result)) return@execute
            log(result)
            onChanged()
        }
    }

    private fun log(result: DeviceCheckResult) {
        PocLog.event(
            "device_check",
            "result" to result.check,
            "reasons" to result.reasons.size,
            "mailboxes" to result.mailboxes.size,
            "reachable" to result.mailboxes.count { it.reachable },
        )
    }
}
