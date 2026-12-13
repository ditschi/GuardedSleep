package org.guardedsleep.app

import android.media.AudioDeviceInfo
import org.robolectric.shadows.AudioDeviceInfoBuilder

/** Robolectric's builder sets a type only; the product name lives in the device's port. */
internal fun fakeAudioDevice(type: Int, name: String): AudioDeviceInfo {
    val info = AudioDeviceInfoBuilder.newBuilder().setType(type).build()
    val port = AudioDeviceInfo::class.java.getDeclaredField("mPort").apply { isAccessible = true }
    val portObject = port.get(info)
    var cls: Class<*>? = portObject.javaClass
    while (cls != null && cls.declaredFields.none { it.name == "mName" }) cls = cls.superclass
    cls!!.getDeclaredField("mName").apply { isAccessible = true }.set(portObject, name)
    return info
}
