package org.guardedsleep.app.readiness

import android.Manifest
import android.app.NotificationManager
import android.content.Context
import android.content.pm.PackageManager
import java.net.URI
import java.util.concurrent.ExecutorService
import java.util.concurrent.Executors
import java.util.concurrent.TimeUnit
import org.guardedsleep.app.ui.model.DeviceCheck
import org.guardedsleep.app.ui.model.DeviceCheckReason
import org.guardedsleep.app.ui.model.MailboxReach

/** What one device check probes, read after the screen asked for it. */
data class DeviceCheckRequest(
    val mailboxUrls: List<String>,
    /** WebRTC holds the microphone while a run is active: the sample would fail or steal it. */
    val sampleMic: Boolean,
    /** The alert threshold the room's level is judged against; null judges nothing. */
    val threshold: Double? = null,
)

/** Facts about the baby phone, separated from the rules so the rules are testable on the JVM. */
interface DeviceCheckEnv {
    fun micGranted(): Boolean

    /** One read of the battery per check, so percentage, charging and health agree. */
    fun battery(): BatterySnapshot

    fun batteryOptimizationIgnored(): Boolean

    fun dndAccessGranted(): Boolean

    /**
     * The microphone's RMS level (0..1) over about [ms] milliseconds, exactly 0.0 only when every
     * counted sample was zero; null when it cannot record or [cancelled] turned true (checked
     * between reads, so the microphone is released at once).
     */
    fun sampleMicRms(ms: Long, cancelled: () -> Boolean): Double?

    /**
     * True once a connect to [url] opens within [timeoutMs]. No frame is sent: no room id, tag or
     * envelope leaves the phone.
     */
    fun probeMailbox(url: String, timeoutMs: Long): Boolean
}

/** What the check measured; a null fact was skipped and adds no reason. */
data class DeviceFacts(
    val micGranted: Boolean,
    val micRms: Double?,
    val batteryPct: Int?,
    val charging: Boolean,
    val batteryUnhealthy: Boolean,
    val batteryOptimizationIgnored: Boolean,
    val dndAccessGranted: Boolean,
    val mailboxes: List<MailboxReach>,
    /** The current alert threshold (linear RMS), to judge the room's level against; null skips. */
    val thresholdRms: Double? = null,
)

data class DeviceCheckResult(
    val check: DeviceCheck,
    /** Worst first. */
    val reasons: List<DeviceCheckReason>,
    val mailboxes: List<MailboxReach>,
)

/** The rules: pure, so every reason is tested without a device. */
object DeviceCheckRules {
    const val LOW_BATTERY_PCT = 20

    /** Within about 6 dB below the threshold (10^(-6/20)) a steady room sound may raise alerts. */
    val NEAR_THRESHOLD_RATIO = Math.pow(10.0, -6.0 / 20.0)

    /** True when the room's steady level is within about 6 dB of the threshold, or above it. */
    fun roomNearThreshold(roomRms: Double?, thresholdRms: Double?): Boolean =
        roomRms != null &&
            thresholdRms != null &&
            thresholdRms > 0.0 &&
            !isSilent(roomRms) &&
            roomRms >= thresholdRms * NEAR_THRESHOLD_RATIO

    fun evaluate(f: DeviceFacts): DeviceCheckResult {
        val bad = badReasons(f)
        val limited = limitedReasons(f)
        val check =
            when {
                bad.isNotEmpty() -> DeviceCheck.NOT_RECOMMENDED
                limited.isNotEmpty() -> DeviceCheck.LIMITED
                else -> DeviceCheck.OK
            }
        return DeviceCheckResult(check, bad + limited, f.mailboxes)
    }

    private fun lowAndUnplugged(f: DeviceFacts): Boolean {
        val pct = f.batteryPct ?: return false
        return pct < LOW_BATTERY_PCT && !f.charging
    }

    private fun micReason(f: DeviceFacts): DeviceCheckReason? {
        if (!f.micGranted) return DeviceCheckReason.MIC_PERMISSION_MISSING
        val rms = f.micRms ?: return null
        return if (isSilent(rms)) DeviceCheckReason.MIC_SILENT else null
    }

    private fun badReasons(f: DeviceFacts): List<DeviceCheckReason> =
        listOfNotNull(
            micReason(f),
            DeviceCheckReason.BATTERY_UNHEALTHY.takeIf { f.batteryUnhealthy },
            DeviceCheckReason.BATTERY_LOW_NOT_CHARGING.takeIf { lowAndUnplugged(f) },
            DeviceCheckReason.NO_MAILBOX_REACHABLE.takeIf {
                f.mailboxes.isNotEmpty() && f.mailboxes.none { it.reachable }
            },
        )

