package org.guardedsleep.app.ui

import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.toArgb
import androidx.compose.ui.graphics.toPixelMap
import androidx.compose.ui.semantics.SemanticsNode
import androidx.compose.ui.semantics.SemanticsProperties
import androidx.compose.ui.semantics.getOrNull
import androidx.compose.ui.test.SemanticsNodeInteraction
import androidx.compose.ui.test.captureToImage

/** The colour most pixels of the node have (text and icons are few). */
internal fun SemanticsNodeInteraction.dominantColor(): Color {
    val image = captureToImage().toPixelMap()
    val counts = HashMap<Int, Int>()
    for (x in 0 until image.width) {
        for (y in 0 until image.height) counts.merge(image[x, y].toArgb(), 1, Int::plus)
    }
    return Color(counts.maxByOrNull { it.value }?.key ?: 0)
}

/** Whether any pixel of the node has exactly this colour. */
internal fun SemanticsNodeInteraction.hasPixel(color: Color): Boolean {
    val image = captureToImage().toPixelMap()
    val wanted = color.toArgb()
    return (0 until image.width).any { x ->
        (0 until image.height).any { y -> image[x, y].toArgb() == wanted }
    }
}

/** Every text, editable text and content description below the nodes, in the unmerged tree. */
internal fun allTextsBelow(roots: List<SemanticsNode>): List<String> {
    val out = mutableListOf<String>()
    fun walk(n: SemanticsNode) {
        n.config.getOrNull(SemanticsProperties.Text)?.forEach { out += it.text }
        n.config.getOrNull(SemanticsProperties.EditableText)?.let { out += it.text }
        n.config.getOrNull(SemanticsProperties.ContentDescription)?.let { out += it }
        n.children.forEach(::walk)
    }
    roots.forEach(::walk)
    return out
}
