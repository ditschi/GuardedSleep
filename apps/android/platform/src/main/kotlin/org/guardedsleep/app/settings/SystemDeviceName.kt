package org.guardedsleep.app.settings

import android.content.ContentResolver
import android.provider.Settings

/**
 * The name the user gave this phone in the system settings (no permission needed). It is only ever
 * offered as a suggestion for "Name of this device": the app sends the name only after the user
 * confirms it, and never reads the phone model for a name (`device-setup` "Name of this device").
 */
object SystemDeviceName {
    /** The raw `Settings.Global` value; the controller trims it and drops an empty one. */
    fun read(resolver: ContentResolver): String? =
        Settings.Global.getString(resolver, Settings.Global.DEVICE_NAME)
}
