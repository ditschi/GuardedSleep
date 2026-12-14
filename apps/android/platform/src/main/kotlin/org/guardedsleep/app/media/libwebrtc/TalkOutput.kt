package org.guardedsleep.app.media.libwebrtc

import android.content.Context
import org.guardedsleep.app.media.AlarmVolume
import org.guardedsleep.app.media.AndroidStreamVolume
import org.guardedsleep.app.media.ChimePlayer
import org.guardedsleep.app.media.PrefsVolumeMemory
import org.guardedsleep.app.ui.model.Role

/** The baby's talk output: the chime player and the alarm-stream volume it raises. */
internal class TalkOutput(context: Context, role: Role) {
    private val chime = ChimePlayer()
    val volume: AlarmVolume? =
        if (role == Role.BABY) AlarmVolume(AndroidStreamVolume(context), PrefsVolumeMemory(context))
        else null

    fun playChime(gain: Double, onDone: () -> Unit) = chime.play(gain, onDone)

    fun stopChime() = chime.stop()
}
