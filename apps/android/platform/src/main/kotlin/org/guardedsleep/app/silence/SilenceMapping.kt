package org.guardedsleep.app.silence

import org.guardedsleep.app.ui.model.PeerStatusUi
import org.guardedsleep.app.ui.model.SilenceStatus
import uniffi.guardedsleep_core.DeviceStatus
import uniffi.guardedsleep_core.SilenceStatus as BindingSilence
import uniffi.guardedsleep_core.peerSilence

/**
 * Raw baby `device_status` → what the parent sees (ADR-018 §3). The mapping itself lives once in
 * the core (`peer_silence`); this maps its enum onto the contract's own type.
 */
object SilenceMapping {
    private fun contractOf(s: BindingSilence): SilenceStatus =
        when (s) {
            BindingSilence.SILENT -> SilenceStatus.SILENT
            BindingSilence.SCREEN_MAY_LIGHT -> SilenceStatus.SCREEN_MAY_LIGHT
            BindingSilence.MAY_BUZZ -> SilenceStatus.MAY_BUZZ
            BindingSilence.MAY_RING -> SilenceStatus.MAY_RING
            BindingSilence.NO_ACCESS -> SilenceStatus.NO_ACCESS
            BindingSilence.UNKNOWN -> SilenceStatus.UNKNOWN
        }

    fun peerStatus(s: DeviceStatus?): PeerStatusUi {
        val silence = peerSilence(s)
        return PeerStatusUi(
            batteryPct = s?.batteryPct?.toInt(),
            charging = s?.charging,
            silence = contractOf(silence.status),
            alarmsAllowed = s?.alarmsAllowed,
            nextAlarmMinutes = s?.nextAlarmMin?.toInt(),
            micSilent = s?.micSilent,
            isWebClient = silence.webClient,
            unitWarnings = s?.unitWarnings?.map { it.name.lowercase() }.orEmpty(),
            noSound = s?.noSound == true,
            sendLeakKbps = s?.sendLeakKbps?.toInt(),
        )
    }
}
