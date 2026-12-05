package org.guardedsleep.app

import kotlinx.coroutines.ExperimentalCoroutinesApi
import kotlinx.coroutines.flow.MutableStateFlow
import kotlinx.coroutines.launch
import kotlinx.coroutines.test.UnconfinedTestDispatcher
import kotlinx.coroutines.test.runTest
import org.guardedsleep.app.service.StatusInput
import org.guardedsleep.app.service.statusUpdates
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.LinkUi
import org.junit.Assert.assertEquals
import org.junit.Test

/** The foreground notification is rebuilt from the link state and the dev reminder together. */
@OptIn(ExperimentalCoroutinesApi::class)
class StatusUpdatesTest {
    private val connected = LinkUi(phase = LinkPhase.CONNECTED)
    private val reconnecting = LinkUi(phase = LinkPhase.RECONNECTING)

    @Test
    fun aStatusUpdateAfterAReminderToggleKeepsTheLine() =
        runTest(UnconfinedTestDispatcher()) {
            // spec: sound-classification/reminder-line-while-classifying
            val link = MutableStateFlow(connected)
            val reminder = MutableStateFlow(false)
            val seen = mutableListOf<StatusInput>()
            val job = launch { statusUpdates(link, reminder).collect { seen += it } }
            reminder.value = true
            link.value = reconnecting
            job.cancel()
            assertEquals(true, seen.last().reminder)
            assertEquals(LinkPhase.RECONNECTING, seen.last().link.phase)
        }

    @Test
    fun aReminderToggleKeepsTheCurrentLinkState() =
        runTest(UnconfinedTestDispatcher()) {
            val link = MutableStateFlow(reconnecting)
            val reminder = MutableStateFlow(false)
            val seen = mutableListOf<StatusInput>()
            val job = launch { statusUpdates(link, reminder).collect { seen += it } }
            reminder.value = true
            job.cancel()
            assertEquals(LinkPhase.RECONNECTING, seen.last().link.phase)
            assertEquals(true, seen.last().reminder)
        }
}
