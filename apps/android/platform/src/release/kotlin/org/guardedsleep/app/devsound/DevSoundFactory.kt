package org.guardedsleep.app.devsound

import android.content.Context

/** Release builds hold no collector: the debug source set has the real factory. */
object DevSoundFactory {
    fun create(@Suppress("UNUSED_PARAMETER") context: Context): DevSoundHook? = null
}
