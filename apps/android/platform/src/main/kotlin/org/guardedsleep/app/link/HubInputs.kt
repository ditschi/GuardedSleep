package org.guardedsleep.app.link

import uniffi.guardedsleep_core.HubInput
import uniffi.guardedsleep_core.LinkInput

/**
 * A plain link input of the platform as the hub takes it: hub-wide inputs (one noise gate, one talk
 * arbitration, one phone status) keep their hub form, everything that names a mailbox or an attempt
 * travels as `Link { link, input }`. The same mapping as the core's `HubInput::from_link`.
 */
internal object HubInputs {
    fun of(link: Int, input: LinkInput): HubInput =
        when (input) {
            is LinkInput.Start -> HubInput.Start(input.entropy)
            LinkInput.Stop -> HubInput.Stop
            LinkInput.Tick -> HubInput.Tick
            is LinkInput.WallClock -> HubInput.WallClock(input.unixS)
            LinkInput.NetworkAvailable -> HubInput.NetworkAvailable
            is LinkInput.AudioLevel -> HubInput.AudioLevel(input.rms)
            is LinkInput.TalkLevel -> HubInput.TalkLevel(input.rms)
            is LinkInput.DeviceStatus -> HubInput.DeviceStatus(input.status)
            is LinkInput.QuietApplied -> HubInput.QuietApplied(input.state)
            is LinkInput.SetNoiseGate -> HubInput.SetNoiseGate(input.threshold, input.holdMs)
            is LinkInput.SetTalkBack ->
                HubInput.SetTalkBack(link.toUByte(), input.enabled, input.level, input.chime)
            is LinkInput.SetTalkMuted -> HubInput.SetTalkMuted(input.muted)
            is LinkInput.SetRawCapture -> HubInput.SetRawCapture(input.raw)
            LinkInput.TalkSettingsOpened -> HubInput.TalkSettingsOpened
            else -> HubInput.Link(link.toUByte(), input)
        }
}

/**
 * The talk playback key of an attempt: mailbox ids and attempt handles are local to one link, so
 * the key carries the lane in its top byte (a plain link is lane 0 and keeps its handle).
 */
internal object AttemptKey {
    private const val BITS = 24
    private const val MASK = 0x00FF_FFFFu

    fun of(lane: Int, attempt: UInt): UInt = (lane.toUInt() shl BITS) or (attempt and MASK)

    fun lane(key: UInt): Int = (key shr BITS).toInt()

    fun attempt(key: UInt): UInt = key and MASK
}
