package org.guardedsleep.app

import java.io.File
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.pairing.LastUsedDay
import org.guardedsleep.app.pairing.PairingStore
import org.guardedsleep.app.pairing.StoredPairing
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder

/** The last used day is optional in the sealed record: old records read as null. */
class PairingStoreLastUsedDayTest {
    @get:Rule val tmp = TemporaryFolder()

    private val store by lazy { PairingStore(File(tmp.root, "p.bin"), FakeCipher()) }

    private fun record(day: Int?) = StoredPairing("psk", listOf("wss://h"), true, lastUsedDay = day)

    @Test
    fun aRecordWithoutTheFieldReadsAsNeverUsed() {
        store.save(record(null))
        assertNull(store.load()!!.lastUsedDay)
    }

    @Test
    fun theDayRoundTripsThroughTheSealedRecord() {
        store.save(record(20_800))
        assertEquals(20_800, store.load()!!.lastUsedDay)
    }

    @Test
    fun aDayBeforeTheProjectEpochReadsAsNeverUsed() {
        store.save(record(5))
        assertNull(store.load()!!.lastUsedDay)
    }

    @Test
    fun theClampDropsDaysTooFarAheadOfToday() {
        assertEquals(20_801, LastUsedDay.clamped(20_801, 20_800))
        assertNull(LastUsedDay.clamped(20_802, 20_800))
        assertNull(LastUsedDay.clamped(null, 20_800))
    }
}
