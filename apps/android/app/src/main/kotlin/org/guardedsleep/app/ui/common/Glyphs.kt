package org.guardedsleep.app.ui.common

import androidx.compose.foundation.Canvas
import androidx.compose.foundation.layout.size
import androidx.compose.runtime.Composable
import androidx.compose.ui.Modifier
import androidx.compose.ui.geometry.CornerRadius
import androidx.compose.ui.geometry.Offset
import androidx.compose.ui.geometry.Rect
import androidx.compose.ui.geometry.Size
import androidx.compose.ui.graphics.Color
import androidx.compose.ui.graphics.Matrix
import androidx.compose.ui.graphics.Path
import androidx.compose.ui.graphics.PathOperation
import androidx.compose.ui.graphics.StrokeCap
import androidx.compose.ui.graphics.StrokeJoin
import androidx.compose.ui.graphics.drawscope.DrawScope
import androidx.compose.ui.graphics.drawscope.DrawStyle
import androidx.compose.ui.graphics.drawscope.Fill
import androidx.compose.ui.graphics.drawscope.Stroke
import androidx.compose.ui.graphics.vector.PathNode
import androidx.compose.ui.graphics.vector.PathParser
import androidx.compose.ui.unit.Dp
import androidx.compose.ui.unit.dp

/**
 * Small hand-drawn symbol set (no icon dependency). Colour is never the only carrier of state, so
 * each state uses one of these next to its text (alpha-ux-flows §6.1). Glyphs are decorative; the
 * adjacent text is the accessible name.
 */
enum class Glyph {
    LINK,
    BROKEN_LINK,
    REFRESH,
    PAUSE,
    MOON,
    BELL,
    QUESTION,
    CHECK,
    CROSS,
    EXCLAIM,
    HEADPHONES,
    LOCK,
    MIC,
    BATTERY,
    DOTS,
    BACK,
    GEAR,
    WAVE,
    ZZ,
    STOP,
    BOLT,
    CHEVRON,
    SHIELD,
    PENCIL,
    TRASH,
    STAR,
    STAR_OUTLINE,
    PLUS,
    GLOBE,
}

@Composable
fun GlyphIcon(glyph: Glyph, tint: Color, modifier: Modifier = Modifier, size: Dp = 24.dp) {
    Canvas(modifier.size(size)) { drawGlyph(glyph, tint) }
}

private fun DrawScope.drawGlyph(g: Glyph, c: Color) {
    GlyphDrawers.getValue(g)(GlyphPen(this, c))
}

/** One drawing method per glyph, looked up by [drawGlyph]. */
private val GlyphDrawers: Map<Glyph, GlyphPen.() -> Unit> =
    mapOf(
        Glyph.LINK to GlyphPen::link,
        Glyph.BROKEN_LINK to GlyphPen::brokenLink,
        Glyph.REFRESH to GlyphPen::refresh,
        Glyph.PAUSE to GlyphPen::pause,
        Glyph.MOON to GlyphPen::moon,
        Glyph.BELL to GlyphPen::bell,
        Glyph.QUESTION to GlyphPen::question,
        Glyph.CHECK to GlyphPen::check,
        Glyph.CROSS to GlyphPen::cross,
        Glyph.EXCLAIM to GlyphPen::exclaim,
        Glyph.HEADPHONES to GlyphPen::headphones,
        Glyph.LOCK to GlyphPen::lock,
        Glyph.MIC to GlyphPen::mic,
        Glyph.BATTERY to GlyphPen::battery,
        Glyph.DOTS to GlyphPen::dots,
        Glyph.BACK to GlyphPen::back,
        Glyph.GEAR to GlyphPen::gear,
        Glyph.WAVE to GlyphPen::wave,
        Glyph.ZZ to GlyphPen::zz,
        Glyph.STOP to GlyphPen::stop,
        Glyph.BOLT to GlyphPen::bolt,
        Glyph.CHEVRON to GlyphPen::chevron,
        Glyph.SHIELD to GlyphPen::shield,
        Glyph.PENCIL to GlyphPen::pencil,
        Glyph.TRASH to GlyphPen::trash,
        Glyph.STAR to GlyphPen::star,
        Glyph.STAR_OUTLINE to GlyphPen::starOutline,
        Glyph.PLUS to GlyphPen::plus,
        Glyph.GLOBE to GlyphPen::globe,
    )

