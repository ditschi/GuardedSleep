package org.guardedsleep.app

import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredMailbox
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Test

/** Which mailboxes the link controller opens, and the project-server off switch. */
class LinkMailboxTest : LinkHarness() {
    @Test
    fun aRecordWithoutAMailboxSetOpensNoMailboxAndFallsBackToNothing() {
        val parent = unit("nofb", Role.PARENT)
        // Settings and defaults name relays; the record does not, so none is opened.
        parent.controller.updateSettings {
            it.copy(advancedEnabled = true, signalingUrls = listOf("wss://settings.example"))
        }
        seedRecord(parent, emptyList())
        parent.controller.startMonitoring()
        await("the run started") { parent.controller.app.value.monitoring }
        scheduler.advanceBy(600)
        assertEquals(emptyList<String>(), net.openedUrls.toList())
    }

    @Test
    fun theOffSwitchKeepsTheProjectServerOutOfTheOpenedMailboxes() {
        val parent = unit("onlylocal", Role.PARENT)
        parent.controller.updateSettings { it.copy(onlyLocal = true) }
        seedRecord(
            parent,
            listOf(StoredMailbox("relay", projectUrl), StoredMailbox("relay", "wss://own.example")),
        )
        parent.controller.startMonitoring()
        await("the own relay was opened") { net.openedUrls.contains("wss://own.example") }
        scheduler.advanceBy(300)
        assertEquals(listOf("wss://own.example"), net.openedUrls.toList())
    }

    @Test
    fun theOffSwitchOffOpensTheWholeSet() {
        val parent = unit("switchoff", Role.PARENT)
        seedRecord(
            parent,
            listOf(StoredMailbox("relay", projectUrl), StoredMailbox("relay", "wss://own.example")),
        )
        parent.controller.startMonitoring()
        await("both opened") { net.openedUrls.containsAll(listOf(projectUrl, "wss://own.example")) }
    }

    @Test
    fun aProjectEntryInTheInviteAndInTheMailboxUpdateIsIgnoredWithTheOffSwitch() {
        val baby = unit("upd-baby", Role.BABY)
        val parent = unit("upd-parent", Role.PARENT)
        baby.controller.updateSettings {
            it.copy(signalingUrls = listOf(projectUrl, "wss://fake.example"))
        }
        parent.controller.updateSettings { it.copy(onlyLocal = true) }
        baby.controller.startPairing()
        parent.controller.submitPairingCode(baby.controller.pairing.value!!.codePayload!!)
        await("both paired", 8_000) {
            baby.controller.pairing.value?.phase == PairingPhase.PAIRED &&
                parent.controller.pairing.value?.phase == PairingPhase.PAIRED
        }
        await("the parent stores the update") { parent.store.load()!!.mailboxes.isNotEmpty() }
        assertEquals(
            listOf(StoredMailbox("relay", "wss://fake.example")),
            parent.store.load()!!.mailboxes,
        )
        // The baby (switch off) opened the projectUrl mailbox; the parent never did: one open of
        // the
        // projectUrl address is the baby's.
        assertEquals(1, net.openedUrls.count { it == projectUrl })
    }

    @Test
    fun theOffSwitchLeavesTheProjectServerOutOfANewInvite() {
        val baby = unit("invite", Role.BABY)
        baby.controller.updateSettings {
            it.copy(signalingUrls = listOf(projectUrl, "wss://own.example"), onlyLocal = true)
        }
        baby.controller.startPairing()
        val code = baby.controller.pairing.value!!.codePayload!!
        val parsed =
            PairingPayload.parse(code, scheduler.wallMs()) as PairingPayload.Companion.Result.Ok
        assertEquals(listOf("wss://own.example"), parsed.payload.signalingUrls)
        baby.controller.updateSettings { it.copy(onlyLocal = false) }
        baby.controller.startPairing()
        val all =
            PairingPayload.parse(
                baby.controller.pairing.value!!.codePayload!!,
                scheduler.wallMs(),
            ) as PairingPayload.Companion.Result.Ok
        assertEquals(listOf(projectUrl, "wss://own.example"), all.payload.signalingUrls)
    }
}
