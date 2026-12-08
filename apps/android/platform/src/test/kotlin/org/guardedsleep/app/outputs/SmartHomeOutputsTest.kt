package org.guardedsleep.app.outputs

import java.io.File
import java.net.InetAddress
import okhttp3.Dns
import org.guardedsleep.app.fixtures.FakeCipher
import org.guardedsleep.app.fixtures.ManualScheduler
import org.guardedsleep.app.net.GuardedConnections
import org.guardedsleep.app.ui.model.MqttEntry
import org.guardedsleep.app.ui.model.SmartHomeRefusal
import org.guardedsleep.app.ui.model.SmartHomeSaveResult
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Rule
import org.junit.Test
import org.junit.rules.TemporaryFolder
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The save rules of Settings › Smart home: the policy of D2 and the warning once per new host. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [34])
class SmartHomeOutputsTest {
    @get:Rule val tmp = TemporaryFolder()
    private val clock = ManualScheduler()
    private val internet = Dns { listOf(InetAddress.getByName("93.184.216.34")) }
    private val broker = "broker.example.org"

    private fun store() =
        OutputSettingsStore(File(tmp.root, OutputSettingsStore.FILE_NAME), FakeCipher())

    private fun outputs() =
        SmartHomeOutputs(
            store(),
            GuardedConnections(),
            clock.executor(),
            clock,
            OutputHealth(),
            { "install" },
            internet,
        )

    private val entry = MqttEntry(host = broker, port = 8883, tls = true)

    @Test
    fun anInternetBrokerNeedsTheWarningOnceAndIsThenSavedWithoutIt() {
        val out = outputs()
        assertEquals(SmartHomeSaveResult.NeedsWarning(broker), out.saveMqtt(entry, null))
        assertEquals(null, out.saved().mqtt)
        assertEquals(SmartHomeSaveResult.Saved, out.saveMqtt(entry, ConfirmedHost(broker)))
        assertEquals(broker, out.saved().mqtt?.host)
        assertEquals(
            "the confirmation is remembered",
            SmartHomeSaveResult.Saved,
            out.saveMqtt(entry.copy(prefix = "home"), null),
        )
    }

    @Test
    fun aDifferentNewHostNeedsItsOwnConfirmation() {
        val out = outputs()
        out.saveMqtt(entry, ConfirmedHost(broker))
        assertEquals(
            SmartHomeSaveResult.NeedsWarning("other.example.org"),
            out.saveMqtt(entry.copy(host = "other.example.org"), ConfirmedHost(broker)),
        )
    }

    @Test
    fun anInternetBrokerInClearIsRefused() {
        assertEquals(
            SmartHomeSaveResult.Refused(SmartHomeRefusal.INTERNET_IN_CLEAR),
            outputs().saveMqtt(entry.copy(tls = false, port = 1883), ConfirmedHost(broker)),
        )
    }

    @Test
    fun anInvalidPortOrPrefixIsRefusedAsInvalid() {
        val out = outputs()
        val invalid = SmartHomeSaveResult.Refused(SmartHomeRefusal.INVALID_ADDRESS)
        assertEquals(invalid, out.saveMqtt(entry.copy(port = 0), null))
        assertEquals(invalid, out.saveMqtt(entry.copy(prefix = "a/#"), null))
    }

    @Test
    fun theWebhookFollowsTheSameWarningRule() {
        val out = outputs()
        val url = "https://$broker/hook"
        assertEquals(SmartHomeSaveResult.NeedsWarning(broker), out.saveWebhook(url, null))
        assertEquals(SmartHomeSaveResult.Saved, out.saveWebhook(url, ConfirmedHost(broker)))
        assertEquals(url, out.saved().webhookUrl)
        out.clear(org.guardedsleep.app.ui.model.SmartHomeTarget.WEBHOOK)
        assertEquals(null, out.saved().webhookUrl)
        assertTrue(out.sendTests().isEmpty())
    }

    @Test
    fun theSavedBrokerNeverCarriesItsPassword() {
        val out = outputs()
        out.saveMqtt(entry.copy(password = "pw"), ConfirmedHost(broker))
        assertEquals("", out.saved().mqtt?.password)
        assertTrue(out.saved().mqttPasswordSaved)
    }
}