private const val STAR_PATH =
    "M12 3 L14.6 9 L21 9.6 L16.2 13.9 L17.6 20.2 L12 17 L6.4 20.2 L7.8 13.9 L3 9.6 L9.4 9 Z"

private const val GLOBE_PATH =
    "M12 21a9 9 0 1 0 0-18a9 9 0 0 0 0 18z " +
        "M12 3c2.5 2.4 3.8 5.5 3.8 9s-1.3 6.6-3.8 9c-2.5-2.4-3.8-5.5-3.8-9s1.3-6.6 3.8-9z M3 12h18"

/** Parsed path data per SVG path string, so a draw does not parse again. */
private val parsedNodes = HashMap<String, List<PathNode>>()

/**
 * The 24-unit grid the glyphs are drawn on, scaled to the canvas: [u] is one grid unit and [sw] the
 * default stroke width. Points and sizes are given in grid units.
 */
private class GlyphPen(scope: DrawScope, private val c: Color) : DrawScope by scope {
    private val u = size.minDimension / 24f
    private val sw = 2f * u
    private val st = Stroke(width = sw, cap = StrokeCap.Round, join = StrokeJoin.Round)
    private val heavy = Stroke(width = 2.6f * u, cap = StrokeCap.Round, join = StrokeJoin.Round)

    private fun round(at: Offset, box: Size, corner: Float, outline: Boolean = false) =
        drawRoundRect(
            c,
            at * u,
            box * u,
            CornerRadius(corner * u),
            style = if (outline) st else Fill,
        )

    private fun line(from: Offset, to: Offset, width: Float = 2f) =
        drawLine(c, from * u, to * u, width * u, StrokeCap.Round)

    /** An arc from the first to the last of [degrees], clockwise from 3 o'clock. */
    private fun arc(degrees: ClosedFloatingPointRange<Float>, at: Offset, box: Size) =
        drawArc(
            c,
            degrees.start,
            degrees.endInclusive - degrees.start,
            false,
            at * u,
            box * u,
            style = st,
        )

    private fun dot(radius: Float, at: Offset) = drawCircle(c, radius * u, at * u)

    /** An SVG path string in grid units, drawn with [style]. */
    private fun outline(d: String, style: DrawStyle) {
        val path =
            PathParser()
                .addPathNodes(parsedNodes.getOrPut(d) { PathParser().parsePathString(d).toNodes() })
                .toPath()
                .apply {
                    transform(Matrix().apply { scale(u, u) })
                }
        drawPath(path, c, style = style)
    }

    fun link() {
        round(Offset(2f, 8f), Size(12f, 8f), 4f, outline = true)
        round(Offset(10f, 8f), Size(12f, 8f), 4f, outline = true)
    }

    fun brokenLink() {
        round(Offset(1.5f, 9f), Size(9f, 6f), 3f, outline = true)
        round(Offset(13.5f, 9f), Size(9f, 6f), 3f, outline = true)
        line(Offset(12f, 4f), Offset(12f, 7f))
        line(Offset(12f, 17f), Offset(12f, 20f))
    }

    fun refresh() {
        arc(40f..330f, Offset(4f, 4f), Size(16f, 16f))
        val tip = Offset(19.2f, 6.8f)
        line(tip, Offset(19.8f, 2.5f))
        line(tip, Offset(15.5f, 7.3f))
    }

    fun pause() {
        round(Offset(6f, 5f), Size(4f, 14f), 1f)
        round(Offset(14f, 5f), Size(4f, 14f), 1f)
    }

    fun moon() {
        val a = Path().apply { addOval(Rect(Offset(4f, 3f) * u, Size(16f, 18f) * u)) }
        val b = Path().apply { addOval(Rect(Offset(10f, 1f) * u, Size(14f, 16f) * u)) }
        drawPath(Path.combine(PathOperation.Difference, a, b), c)
    }

    fun gear() {
        val ring = Path()
        GearGeometry.outline().forEachIndexed { i, (x, y) ->
            if (i == 0) ring.moveTo(x * u, y * u) else ring.lineTo(x * u, y * u)
        }
        ring.close()
        val hub =
            Path().apply {
                addOval(Rect(Offset(12f, 12f) * u, GearGeometry.HUB_RADIUS * u))
            }
        drawPath(Path.combine(PathOperation.Difference, ring, hub), c)
    }

