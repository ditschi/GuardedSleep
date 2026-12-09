package org.guardedsleep.app.acceptance

import org.guardedsleep.app.fixtures.TestPhones
import org.guardedsleep.app.pairing.RolePairings
import org.guardedsleep.app.ui.model.ConnectionCap
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.RoleCaps
import org.junit.After
import org.junit.Before
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/**
 * Smoke test of the fixtures for several parent phones (`baby-hub-five-parents` 1.1): three parent
 * phones, each with its own seed and storage, pair with one baby phone whose cap is raised for this
 * test. Only the pairing is asserted; how many of them the hub connects at once is the business of
 * the later slices.
 */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class SeveralParentPhonesSmokeTest {
    @get:Rule val tmp = TemporaryFolder()
    private var phones: TestPhones? = null

    @Before
    fun grantMicrophone() {
        org.robolectric.Shadows.shadowOf(
                androidx.test.core.app.ApplicationProvider.getApplicationContext<
                    android.app.Application
                >()
            )
            .grantPermissions(android.Manifest.permission.RECORD_AUDIO)
    }

    @After fun tearDown() = phones?.close() ?: Unit

    @Test
    fun threeParentPhonesPairWithOneBabyPhoneUnderARaisedCap() {
        val raised = RoleCaps(RolePairings.CAPS.parent, ConnectionCap(3))
        val phones = TestPhones.create(tmp.newFolder("phones"), parentCount = 3, caps = raised)
        this.phones = phones
        phones.baby.completePermissionsIntro()
        phones.baby.chooseRole(Role.BABY)
        phones.parents.forEach {
            it.completePermissionsIntro()
            it.chooseRole(Role.PARENT)
        }

        phones.parents.forEach { parent ->
            phones.baby.setUpNewDevices(Role.BABY)
            val code = checkNotNull(phones.baby.pairing.value?.codePayload) { "no invite" }
            parent.submitPairingCode(code)
            phones.advance(PAIRING_WINDOW_MS)
        }

        check(phones.storedPairingsOf(Role.BABY) == 3) {
            "the baby stored ${phones.storedPairingsOf(Role.BABY)} pairings, not 3"
        }
        check(phones.baby.app.value.connectionCaps.baby.count == 3) {
            "the raised cap is not shown"
        }
        phones.parents.forEach {
            check(it.app.value.connections.size == 1) { "a parent phone lists no connection" }
        }
    }

    private companion object {
        const val PAIRING_WINDOW_MS = 30_000L
    }
}
