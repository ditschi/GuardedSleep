package org.guardedsleep.app.settings

import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi

/**
 * The stored form of the default alert setting, "vibrationOn:delayMs:soundOn:delayMs". Plain text
 * and no core call, so the store loads where the native library is absent. Anything unreadable
 * falls back to the caller's default; the core still validates what it is handed at run start.
 */
internal object AlertSettingCodec {
    fun encode(s: AlertSettingUi): String =
        listOf(s.vibration, s.sound).joinToString(":") { "${if (it.on) 1 else 0}:${it.delayMs}" }

    /**
     * The acknowledged-warning set as stored: one encoded setting per entry, unreadable ones
     * dropped.
     */
    fun decodeAll(entries: Set<String>?): Set<AlertSettingUi> =
        entries.orEmpty().mapNotNull(::decode).toSet()

    fun encodeAll(settings: Set<AlertSettingUi>): Set<String> = settings.map(::encode).toSet()

    fun decode(text: String?): AlertSettingUi? {
        val parts = text?.split(':') ?: return null
        if (parts.size != FIELDS) return null
        val vibration = plan(parts[0], parts[1]) ?: return null
        val sound = plan(parts[2], parts[3]) ?: return null
        return AlertSettingUi(vibration, sound)
    }

    private fun plan(on: String, delay: String): ChannelPlanUi? {
        val ms = delay.toLongOrNull()?.takeIf { it >= 0 } ?: return null
        return when (on) {
            "1" -> ChannelPlanUi(true, ms)
            "0" -> ChannelPlanUi(false, ms)
            else -> null
        }
    }

    private const val FIELDS = 4
}
