package org.guardedsleep.app.link

/**
 * What the parent knows about the room's loudness: the decaying level of the streamed audio and the
 * level of the last heartbeat. Display only; the core decides every alert.
 */
internal class RoomLevel {
    private var remote = 0.0
    private var remoteAt = ElapsedMs.NEVER

    /** The level of the last heartbeat; null when it carried none or none arrived this run. */
    var heartbeatRms: Double? = null
        private set

    private var heartbeatAt = ElapsedMs.NEVER

    fun onRemote(rms: Double, now: ElapsedMs) {
        remote = maxOf(rms, remote * DECAY)
        remoteAt = now
    }

    fun onHeartbeat(rms: Double?, now: ElapsedMs) {
        heartbeatRms = rms
        heartbeatAt = now
    }

    fun onTick(now: ElapsedMs) {
        if (now - remoteAt > STALE_AUDIO_MS) remote *= DECAY
    }

    /** The streamed level drops to zero (the link stopped). */
    fun silence() {
        remote = 0.0
    }

    fun reset() {
        silence()
        heartbeatRms = null
        heartbeatAt = ElapsedMs.NEVER
    }

    fun meter(now: ElapsedMs): Float {
        val hb = if (heartbeatFresh(now)) heartbeatRms ?: 0.0 else 0.0
        return maxOf(remote, hb).coerceIn(0.0, 1.0).toFloat()
    }

    /**
     * False when nothing says what the room sounds like: no heartbeat with a level in the last 12 s
     * and no audio streaming. [talking] keeps it known (the baby sends no level during the noise
     * pause). `audio-monitoring` "The parent shows an unknown level".
     */
    fun known(now: ElapsedMs, talking: Boolean): Boolean {
        val streaming = within(remoteAt, now, STALE_AUDIO_MS, inclusive = true)
        return talking || streaming || (heartbeatRms != null && heartbeatFresh(now))
    }

    private fun heartbeatFresh(now: ElapsedMs) =
        within(heartbeatAt, now, HEARTBEAT_VISIBLE_MS, inclusive = false)

    /** Whether [at] is within [ms] of [now]; NEVER never is (its difference would overflow). */
    private fun within(at: ElapsedMs, now: ElapsedMs, ms: Long, inclusive: Boolean): Boolean {
        if (at == ElapsedMs.NEVER) return false
        return if (inclusive) now - at <= ms else now - at < ms
    }

    private companion object {
        const val DECAY = 0.85
        const val STALE_AUDIO_MS = 400L
        const val HEARTBEAT_VISIBLE_MS = 12_000L
    }
}
