package org.guardedsleep.app.acceptance

import android.Manifest
import android.app.Application
import androidx.test.core.app.ApplicationProvider
import java.io.File
import kotlin.time.Duration.Companion.minutes
import org.guardedsleep.app.fixtures.Acceptance
import org.guardedsleep.app.fixtures.AcceptanceDevice
import org.guardedsleep.app.ui.model.LinkPhase
import org.robolectric.Shadows

/**
 * A paired and connected world whose setup checklist reads the real permission state, as in the
 * journeys: the microphone is granted before the phones start. The phones live in [phones].
 */
internal fun pairedAndConnectedWithMicrophone(phones: File): Acceptance {
    Shadows.shadowOf(ApplicationProvider.getApplicationContext<Application>())
        .grantPermissions(Manifest.permission.RECORD_AUDIO)
    return Acceptance.pairedAndConnected(phones.also { it.mkdirs() })
}

/**
 * The baby device starts the night afresh. The pairing sessions ended on purpose, so [parents] tap
 * Start again and connect.
 */
internal fun Acceptance.babyStartsTheNightAfresh(parents: List<AcceptanceDevice>) {
    baby.stops()
    baby.starts()
    parents.forEach {
        it.stops()
        it.starts()
    }
    parents.forEach { it.eventuallySees(LinkPhase.CONNECTED, within = 2.minutes) }
}