    private fun limitedReasons(f: DeviceFacts): List<DeviceCheckReason> =
        listOfNotNull(
            DeviceCheckReason.NOT_CHARGING.takeIf { !f.charging && !lowAndUnplugged(f) },
            DeviceCheckReason.BATTERY_OPTIMIZED.takeIf { !f.batteryOptimizationIgnored },
            DeviceCheckReason.DND_ACCESS_MISSING.takeIf { !f.dndAccessGranted },
            DeviceCheckReason.SOME_MAILBOXES_UNREACHABLE.takeIf { someUnreachable(f) },
            DeviceCheckReason.ROOM_NEAR_THRESHOLD.takeIf {
                roomNearThreshold(f.micRms, f.thresholdRms)
            },
        )

    private fun someUnreachable(f: DeviceFacts): Boolean =
        f.mailboxes.any { it.reachable } && f.mailboxes.any { !it.reachable }

    /**
     * Digital silence only (muted, privacy toggle, another app holds the microphone): the RMS is
     * exactly zero only when every sample was zero. The same sample rule as the core's live
     * `mic_silent`, so a quiet nursery on a low-noise microphone passes here as it does there.
     */
    fun isSilent(rms: Double): Boolean = !rms.isFinite() || rms == 0.0
}

/**
 * The baby device check (`device-setup`, "Baby device check"). Blocking: call it off the main
 * thread. The mailbox probes run in parallel, so the worst case is the probe timeout plus the mic
 * sample at most.
 */
class DeviceChecker(
    private val env: DeviceCheckEnv,
    private val pool: ExecutorService = Executors.newCachedThreadPool { r ->
        Thread(r, "gs-device-probe").apply { isDaemon = true }
    },
) {
    /**
     * [mailboxUrls] are the relay URLs to probe; [sampleMic] is false while a run holds the
     * microphone; [thresholdRms] is the alert threshold the room's level is judged against.
     */
    fun check(
        request: DeviceCheckRequest,
        cancelled: () -> Boolean = { false },
    ): DeviceCheckResult {
        val (mailboxUrls, sampleMic, thresholdRms) = request
        // An address without a host is no mailbox: it is never probed or shown.
        val probes =
            mailboxUrls
                .distinct()
                .mapNotNull { url -> hostOf(url)?.let { host -> host to url } }
                .map { (host, url) ->
                    host to
                        pool.submit<Boolean> {
                            runCatching { env.probeMailbox(url, PROBE_TIMEOUT_MS) }
                                .getOrDefault(false)
                        }
                }
        val granted = env.micGranted()
        val rms =
            if (granted && sampleMic)
                runCatching { env.sampleMicRms(MIC_SAMPLE_MS, cancelled) }.getOrNull()
            else null
        val reach = probes.map { (host, f) ->
            val ok = runCatching {
                f.get(PROBE_TIMEOUT_MS + 2_000, TimeUnit.MILLISECONDS)
            }
                .getOrDefault(false)
            MailboxReach(host, ok)
        }
        val battery = env.battery()
        return DeviceCheckRules.evaluate(
            DeviceFacts(
                micGranted = granted,
                micRms = rms,
                batteryPct = battery.pct,
                charging = battery.charging,
                batteryUnhealthy = battery.unhealthy,
                batteryOptimizationIgnored = env.batteryOptimizationIgnored(),
                dndAccessGranted = env.dndAccessGranted(),
                mailboxes = reach,
                thresholdRms = thresholdRms,
            )
        )
    }

    companion object {
        const val PROBE_TIMEOUT_MS = 10_000L
        const val MIC_SAMPLE_MS = 1_500L

        /** The host only (no path, query or userinfo reaches the UI); null when there is none. */
        internal fun hostOf(url: String): String? = runCatching {
            URI(url).host
        }
            .getOrNull()
            ?.takeIf { it.isNotBlank() }
    }
}

class AndroidDeviceCheckEnv(private val context: Context) : DeviceCheckEnv {
    private val battery = BatteryReader(context)
    private val probe = MailboxProbe(DeviceChecker.PROBE_TIMEOUT_MS)

    override fun micGranted(): Boolean =
        context.checkSelfPermission(Manifest.permission.RECORD_AUDIO) ==
            PackageManager.PERMISSION_GRANTED

    override fun battery(): BatterySnapshot = battery.snapshot()

    override fun batteryOptimizationIgnored(): Boolean = battery.optimizationIgnored()

    override fun dndAccessGranted(): Boolean =
        context
            .getSystemService(NotificationManager::class.java)
            ?.isNotificationPolicyAccessGranted == true

    override fun sampleMicRms(ms: Long, cancelled: () -> Boolean): Double? =
        MicLevelSampler.sampleRms(ms, cancelled)

    override fun probeMailbox(url: String, timeoutMs: Long): Boolean =
        probe.reachable(url, timeoutMs)
}
