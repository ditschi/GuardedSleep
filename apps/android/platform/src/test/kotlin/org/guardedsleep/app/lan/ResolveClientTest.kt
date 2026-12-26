package org.guardedsleep.app.lan

import android.content.Context
import android.net.nsd.NsdManager
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNotSame
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.RuntimeEnvironment
import org.robolectric.annotation.Config

/** The renewal of a stuck client relies on the framework making one `NsdManager` per context. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [29])
class ResolveClientTest {
    @Test
    fun theConfigurationContextGivesAnotherClientThanTheApplication() {
        val app: Context = RuntimeEnvironment.getApplication()
        val fresh = freshNsdManager(app)
        assertNotNull(fresh)
        assertNotSame(app.getSystemService(NsdManager::class.java), fresh)
    }
}
