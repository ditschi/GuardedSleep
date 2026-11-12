package org.guardedsleep.app.media

/**
 * The baby's outgoing audio track of one attempt, as the gate needs it (adapter over libwebrtc).
 */
fun interface SendTrackPort {
    fun setEnabled(enabled: Boolean)
}

/**
 * The audio gate of one attempt (`multi-parent-pairings`, "Audio per parent link"): every attempt
 * owns its track, so the core can open one parent's audio without opening another's. The track is
 * disabled when the gate is built, and only [set] with `true` (the core's `set_mic { link, true }`
 * issued after the attempt was created) enables it ("New attempts start with audio off").
 */
class SendTrackGate(private val port: SendTrackPort) {
    @Volatile
    var enabled = false
        private set

    init {
        port.setEnabled(false)
    }

    fun set(enabled: Boolean) {
        this.enabled = enabled
        port.setEnabled(enabled)
    }
}
