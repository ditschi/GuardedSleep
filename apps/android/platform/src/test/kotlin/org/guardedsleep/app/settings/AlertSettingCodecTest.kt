package org.guardedsleep.app.settings

import org.guardedsleep.app.ui.model.AlertSettingUi
import org.guardedsleep.app.ui.model.ChannelPlanUi
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test

class AlertSettingCodecTest {
    private val vibrateFirst = AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(true, 60_000))

    @Test
    fun aSettingRoundTripsThroughItsStoredText() {
        assertEquals("1:0:1:60000", AlertSettingCodec.encode(vibrateFirst))
        assertEquals(vibrateFirst, AlertSettingCodec.decode("1:0:1:60000"))
        val noSound = AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(false, 0))
        assertEquals(noSound, AlertSettingCodec.decode(AlertSettingCodec.encode(noSound)))
    }

    @Test
    fun unreadableTextFallsBackToTheCallersDefault() {
        assertNull(AlertSettingCodec.decode(null))
        assertNull(AlertSettingCodec.decode(""))
        assertNull(AlertSettingCodec.decode("1:0:1"))
        assertNull(AlertSettingCodec.decode("2:0:1:0"))
        assertNull(AlertSettingCodec.decode("1:x:1:0"))
        assertNull(AlertSettingCodec.decode("1:-5:1:0"))
    }

    @Test
    fun theAcknowledgedSetRoundTripsAndDropsUnreadableEntries() {
        val noSound = AlertSettingUi(ChannelPlanUi(true, 0), ChannelPlanUi(false, 0))
        val screenOnly = AlertSettingUi(ChannelPlanUi(false, 0), ChannelPlanUi(false, 0))
        val stored = AlertSettingCodec.encodeAll(setOf(noSound, screenOnly))
        assertEquals(setOf(noSound, screenOnly), AlertSettingCodec.decodeAll(stored))
        assertEquals(setOf(noSound), AlertSettingCodec.decodeAll(setOf("1:0:0:0", "junk")))
        assertEquals(emptySet<AlertSettingUi>(), AlertSettingCodec.decodeAll(null))
    }
}
