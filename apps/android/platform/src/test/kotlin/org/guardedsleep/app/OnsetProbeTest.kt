package org.guardedsleep.app

import org.guardedsleep.app.link.OnsetProbe
import org.junit.Assert.assertEquals
import org.junit.Test

class OnsetProbeTest {
    @Test
    fun firesOncePerBurstAfterAQuietGap() {
        val p = OnsetProbe(gapMs = 1_500)
        val hits =
            listOf(
                p.onSample(false, 0),
                p.onSample(true, 100),
                p.onSample(true, 200),
                p.onSample(false, 300),
                p.onSample(true, 1_000),
                p.onSample(true, 2_000),
                p.onSample(true, 4_000),
            )
        assertEquals(listOf(false, true, false, false, false, false, true), hits)
    }
}