    /** The default-role mark: filled when the role opens first, outline when a tap makes it so. */
    fun star() = outline(STAR_PATH, Fill)

    fun starOutline() = outline(STAR_PATH, st)

    fun bell() {
        outline("M6 17 L6 11 C6 6 18 6 18 11 L18 17 Z", st)
        line(Offset(4f, 17f), Offset(20f, 17f))
        arc(0f..180f, Offset(9.5f, 17.5f), Size(5f, 4f))
    }

    fun question() {
        arc(180f..400f, Offset(7.5f, 3.5f), Size(9f, 9f))
        line(Offset(12f, 12f), Offset(12f, 15f))
        dot(1.2f, Offset(12f, 19.5f))
    }

    fun check() = outline("M4 12.5 L10 18 L20 6", heavy)

    fun plus() {
        line(Offset(12f, 5f), Offset(12f, 19f), 2.6f)
        line(Offset(5f, 12f), Offset(19f, 12f), 2.6f)
    }

    /** The language row: a circle, one meridian ellipse and the equator. */
    fun globe() = outline(GLOBE_PATH, st)

    fun cross() {
        line(Offset(6f, 6f), Offset(18f, 18f), 2.6f)
        line(Offset(18f, 6f), Offset(6f, 18f), 2.6f)
    }

    fun exclaim() {
        line(Offset(12f, 4f), Offset(12f, 14f), 3f)
        dot(1.8f, Offset(12f, 19f))
    }

    fun headphones() {
        arc(180f..360f, Offset(4f, 4f), Size(16f, 16f))
        round(Offset(3f, 12f), Size(4f, 7f), 2f)
        round(Offset(17f, 12f), Size(4f, 7f), 2f)
    }

    fun lock() {
        round(Offset(5f, 11f), Size(14f, 10f), 2f)
        arc(180f..360f, Offset(8f, 3f), Size(8f, 10f))
    }

    fun mic() {
        round(Offset(9f, 2f), Size(6f, 12f), 3f)
        arc(0f..180f, Offset(5f, 6f), Size(14f, 12f))
        line(Offset(12f, 18f), Offset(12f, 22f))
    }

    fun battery() {
        round(Offset(2f, 7f), Size(18f, 10f), 2f, outline = true)
        round(Offset(20.5f, 10.5f), Size(2f, 3f), 0.5f)
        round(Offset(4.5f, 9.5f), Size(8f, 5f), 1f)
    }

    fun dots() {
        for (y in listOf(5f, 12f, 19f)) dot(2f, Offset(12f, y))
    }

    fun back() = outline("M14 5 L7 12 L14 19", heavy)

    fun chevron() = outline("M10 5 L17 12 L10 19", heavy)

    fun wave() {
        val hs = listOf(6f, 12f, 18f, 12f, 6f)
        hs.forEachIndexed { i, h ->
            val x = 3.5f + i * 4.25f
            line(Offset(x, 12f - h / 2), Offset(x, 12f + h / 2), 2.6f)
        }
    }

    fun bolt() = outline("M13 2.5 L5.5 13.5 L11.5 13.5 L10.5 21.5 L18.5 10 L12.5 10 Z", Fill)

    fun shield() = outline("M12 3 L19 6 L19 12 C19 16 16 19.5 12 21 C8 19.5 5 16 5 12 L5 6 Z", st)

    fun pencil() = outline("M5 19 L6 15 L16 5 L19 8 L9 18 Z M14 7 L17 10", st)

    fun trash() {
        outline("M5 7 L19 7 M9 7 L9 4 L15 4 L15 7 M7 7 L8 20 L16 20 L17 7", st)
        line(Offset(10f, 11f), Offset(10f, 16f), 1.6f)
        line(Offset(14f, 11f), Offset(14f, 16f), 1.6f)
    }

    fun stop() = round(Offset(5f, 5f), Size(14f, 14f), 2.5f)

    fun zz() = outline("M4 5 L12 5 L4 13 L12 13 M13 14 L20 14 L13 21 L20 21", st)
}
