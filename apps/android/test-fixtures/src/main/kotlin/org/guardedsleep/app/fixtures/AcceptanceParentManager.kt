package org.guardedsleep.app.fixtures

import org.guardedsleep.app.ui.model.ManageEntryUi

/**
 * Acceptance verbs of the `parent-manager` capability (a manager parent device that removes other
 * parent devices on the baby unit). Adding a verb for it touches this file and
 * `openspec/glossary/parent-manager.md` only.
 */
interface ParentManagerVerbs : DeviceContext {
    /** The manager opens "Manage places": the baby unit is asked for its list. */
    fun opensManagePlaces() = me.requestManagePlaces()

    /** The manager confirms the removal of the place [id] of the list. */
    fun removesPlace(id: Long) = me.removeParentDevice(id)

    /** The user taps OK on "A parent device was removed". */
    fun okaysTheRemovalNotice() = me.acknowledgeRemovalNotice()

    /** The monitor offers [entry] for "Manage places". */
    fun seesManageEntry(entry: ManageEntryUi) =
        check(me.parent.value.manageEntry == entry) {
            "$role offers ${me.parent.value.manageEntry}, not $entry"
        }

    /** The list names [count] saved parent devices. */
    fun seesPlaces(count: Int) =
        check(me.parent.value.places?.places?.size == count) {
            "$role lists ${me.parent.value.places?.places?.size} places, not $count"
        }

    /** The monitor shows the removal notice for [changes] changes tonight. */
    fun seesRemovalNotice(changes: Int) =
        check(me.parent.value.removalNotice == changes) {
            "$role shows the notice for ${me.parent.value.removalNotice}, not $changes"
        }

    /** No removal notice is showing. */
    fun seesNoRemovalNotice() =
        check(me.parent.value.removalNotice == null) { "$role still shows a removal notice" }
}
