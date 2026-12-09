package org.guardedsleep.app

import java.io.File
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The Bluetooth copy of `add-watch-and-assistive-alerts` design D5, over the English master
 * catalogue: the state line, the readiness warning and its two fixes. Plain JVM test, key-agnostic
 * where the spec fixes only the wording.
 */
class BluetoothCopyTest {
    private val root = JSONObject(File("../../../locales/en.json").readText())

    private fun leaves(o: JSONObject, path: String = ""): Map<String, String> =
        o.keys()
            .asSequence()
            .flatMap { k ->
                val v = o.get(k)
                if (v is JSONObject) leaves(v, "$path$k.").entries.asSequence()
                else sequenceOf(java.util.AbstractMap.SimpleEntry("$path$k", v.toString()))
            }
            .associate { it.key to it.value }

    private val copy = leaves(root)

    private fun native(vararg path: String): String =
        path.fold(root) { o, k -> o.getJSONObject(k) }.let { it.toString() }

    @Test
    fun theUnnamedBluetoothLineSaysBluetoothDevice() {
        // spec: parent-alerts/bluetooth-device-without-a-name
        assertEquals(
            "Alerts on Bluetooth: Bluetooth device",
            root
                .getJSONObject("native")
                .getJSONObject("ui")
                .getJSONObject("output")
                .getString("lineBluetoothUnnamed"),
        )
    }

    @Test
    fun theReadinessWarningNamesTheOutputAndSaysYouMayMissAlerts() {
        // spec: parent-alerts/readiness-names-the-bluetooth-output
        val text =
            "Alerts play on Bluetooth: {name}. You may miss alerts when it is off or not worn."
        assertTrue("warning text missing", copy.values.any { it == text })
    }

    @Test
    fun theReadinessFixesAreBothOffered() {
        // spec: parent-alerts/readiness-names-the-bluetooth-output
        // The sheet's speaker fix label is this exact key (not the banner's generic "Fix").
        assertEquals(
            "Always on the phone speaker",
            root
                .getJSONObject("native")
                .getJSONObject("ui")
                .getJSONObject("readiness")
                .getJSONObject("fix")
                .getString("bluetoothSpeaker"),
        )
        assertTrue(
            "no fix 'Always on the phone speaker'",
            copy.values.any { it == "Always on the phone speaker" },
        )
        assertTrue("no fix 'Keep Bluetooth'", copy.values.any { it == "Keep Bluetooth" })
    }

    @Test
    fun noCopyCallsABluetoothDeviceAHearingAidOrAsha() {
        // spec: parent-alerts/hearing-aids-shown-by-their-name
        // The wearables description says what the setting does not affect ("Does not affect
        // Bluetooth headphones or hearing aids", owner-confirmed): it does not name an output a
        // hearing aid, which is what the spec forbids. It is the only exempt key.
        val offenders = copy.filter { (k, v) ->
            k != "native.ui.wearables.description" &&
                (v.contains("hearing aid", ignoreCase = true) ||
                    Regex("\\bASHA\\b").containsMatchIn(v))
        }
        assertTrue("copy names hearing aids or ASHA: ${offenders.keys}", offenders.isEmpty())
    }
}
