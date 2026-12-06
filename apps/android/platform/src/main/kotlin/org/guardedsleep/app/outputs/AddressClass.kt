package org.guardedsleep.app.outputs

import java.net.InetAddress

/**
 * Class of a destination address (`add-local-alert-outputs` D2). Works on the raw address bytes,
 * never on a parsed string. Standalone in `platform` for now; `add-offline-lan` adopts it later for
 * its `LanOnly` policy (provisional decision, for owner review).
 */
enum class AddressClass {
    Private,
    Shared,
    LinkLocal,
    Ula,
    Internet,
    Refused;

    /** True for the classes that count as "home network" under the `AlertOutput` policy. */
    val isLocal: Boolean
        get() = this == Private || this == Shared || this == LinkLocal || this == Ula

    companion object {
        fun of(address: InetAddress): AddressClass = Refused // red: table not implemented
    }
}
