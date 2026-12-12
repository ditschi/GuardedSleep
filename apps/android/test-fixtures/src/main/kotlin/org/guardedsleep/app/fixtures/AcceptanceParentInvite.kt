package org.guardedsleep.app.fixtures

import org.guardedsleep.app.ui.model.InviteEntryUi
import org.guardedsleep.app.ui.model.InviteRefusalUi
import org.guardedsleep.app.ui.model.InviteUi

/**
 * Acceptance verbs of the `parent-invite` capability (a manager parent device that invites another
 * parent device from the monitor). Adding a verb for it touches this file and
 * `openspec/glossary/parent-invite.md` only.
 */
interface ParentInviteVerbs : DeviceContext {
    /** The manager asks to invite a parent device; the platform checks the lock at this moment. */
    fun asksToInviteAParent() = me.requestInvite()

    /** The manager ends the invite (Cancel, or the screen leaves the front). */
    fun cancelsTheInvite() = me.cancelInvite()

    /** The manager answers the "wants to join" question. */
    fun answersTheInvite(accept: Boolean) = me.confirmInvite(accept)

    /** The monitor offers [entry] for "Invite a parent device". */
    fun seesInviteEntry(entry: InviteEntryUi) =
        check(me.parent.value.inviteEntry == entry) {
            "$role offers ${me.parent.value.inviteEntry}, not $entry"
        }

    /** The device shows an invite code to scan. */
    fun seesInviteCode() =
        check(me.parent.value.invite is InviteUi.Showing) {
            "$role shows no invite code (${me.parent.value.invite})"
        }

    /** The device shows no invite screen at all. */
    fun seesNoInviteScreen() =
        check(me.parent.value.invite == null) { "$role still shows ${me.parent.value.invite}" }

    /** The device asks whether [name] may join, with its check code [check]. */
    fun seesJoinQuestion(name: String, check: String) =
        check(me.parent.value.invite == InviteUi.Joined(name, check)) {
            "$role shows ${me.parent.value.invite}, not a join question for $name"
        }

    /** The device tells the inviter [reason] in plain words. */
    fun seesInviteRefusal(reason: InviteRefusalUi) =
        check(me.parent.value.invite == InviteUi.Refused(reason)) {
            "$role shows ${me.parent.value.invite}, not the refusal $reason"
        }
}
