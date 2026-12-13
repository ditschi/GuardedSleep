package org.guardedsleep.app

import org.guardedsleep.app.fixtures.FakeMedia
import org.guardedsleep.app.fixtures.FakeNet
import org.guardedsleep.app.fixtures.FakeTransport
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.link.ElapsedMs
import org.guardedsleep.app.link.LinkListener
import org.guardedsleep.app.link.LinkRunner
import org.guardedsleep.app.media.InboundAudioStats
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.signaling.SignalingFactory
import uniffi.guardedsleep_core.LinkEvent
import uniffi.guardedsleep_core.LinkInput
import uniffi.guardedsleep_core.LinkStatus
import uniffi.guardedsleep_core.Role
import uniffi.guardedsleep_core.defaultLinkConfig

/** A link listener that ignores everything, for tests that read the fakes instead. */
internal object SilentListener : LinkListener {
    override fun onStatus(status: LinkStatus, at: ElapsedMs) = Unit

    override fun onEvent(event: LinkEvent, at: ElapsedMs) = Unit

    override fun onTick(at: ElapsedMs) = Unit

    override fun onMicLevel(rms: Double, at: ElapsedMs) = Unit

    override fun onRemoteLevel(rms: Double, at: ElapsedMs) = Unit

    override fun onTalkMicLevel(rms: Double, at: ElapsedMs) = Unit

    override fun onInboundStats(stats: InboundAudioStats, at: ElapsedMs) = Unit

    override fun onTornDown() = Unit
}

/** A parent [LinkRunner] over the fake net, with a silent listener; [inputTap] sees each input. */
internal fun parentRunner(
    scheduler: ManualScheduler,
    net: FakeNet,
    inputTap: (LinkInput) -> Unit = {},
): LinkRunner =
    LinkRunner(
        config =
            defaultLinkConfig(Role.PARENT, PairingPayload.b64(ByteArray(32) { 1 }), ByteArray(32)),
        signaling = SignalingFactory { _, l -> FakeTransport(net, l) },
        mediaFactory = { FakeMedia(net, baby = false) },
        clock = scheduler,
        executor = scheduler.executor(),
        listener = SilentListener,
        entropy = 0L,
        inputTap = inputTap,
    )
