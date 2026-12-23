package org.guardedsleep.app.ui.model

/**
 * What the monitor offers for "Invite a parent device" (`parent-invites-parent`): nothing, the
 * action, the hint to set a screen lock, or the hint that the baby unit is too old to know it.
 */
enum class InviteEntryUi {
    HIDDEN,
    AVAILABLE,
    NEEDS_SCREEN_LOCK,
    NEEDS_UPDATE,
}

/** Why the baby unit made no invite or ended it; plain words only. */
enum class InviteRefusalUi {
    BUSY,
    FULL,
    UNAVAILABLE,
    BURNED,
    EXPIRED,
    UNNAMED,
    UNSUPPORTED,

    /** The baby unit's own invite: a device scanned it and nobody answered in time. */
    UNANSWERED,
}

/**
 * The invite in progress on the inviting device, memory only. The invite text holds the pairing
 * secret: it is shown as a QR code and never copied, shared, logged or stored, so its `toString`
 * says nothing.
 */
sealed interface InviteUi {
    /** The request is out; the baby unit has not answered. */
    data object Requesting : InviteUi

    /** The baby unit made an invite: render [text] as a QR code only. */
    class Showing(val text: String, val shownAtElapsedMs: Long) : InviteUi {
        override fun toString() = "InviteUi.Showing"
    }

    /** A device proved the invite and waits for "Add"; [check] is the code it shows. */
    data class Joined(val deviceName: String, val check: String) : InviteUi

    /** The baby unit refused or ended the invite. */
    data class Refused(val reason: InviteRefusalUi) : InviteUi
}
