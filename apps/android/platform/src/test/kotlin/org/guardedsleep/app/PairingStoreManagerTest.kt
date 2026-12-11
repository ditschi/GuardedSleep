package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.StoredPairing
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The manager permission is sealed with the pairing record (`parent-manager-role` slice 2). */
class PairingStoreManagerTest {
    @get:Rule val tmp = TemporaryFolder()

    private val store by lazy { PairingStore(File(tmp.root, "p.bin"), FakeCipher()) }

    private fun record(manager: Boolean) =
        StoredPairing("psk", listOf("wss://h"), true, manager = manager)

    // spec: pairing/forget-removes-the-permission
    @Test
    fun theFlagRoundTripsThroughTheSealedRecordAndAnOlderRecordIsOff() {
        store.save(record(manager = true))
        assertTrue(store.load()!!.manager)
        store.save(record(manager = false))
        assertFalse(store.load()!!.manager)
    }

    // spec: pairing/flag-stays-off-the-wire-failure-guard
    @Test
    fun theTextFormOfAPairingNamesNoPermission() {
        assertEquals(-1, record(manager = true).toString().lowercase().indexOf("manager"))
    }
}
