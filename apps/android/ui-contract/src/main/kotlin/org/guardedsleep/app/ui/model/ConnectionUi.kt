package org.guardedsleep.app.ui.model

/**
 * One saved connection (pairing) of the session role. The name is local and private: it is not part
 * of [toString], so it never reaches a log.
 */
data class ConnectionUi(
    /** The stable local id of the pairing. */
    val id: ConnectionId,
    /** The connection name; null while there is none (the UI shows a numbered default). */
    val name: String?,
    val isDefault: Boolean,
    /** This is the connection monitoring uses (or will use) in this session. */
    val selected: Boolean,
    /**
     * The local day (epoch day) of the last verified session, already clamped by the platform; null
     * reads "Never used". Not part of [toString].
     */
    val lastUsedDay: Int? = null,
    /**
     * The baby hub has a verified link to this parent device right now; it cannot be forgotten then
     * (`baby-hub-five-parents` §5). False on the parent side.
     */
    val connected: Boolean = false,
    /**
     * Baby side: this parent device may remove parent devices that are not connected
     * (`parent-manager-role`). False on the parent side.
     */
    val manager: Boolean = false,
    /**
     * Baby side, while monitoring: what the hub says about this parent device (the core decides,
     * `baby-parent-devices-list`). Null outside a baby session and on the parent side.
     */
    val status: ParentDeviceStatus? = null,
    /**
     * Baby side: when this parent device was added during monitoring (wall-clock epoch ms), for the
     * row's "Added today at" line; null for any other pairing. Not part of [toString].
     */
    val addedAtMs: Long? = null,
) {
    override fun toString(): String =
        "ConnectionUi(id=$id, isDefault=$isDefault, selected=$selected, status=$status)"

    companion object {
        /** The longest connection name, counted in code points (`pairing` spec: 1 to 30). */
        const val MAX_NAME_LENGTH = 30
    }
}
