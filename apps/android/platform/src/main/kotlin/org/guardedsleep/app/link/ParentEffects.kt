package org.guardedsleep.app.link

/** Side effects of the parent model that are not alerts. */
interface ParentEffects {
    /** Playout of the received baby audio: the one derived mute state of the model. */
    fun muteRemote(muted: Boolean)

    /** Listen was switched off by the model (60 min limit, outage reset). */
    fun listenStopped()

    /** A probe event arrived: the user's alert chain has just been exercised. */
    fun testAlertArrived(wallMs: Long)

    /**
     * The pause changed: its wall-clock end and whether loud noise was seen during it, for the
     * restart restore; null when it is over.
     */
    fun pauseChanged(untilWallMs: Long?, noiseSeen: Boolean = false)

    /** The core opened a soft alert window: its wall-clock end, for the restart restore. */
    fun softWindowOpened(untilWallMs: Long) = Unit

    /** A pause closed the gentle-alert window: forget the stored end. */
    fun softWindowClosed() = Unit

    /** The warning tone of the alert sequence is due (index 0 at the start, then every step). */
    fun alertTone(index: Int) = Unit

    /**
     * The live audio of the alert starts or steps up: [pct] percent of the user's alert gain (the
     * core's step, mapped).
     */
    fun alertGain(pct: Int) = Unit

    /** The alert ended or was paused: the playback gain returns to the user's alert gain. */
    fun alertEnded() = Unit
}
