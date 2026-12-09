package org.guardedsleep.app

import org.guardedsleep.app.config.PublicLists
import org.guardedsleep.app.pairing.StoredMailbox
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** `alpha-connection-model` 5.3: what the contract says about the project server. */
class LinkConnectionDisclosureTest : LinkHarness() {
    @Test
    fun theOperatorComesFromTheGeneratedListWhenTheProjectServerIsInUse() {
        val parent = unit("disc", Role.PARENT)
        parent.controller.updateSettings { it.copy(signalingUrls = listOf(projectUrl)) }
        val server = parent.controller.app.value.projectServer
        assertEquals(PublicLists.projectServer.operator, server?.operator)
        assertEquals(PublicLists.projectServer.country, server?.country)
        assertEquals(PublicLists.projectServer.privacyPolicy, server?.privacyPolicy)
        assertEquals(PublicLists.projectServer.imprint, server?.imprint)
    }

    @Test
    fun noOperatorWithoutTheProjectServerInTheListOrWithTheSwitchOn() {
        val parent = unit("nodisc", Role.PARENT)
        parent.controller.updateSettings { it.copy(signalingUrls = listOf("wss://own.example")) }
        assertNull(parent.controller.app.value.projectServer)
        parent.controller.updateSettings {
            it.copy(signalingUrls = listOf(projectUrl), onlyLocal = true)
        }
        assertNull(parent.controller.app.value.projectServer)
    }

    @Test
    fun thePeerHintNeedsTheSwitchOnAndAPairingThatNamesTheProjectServer() {
        val parent = unit("hint", Role.PARENT)
        seedRecord(parent, listOf(StoredMailbox("relay", projectUrl)))
        parent.controller.updateSettings { it.copy(advancedEnabled = true) }
        assertFalse(parent.controller.app.value.onlyLocalPeerHint)
        parent.controller.updateSettings { it.copy(onlyLocal = true) }
        assertTrue(parent.controller.app.value.onlyLocalPeerHint)
    }

    @Test
    fun noPeerHintWhenThePairingHasOnlyOwnMailboxes() {
        val parent = unit("nohint", Role.PARENT)
        seedRecord(parent, listOf(StoredMailbox("relay", "wss://own.example")))
        parent.controller.updateSettings { it.copy(onlyLocal = true) }
        assertFalse(parent.controller.app.value.onlyLocalPeerHint)
    }
}
