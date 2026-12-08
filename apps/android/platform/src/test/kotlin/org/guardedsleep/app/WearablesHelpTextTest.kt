package org.guardedsleep.app

import java.io.File
import org.json.JSONObject
import org.junit.Assert.assertTrue
import org.junit.Test

/**
 * The help text of "Also alert on my watch and wearables" (`add-watch-and-assistive-alerts`,
 * requirement "Help text for paired and assistive devices"): it names no product as tested and says
 * what the spike could not measure. Plain JVM test over the English master catalogue.
 */
class WearablesHelpTextTest {
    /** Every text under `native.ui.wearables`: the title, the help line and the help text. */
    private fun texts(): List<String> {
        val group =
            JSONObject(File("../../../locales/en.json").readText())
                .getJSONObject("native")
                .getJSONObject("ui")
                .getJSONObject("wearables")
        return group.keys().asSequence().map { group.getString(it) }.toList()
    }

    private fun all(): String = texts().joinToString("\n").lowercase()

    // spec: parent-alerts/help-text-names-no-tested-product
    @Test
    fun theHelpTextNamesNoProduct() {
        val named = PRODUCTS.filter { it.lowercase() in all() }
        assertTrue("the help text names products: $named", named.isEmpty())
    }

    // spec: parent-alerts/help-text-names-no-tested-product
    @Test
    fun theHelpTextMentionsFlashNotifications() {
        assertTrue("no line on flash notifications", "flash notifications" in all())
    }

    // spec: parent-alerts/help-text-names-no-tested-product
    @Test
    fun theHelpTextSaysATestAlertOnlyShowsWhetherTheWatchReactsAtAll() {
        assertTrue(
            "no line on what a test alert shows",
            "a test alert only shows whether the watch reacts at all" in all(),
        )
    }

    // spec: parent-alerts/help-text-names-no-tested-product
    @Test
    fun theHelpTextSaysPhoneAppsStillSeeAlertsWhileTheSettingIsOff() {
        assertTrue(
            "no line on phone apps with the setting off",
            "apps on the phone still see alerts while the setting is off" in all(),
        )
    }

    private companion object {
        val PRODUCTS =
            listOf(
                "Galaxy",
                "Garmin",
                "Gadgetbridge",
                "Wear OS",
                "Fitbit",
                "Apple",
                "Pixel Watch",
                "Phonak",
                "Samsung",
                "Huawei",
                "Xiaomi",
                "Amazfit",
                "Withings",
            )
    }
}
