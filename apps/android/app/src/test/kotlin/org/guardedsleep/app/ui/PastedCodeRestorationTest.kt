package org.guardedsleep.app.ui

import androidx.compose.runtime.CompositionLocalProvider
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.test.junit4.StateRestorationTester
import androidx.compose.ui.test.junit4.createComposeRule
import androidx.compose.ui.test.onNodeWithTag
import androidx.compose.ui.test.performTextInput
import org.guardedsleep.app.ui.common.LocalUiEnv
import org.guardedsleep.app.ui.screens.PairParentScreen
import org.junit.Assert.assertEquals
import org.junit.Rule
import org.junit.Test
import org.junit.runner.RunWith
import org.robolectric.RobolectricTestRunner
import org.robolectric.annotation.Config

/** The pasted invite is a secret: it must not come back through saved instance state. */
@RunWith(RobolectricTestRunner::class)
@Config(sdk = [35])
class PastedCodeRestorationTest {
    @get:Rule val rule = createComposeRule()

    private fun fieldText() =
        rule
            .onNodeWithTag("parent_pair_paste_field")
            .fetchSemanticsNode()
            .config[SemanticsProperties.EditableText]
            .text

    // spec: pairing/pasted-code-in-the-ui
    @Test
    fun aPastedCodeIsNotRestoredAfterTheActivityIsRecreated() {
        val code = """{"v":4,"k":"secret"}"""
        val restoration = StateRestorationTester(rule)
        val c = FakeAppController(app = noConnectionsApp)
        restoration.setContent {
            // Camera denied: the paste view is the one on screen.
            CompositionLocalProvider(LocalUiEnv provides TestEnv.copy(cameraGranted = false)) {
                PairParentScreen(c)
            }
        }
        rule.onNodeWithTag("parent_pair_paste_field").performTextInput(code)
        assertEquals(code, fieldText())
        restoration.emulateSavedInstanceStateRestore()
        assertEquals("", fieldText())
    }
}
