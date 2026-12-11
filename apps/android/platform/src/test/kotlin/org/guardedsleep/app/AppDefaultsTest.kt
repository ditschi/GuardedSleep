package org.guardedsleep.app

import org.guardedsleep.app.config.AppDefaults
import org.guardedsleep.app.config.PublicLists
import org.junit.Assert.assertEquals
import org.junit.Test

/** The default mailbox list, the release flag of alpha-connection-model task 5.3. */
class AppDefaultsTest {
    private fun server(live: Boolean) =
        PublicLists.projectServer.copy(host = "gs.example", path = "/signaling", live = live)

    @Test
    fun aLiveProjectServerIsTheDefaultMailboxInEveryBuild() {
        assertEquals(
            listOf("wss://gs.example/signaling"),
            AppDefaults.defaultSignalingUrls(server(live = true)),
        )
        // The real data entry is live, so a release build has it on too (no debug check left).
        assertEquals(
            listOf("wss://${PublicLists.projectServer.host}${PublicLists.projectServer.path}"),
            AppDefaults.signalingUrls,
        )
    }

    @Test
    fun aPendingProjectServerIsNeverADefault() {
        assertEquals(emptyList<String>(), AppDefaults.defaultSignalingUrls(server(live = false)))
    }
}
