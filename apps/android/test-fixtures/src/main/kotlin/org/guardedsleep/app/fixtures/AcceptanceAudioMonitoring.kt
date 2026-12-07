package org.guardedsleep.app.fixtures

import org.guardedsleep.app.ui.model.ListenMode
import org.guardedsleep.app.ui.model.TalkUi

/**
 * Acceptance verbs of the `audio-monitoring` capability (Listening, talk and room activity). Adding
 * a verb for this capability touches this file and `openspec/glossary/audio-monitoring.md` only.
 */
interface AudioMonitoringVerbs : DeviceContext {
    fun listens() = me.setListen(ListenMode.ON)

    fun talks() = driver.talk(role, pressed = true)

    fun seesRoomActivity() =
        check(me.parent.value.roomActiveSinceWallMs != null) { "$role sees no room activity" }

    fun seesNoRoomActivity() =
        check(me.parent.value.roomActiveSinceWallMs == null) {
            "$role sees room activity since ${me.parent.value.roomActiveSinceWallMs}"
        }

    fun seesTalk(state: TalkUi) =
        check(me.parent.value.talk == state) {
            "$role sees talk ${me.parent.value.talk}, not $state"
        }
}
