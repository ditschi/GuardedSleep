package org.guardedsleep.app

import org.guardedsleep.app.link.InviteGate
import org.guardedsleep.app.link.InviteLock
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.InviteUi
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role

/** One rig for the baby unit's own invite: a baby unit, parents listening, a tablet that scans. */
abstract class BabyInviteRig : LinkHarness() {
    internal val unlocked =
        object : InviteGate {
            override fun lock() = InviteLock.UNLOCKED

            override fun requestUnlock() = Unit
        }

    /** One baby unit with [saved] saved parent devices; the first [listening] are started. */
    internal class Night(val baby: Unit2, val parents: List<Unit2>)

    internal fun night(saved: Int, listening: Int): Night {
        val baby = unit("baby", Role.BABY, UnitOptions(lan = RecordingLan()))
        (1..saved).forEach {
            baby.pairings
                .store(Role.BABY, ConnectionId("$it"))
                .save(savedPairing(it, "Parent $it", manager = it == 1))
        }
        baby.controller.chooseRole(Role.BABY)
        val parents =
            (1..listening).map {
                unit("parent-$it", Role.PARENT, UnitOptions(inviteGate = unlocked)).also { p ->
                    p.pairings.store(Role.PARENT, ConnectionId("1")).save(savedPairing(it, "Baby"))
                    p.controller.chooseRole(Role.PARENT)
                }
            }
        baby.controller.startMonitoring()
        parents.forEach { it.controller.startMonitoring() }
        parents.forEach {
            await("connected") { it.controller.parent.value.link.phase == LinkPhase.CONNECTED }
        }
        // The baby unit's own hub starts on the runners' first tick, also with nobody listening.
        scheduler.runUntilIdle()
        return Night(baby, parents)
    }

    internal fun Unit2.babyInvite() = controller.baby.value.invite

    /** The baby unit shows its code; the third device scans it and waits for the answer. */
    internal fun scanned(n: Night): Unit2 {
        n.baby.controller.addParentDevice()
        await("the baby unit shows a code") { n.baby.babyInvite() is InviteUi.Showing }
        // The code screen is composed and in front: it tells the core someone is looking.
        n.baby.controller.babyInviteInFront(true)
        val text = (n.baby.babyInvite() as InviteUi.Showing).text
        val tablet = unit("tablet", Role.PARENT, UnitOptions(deviceName = "Grandma's tablet"))
        tablet.controller.submitPairingCode(text)
        await("the baby unit asks") { n.baby.babyInvite() is InviteUi.Joined }
        return tablet
    }

    /**
     * The person at the baby unit taps "Add". The tablet ends up paired when a place is free; with
     * both places held it is saved but waits for a place.
     */
    internal fun addsIt(n: Night, tablet: Unit2, placeFree: Boolean = true) {
        val before = n.baby.pairings.savedIds(Role.BABY).size
        n.baby.controller.answerBabyInvite(true)
        await("the new device is saved") { n.baby.pairings.savedIds(Role.BABY).size == before + 1 }
        if (placeFree) {
            await("tablet paired", 8_000) {
                tablet.controller.pairing.value?.phase == PairingPhase.PAIRED
            }
        }
    }

    internal fun rowStatus(n: Night, place: Int) =
        n.baby.controller.app.value.connections.getOrNull(place - 1)?.status
}
