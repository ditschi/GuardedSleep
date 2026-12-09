package org.guardedsleep.app.journey

import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.layout.boundsInRoot
import androidx.compose.ui.semantics.SemanticsActions
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.text.TextLayoutResult
import org.guardedsleep.app.ui.model.ConnectionId
import org.guardedsleep.app.ui.model.Role
import org.junit.Assert.assertTrue
import org.junit.Test
import org.robolectric.annotation.Config

/**
 * The row at 360 dp width and 200 % font scale (`device-setup/row-fits-a-narrow-screen`): the
 * screen is 720 dp wide so that each of the two phones gets 360 dp; the font scale is the host's.
 */
@Config(sdk = [35], qualifiers = "w720dp-h900dp-xxhdpi")
class ConnectionRowNarrowJourneyTest : JourneyHost() {
    override val fontScale = 2f

    // spec: device-setup/row-fits-a-narrow-screen
    @Test
    fun theNameWrapsAndNoButtonIsClippedOrSmallerThan48dp() {
        val id = homeWithSavedConnections(Role.PARENT, 3).first()
        phones.parent.renameConnection(Role.PARENT, ConnectionId(id), LONG_NAME)
        step(0)
        awaitShown(Device.PARENT, "connection_row_parent_$id")

        val nameNode = node(Device.PARENT, "home_connection_name_parent_$id").fetchSemanticsNode()
        val layout = mutableListOf<TextLayoutResult>()
        nameNode.config.getOrNull(SemanticsActions.GetTextLayoutResult)?.action?.invoke(layout)
        assertTrue("the name wraps onto more than one line", layout.single().lineCount > 1)

        val root = node(Device.PARENT, Device.PARENT.tag).fetchSemanticsNode().boundsInRoot
        val density = 3f // xxhdpi, as in the host's qualifiers
        listOf(
                "connection_rename_button_parent_$id",
                "connection_forget_button_parent_$id",
                "connection_menu_button_parent_$id",
                "home_start_parent_$id",
            )
            .forEach { tag ->
                val bounds = node(Device.PARENT, tag).fetchSemanticsNode().boundsInRoot
                assertTrue("$tag is at least 48 dp wide: $bounds", bounds.width >= 48 * density)
                assertTrue("$tag is at least 48 dp high: $bounds", bounds.height >= 48 * density)
                assertTrue("$tag is inside the screen: $bounds in $root", root.contains(bounds))
            }
    }

    private fun Rect.contains(other: Rect) =
        other.left >= left && other.right <= right && other.top >= top && other.bottom <= bottom

    private companion object {
        const val LONG_NAME = "Grandma and Grandpa's cottage"
    }
}
