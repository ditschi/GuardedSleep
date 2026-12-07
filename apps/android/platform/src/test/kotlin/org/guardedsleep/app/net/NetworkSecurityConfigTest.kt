package org.guardedsleep.app.net

import java.io.File
import org.junit.Assert.assertFalse
import org.junit.Assert.assertTrue
import org.junit.Test

/** Trust stays with the system issuers: a user-installed CA never widens it (design D7). */
class NetworkSecurityConfigTest {
    private val config =
        File("").absoluteFile.parentFile.resolve("app/src/main/res/xml/network_security_config.xml")

    @Test
    fun noUserCertificateAnchors() {
        assertTrue("config not found at ${config.path}", config.isFile)
        assertFalse(
            Regex("""<certificates[^>]*src\s*=\s*"user"""").containsMatchIn(config.readText())
        )
    }
}
