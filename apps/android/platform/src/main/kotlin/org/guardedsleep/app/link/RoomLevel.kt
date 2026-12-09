package org.guardedsleep.app.link

/**
 * What the parent knows about the room's level: the received audio (decaying meter) and the level
 * the last heartbeat carried. Not thread-safe; [ParentModel] calls it under its own lock.
 */
internal class RoomLevel {
    private var remoteLevel = 0.0
    private var remoteAt = ElapsedMs.NEVER
    /** The level of the last heartbeat; null when it carried none or none arrived this run. */
    private var heartbeatRms: Double? = null
    private var heartbeatAt = ElapsedMs.NEVER

    fun reset() {
        remoteLevel = 0.0
        heartbeatRms = null
        heartbeatAt = ElapsedMs.NEVER
    }

    fun stopped() {
        remoteLevel = 0.0
    }

    fun onRemote(rms: Double, now: ElapsedMs) {
        remoteLevel = maxOf(rms, remoteLevel * DECAY)
        remoteAt = now
    }

    fun onHeartbeat(rms: Double?, now: ElapsedMs) {
        heartbeatRms = rms
        heartbeatAt = now
    }

    fun tick(now: ElapsedMs) {
        if (now - remoteAt > STALE_AUDIO_MS) remoteLevel *= DECAY
    }

    fun meter(now: ElapsedMs): Float {
        val hb = if (heartbeatFresh(now)) heartbeatRms ?: 0.0 else 0.0
        return maxOf(remoteLevel, hb).coerceIn(0.0, 1.0).toFloat()
    }

    /**
     * False when nothing says what the room sounds like: no heartbeat with a level in the last 12 s
     * and no audio streaming. The parent's own talk keeps it known (the baby sends no level during
     * the noise pause). `audio-monitoring` "The parent shows an unknown level".
     */
    fun known(now: ElapsedMs, talking: Boolean): Boolean {
        val streaming = within(remoteAt, now, STALE_AUDIO_MS, inclusive = true)
        val beat = heartbeatRms != null && heartbeatFresh(now)
        return talking || streaming || beat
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
