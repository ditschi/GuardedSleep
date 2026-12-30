package org.guardedsleep.app

import java.util.concurrent.CopyOnWriteArrayList
import java.util.concurrent.atomic.AtomicInteger
import org.guardedsleep.app.fixtures.setTurnServer
import org.guardedsleep.app.link.LinkController
import org.guardedsleep.app.link.TalkGate
import org.guardedsleep.app.link.buildIceConfig
import org.guardedsleep.app.link.inviteUrls
import org.guardedsleep.app.pairing.PairingPayload
import org.guardedsleep.app.pairing.StoredMailbox
import org.guardedsleep.app.pairing.StoredPairing
import org.guardedsleep.app.pairing.TurnCredentials
import org.guardedsleep.app.ui.model.LinkPhase
import org.guardedsleep.app.ui.model.PairingError
import org.guardedsleep.app.ui.model.PairingPhase
import org.guardedsleep.app.ui.model.Role
import org.guardedsleep.app.ui.model.SettingsState
import org.guardedsleep.app.ui.model.TalkPermission
import org.guardedsleep.app.ui.model.TalkUi
import org.guardedsleep.app.ui.model.TalkUnavailable
import org.guardedsleep.app.ui.model.TurnSaveResult
import org.json.JSONObject
import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

/** The link controller: permissions, TURN, mailboxes, talk gate and the pairing flow. */
class LinkControllerTest : LinkHarness() {
    @Test
    fun completingThePermissionIntroMarksItAndTheOnboarding() {
        val c = unit("intro", null).controller
        assertEquals(false, c.app.value.permissionsIntroDone)
        c.completePermissionsIntro()
        assertEquals(true, c.app.value.permissionsIntroDone)
        assertEquals(true, c.app.value.onboardingDone)
    }

    @Test
    fun aBabyStartWithoutTheMicrophoneIsRefusedAndExplainedUntilItIsAllowed() {
        var mic = false
        val gate =
            object : TalkGate {
                override fun micPermission() = mic

                override fun talkAllowed() = true
            }
        val starts = java.util.concurrent.atomic.AtomicInteger()
        val baby = unit("nomic", Role.BABY, UnitOptions(talkGate = gate, hostStarts = starts))
        baby.controller.startMonitoring()
        assertEquals(0, starts.get())
        assertEquals(false, baby.controller.app.value.monitoring)
        assertEquals(true, baby.controller.app.value.microphoneNeeded)
        mic = true
        baby.controller.startMonitoring()
        assertEquals(1, starts.get())
        assertEquals(true, baby.controller.app.value.monitoring)
        assertEquals(false, baby.controller.app.value.microphoneNeeded)
    }

    @Test
    fun aBabyWithoutTheMicrophoneMakesNoCodeAndConnectsToNothing() {
        var mic = false
        val gate =
            object : TalkGate {
                override fun micPermission() = mic

                override fun talkAllowed() = true
            }
        val baby = unit("nomic-pair", Role.BABY, UnitOptions(talkGate = gate))
        baby.controller.startPairing()
        val gated = baby.controller.pairing.value
        assertEquals(PairingPhase.NEEDS_MICROPHONE, gated?.phase)
        assertEquals(null, gated?.codePayload)
        assertEquals(emptyList<String>(), net.openedUrls.toList())
        assertEquals(false, baby.store.exists())
        // Granted: the same call now shows the code.
        mic = true
        baby.controller.startPairing()
        assertEquals(PairingPhase.SHOWING_CODE, baby.controller.pairing.value?.phase)
    }

    @Test
    fun turnServerIsSealedAndMirroredWithoutPassword() {
        val u = unit("turn1", Role.PARENT)
        val c = u.controller
        assertEquals(
            TurnSaveResult.SAVED,
            c.setTurnServer(" turn:h:3478 ", "user", "turn-pw-test-only"),
        )
        assertEquals("turn:h:3478", c.settings.value.turnUrl)
        assertEquals("user", c.settings.value.turnUsername)
        assertTrue(c.settings.value.turnPasswordSaved)
        assertFalse(c.settings.value.toString().contains("turn-pw-test-only"))
        await("sealed") { u.turn.load()?.credential == "turn-pw-test-only" }

        // Empty password with unchanged address and user name keeps the saved one.
        assertEquals(TurnSaveResult.SAVED, c.setTurnServer("turn:h:3478", "user", ""))
        // A changed address needs the password again.
        assertEquals(TurnSaveResult.INVALID_CREDENTIALS, c.setTurnServer("turn:other", "user", ""))
        assertTrue(c.settings.value.turnPasswordSaved)
        assertEquals(TurnSaveResult.INVALID_ADDRESS, c.setTurnServer("stun:x", "", ""))

        // updateSettings cannot write the TURN fields.
        c.updateSettings { it.copy(turnUrl = "turn:evil", turnPasswordSaved = false) }
        assertEquals("turn:h:3478", c.settings.value.turnUrl)
        assertTrue(c.settings.value.turnPasswordSaved)

        assertEquals(TurnSaveResult.CLEARED, c.setTurnServer("", "", ""))
        assertNull(c.settings.value.turnUrl)
        assertFalse(c.settings.value.turnPasswordSaved)
        await("cleared") { u.turn.load() == null }
    }

    @Test
    fun clearTurnServerRemovesTheEntry() {
        val u = unit("turn2", Role.PARENT)
        u.controller.setTurnServer("turn:h", "", "")
        assertEquals("turn:h", u.controller.settings.value.turnUrl)
        u.controller.clearTurnServer()
        assertNull(u.controller.settings.value.turnUrl)
    }

    @Test
    fun iceConfigPrefersDebugLaunchEntryOverStoredOne() {
        val stored = TurnCredentials("turn:stored", "su", "stored-secret-test-only")
        val pending = TurnCredentials("turn:debug", "du", "dp")
        val fromStore = buildIceConfig(null, stored, false)
        assertEquals("turn:stored", fromStore.turnUrl)
        assertEquals("su", fromStore.turnUser)
        assertEquals("stored-secret-test-only", fromStore.turnCredential)
        assertFalse(fromStore.toString().contains("stored-secret-test-only"))
        assertEquals("turn:debug", buildIceConfig(pending, stored, true).turnUrl)
        val bare = buildIceConfig(null, TurnCredentials("turn:h", "", ""), false)
        assertNull(bare.turnUser)
        assertNull(bare.turnCredential)
        assertNull(buildIceConfig(null, null, false).turnUrl)
    }

    @Test
    fun theAttemptsIceListReachesTheMediaEngineUnchanged() {
        net.relay.iceFrame =
            """{"type":"ice_servers","urls":["turn:fake.example:3478?transport=udp"],""" +
                """"username":"1999999999:abc","credential":"turn-cred-test-only","ttl":600}"""
        pair()
        await("an attempt was created") { net.attemptIce.isNotEmpty() }
        val turn = net.attemptIce.flatten().firstOrNull { it.credential != null }
        assertNotNull("the relay's TURN set reaches the engine", turn)
        assertEquals(listOf("turn:fake.example:3478?transport=udp"), turn!!.urls)
        assertEquals("1999999999:abc", turn.username)
        assertEquals("turn-cred-test-only", turn.credential)
        assertFalse(turn.toString().contains("turn-cred-test-only"))
        // The core adds the relay's built-in STUN for a mailbox that sent none; a credential never
        // belongs to a STUN entry.
        assertTrue(net.attemptIce.flatten().all { e -> e.credential != null || e.username == null })
    }

    @Test
    fun aDefaultPairingAsksOnlyItsOwnMailboxHostForStunAndTurn() {
        // spec: signaling-relay/default-install
        net.relay.iceFrame =
            """{"type":"ice_servers","urls":["stun:fake.example:3478","turn:fake.example:3478"],""" +
                """"username":"1999999999:abc","credential":"turn-cred-test-only","ttl":600}"""
        pair()
        await("an attempt was created") { net.attemptIce.isNotEmpty() }
        val hosts =
            net.attemptIce.flatten().flatMap { e -> e.urls.map { it.split(":")[1] } }.toSet()
        assertEquals(setOf("fake.example"), hosts)
    }

    @Test
    fun onlyLocalWithoutAnOwnRelayHasNoMailboxAndNoIceServer() {
        // spec: signaling-relay/public-stun-not-chosen
        val s = SettingsState(onlyLocal = true, signalingUrls = listOf(projectUrl))
        assertTrue(inviteUrls(s).isEmpty())
        val ice = buildIceConfig(null, null, false)
        assertNull(ice.turnUrl)
    }

    @Test
    fun aPressWithoutPermissionSendsNothingAndOffersTheStep() {
        val (parent, sent) = pressTalkBehind(talkGate(mic = false, unlocked = true))
        assertEquals(TalkPermission.NEEDED, parent.controller.parent.value.talkPermission)
        scheduler.advanceBy(300)
        assertTrue(sent.none { it.contains("talk_request") })
        parent.controller.talkPermissionResult(false)
        assertEquals(TalkPermission.REFUSED, parent.controller.parent.value.talkPermission)
        assertTrue(net.fakeAttempts.all { it.talkMic.isEmpty() })
    }

    // spec: device-setup/everything-allowed-up-front
    @Test
    fun aPressWithTheMicrophoneAllowedUpFrontTalksWithoutAskingAgain() {
        val (parent, sent) = pressTalkBehind(talkGate(mic = true, unlocked = true))
        assertEquals(TalkPermission.NONE, parent.controller.parent.value.talkPermission)
        await("the talk request goes out") { sent.any { it.contains("talk_request") } }
    }

    // spec: talk-back/locked-device-with-a-screen-reader-failure (every path ends in the same gate)
    @Test
    fun aLockedDeviceSendsNothing() {
        val (_, sent) = pressTalkBehind(talkGate(mic = true, unlocked = false))
        scheduler.advanceBy(300)
        assertTrue(sent.none { it.contains("talk_request") })
    }

    @Test
    fun aBabyThatCannotSetTheVolumeSaysMutedAndTheParentShowsItBeforeAPress() {
        val (_, parent) = pair()
        await("the parent learns the baby cannot play") {
            parent.controller.parent.value.talk == TalkUi.Unavailable(TalkUnavailable.MUTED)
        }
        assertTrue(net.fakeAttempts.all { it.talkMic.isEmpty() })
    }

    @Test
    fun stoppingAfterPairingLeavesNoPairedStateAndNoMonitoring() {
        val (baby, parent) = pair()
        assertEquals(PairingPhase.PAIRED, baby.controller.pairing.value?.phase)
        assertEquals(PairingPhase.PAIRED, parent.controller.pairing.value?.phase)
        baby.controller.stopMonitoring()
        parent.controller.stopMonitoring()
        scheduler.runUntilIdle()
        // PAIRED must not outlive the pairing: the UI would show the pairing screen after "Stop".
        assertNull(baby.controller.pairing.value)
        assertNull(parent.controller.pairing.value)
        assertFalse(baby.controller.app.value.monitoring)
        assertFalse(parent.controller.app.value.monitoring)
    }

    @Test
    fun pairAgainOnAMonitoringBabyStopsMonitoringAndShowsAnInviteForTheSameSlot() {
        val (baby, _) = pair()
        val slot = baby.controller.app.value.connections.single { it.selected }.id
        assertTrue(baby.controller.app.value.monitoring)
        baby.controller.startPairing()
        scheduler.runUntilIdle()
        // The monitoring flag must be gone, or the monitor screen stays up over the invite.
        assertFalse(baby.controller.app.value.monitoring)
        assertEquals(PairingPhase.SHOWING_CODE, baby.controller.pairing.value?.phase)
        assertEquals(slot, baby.controller.app.value.connections.single { it.selected }.id)
    }

    @Test
    fun happyPathPairsAndMonitors() {
        val (baby, parent) = pair()
        assertTrue(baby.store.load()!!.pairedBefore)
        assertTrue(parent.store.load()!!.pairedBefore)
        assertEquals(baby.store.load()!!.pskB64url, parent.store.load()!!.pskB64url)
        assertTrue(baby.controller.app.value.monitoring)
        assertTrue(parent.controller.app.value.paired)
        assertTrue(baby.silence.active)
        assertNotNull(parent.controller.parent.value.quietSinceWallMs)
        assertEquals(0, parent.controller.parent.value.link.level)
        await("baby status reaches parent") { parent.controller.parent.value.peer.batteryPct == 80 }
        assertTrue(parent.sink.lost.isEmpty())
    }

    @Test
    fun pairingPinsTheParentAndKeepsTheSecretOnBothDevices() {
        val (baby, parent) = pair("Pixel 8")
        await("both keep the secret") {
            baby.store.load()?.parentSecretB64url != null &&
                parent.store.load()?.parentSecretB64url != null
        }
        assertEquals(
            baby.store.load()!!.parentSecretB64url,
            parent.store.load()!!.parentSecretB64url,
        )
        assertEquals(43, baby.store.load()!!.parentSecretB64url!!.length)
        // The baby shows who it is connected to; nothing but the name the parent chose.
        await("the baby shows the parent's name") {
            baby.controller.baby.value.parentName == "Pixel 8"
        }
        assertEquals(false, baby.controller.baby.value.securityWarning)
        // The parent stores the mailbox set the baby sent, in the same encrypted record.
        await("the parent stores the mailbox set") { parent.store.load()!!.mailboxes.isNotEmpty() }
        assertEquals(
            listOf(StoredMailbox("relay", "wss://fake.example")),
            parent.store.load()!!.mailboxes,
        )
        assertEquals(
            listOf(StoredMailbox("relay", "wss://fake.example")),
            baby.store.load()!!.mailboxes,
        )
        assertTrue(!baby.store.load().toString().contains(baby.store.load()!!.parentSecretB64url!!))
    }

    @Test
    fun theParentSecretIsOnDiskBeforeTheMessageThatCarriesItIsSent() {
        val baby = unit("baby", Role.BABY)
        val parent = unit("parent", Role.PARENT, UnitOptions(deviceName = "Pixel 8"))
        val checks = CopyOnWriteArrayList<Pair<Boolean, Boolean>>()
        net.onSend = { text ->
            if (text.contains(PIN_TYPE)) {
                val stored = parent.store.load()?.parentSecretB64url
                // The message carries the secret as hex, the record as base64url.
                val hex =
                    stored
                        ?.let { org.guardedsleep.app.pairing.PairingPayload.decodePsk(it) }
                        ?.joinToString("") { "%02x".format(it) }
                checks += (stored != null) to (hex != null && text.contains(hex))
            }
        }
        baby.controller.startPairing()
        parent.controller.submitPairingCode(baby.controller.pairing.value!!.codePayload!!)
        await("the secret was sent") { checks.isNotEmpty() }
        assertTrue("persisted before the send: $checks", checks.all { it.first && it.second })
        await("both paired") {
            baby.controller.pairing.value?.phase == PairingPhase.PAIRED &&
                parent.controller.pairing.value?.phase == PairingPhase.PAIRED
        }
        // The baby's pairing is complete at the pin: its record holds the same secret.
        await("the baby stores the pin") { baby.store.load()?.parentSecretB64url != null }
        assertEquals(
            baby.store.load()!!.parentSecretB64url,
            parent.store.load()!!.parentSecretB64url,
        )
    }

    // spec: device-setup/the-system-name-is-only-a-suggestion
    @Test
    fun theSystemNameIsOnlyASuggestionAndUnconfirmedNothingIsSent() {
        val baby = unit("baby", Role.BABY)
        val parent = unit("parent", Role.PARENT, UnitOptions(systemDeviceName = " Anna's Pixel "))
        val sent = CopyOnWriteArrayList<String>()
        net.onSend = { text -> sent += text }
        assertEquals("Anna's Pixel", parent.controller.systemDeviceNameSuggestion)
        assertNull(baby.controller.systemDeviceNameSuggestion)
        baby.controller.startPairing()
        parent.controller.submitPairingCode(baby.controller.pairing.value!!.codePayload!!)
        await("both paired") {
            baby.controller.pairing.value?.phase == PairingPhase.PAIRED &&
                parent.controller.pairing.value?.phase == PairingPhase.PAIRED
        }
        assertEquals("", parent.controller.settings.value.deviceName)
        assertTrue("the suggestion was sent: $sent", sent.none { it.contains("Anna") })
    }

    @Test
    fun aSecretThatCannotBePersistedIsNotSent() {
        val baby = unit("baby", Role.BABY)
        val parent = unit("parent", Role.PARENT, UnitOptions(deviceName = "Pixel 8"))
        val sent = CopyOnWriteArrayList<String>()
        net.onSend = { text -> if (text.contains(PIN_TYPE)) sent += text }
        // The first-pairing record cannot be written: a directory sits where the temp file goes.
        java.io.File(tmp.root, "parent/pairing-parent.bin.tmp").mkdirs()
        baby.controller.startPairing()
        parent.controller.submitPairingCode(baby.controller.pairing.value!!.codePayload!!)
        scheduler.advanceBy(3_000)
        assertTrue("nothing was sent: $sent", sent.isEmpty())
        assertNull(parent.store.load())
        assertNull(baby.store.load())
    }

    @Test
    fun aRestartedPairProvesTheSecretAndConnectsAgain() {
        val (baby, parent) = pairedThenParentStopped()
        parent.controller.startMonitoring()
        await("parent connected again") {
            parent.controller.parent.value.link.phase == LinkPhase.CONNECTED &&
                baby.controller.baby.value.link.phase == LinkPhase.CONNECTED
        }
        await("name shown again") { baby.controller.baby.value.parentName == "Pixel 8" }
        assertEquals(false, baby.controller.baby.value.securityWarning)
    }

    @Test
    fun aParentThatLostTheSecretIsRefusedAndTheBabyWarns() {
        val (baby, parent) = pairedThenParentStopped()
        parent.store.save(parent.store.load()!!.copy(parentSecretB64url = null))
        parent.controller.startMonitoring()
        await("baby warns") { baby.controller.baby.value.securityWarning }
        scheduler.advanceBy(2_000)
        assertTrue(baby.controller.baby.value.link.phase != LinkPhase.CONNECTED)
        assertNull(baby.controller.baby.value.parentName)
        assertTrue(parent.controller.parent.value.link.phase != LinkPhase.CONNECTED)
    }

    @Test
    fun recoversFromBrokenConnection() {
        val (_, parent) = pair()
        val quietBefore = parent.controller.parent.value.quietSinceWallMs
        val created = net.attemptsCreated.get()
        net.breakAll()
        await("new attempts") { net.attemptsCreated.get() > created }
        await("parent connected again") {
            parent.controller.parent.value.link.phase == LinkPhase.CONNECTED &&
                net.liveAttempts.size == 2
        }
        // The baby's summary says nothing was missed, so "quiet since" returns to the earlier time.
        await("quiet restored") { parent.controller.parent.value.quietSinceWallMs == quietBefore }
        assertTrue(parent.sink.lost.isEmpty())
    }

    @Test
    fun parentStopIsNotAnOutageOnTheBaby() {
        val (baby, parent) = pair()
        parent.controller.stopMonitoring()
        await("baby sees stop") { baby.controller.baby.value.link.phase == LinkPhase.PEER_STOPPED }
        assertNull(baby.controller.baby.value.link.failureKey)
        assertEquals(LinkPhase.IDLE, parent.controller.parent.value.link.phase)
    }

    /** A parent that submitted the baby's code with another key: a different room, so no peer. */
    private fun parentWithAnotherCode(keyByte: Int): Unit2 {
        val baby = unit("baby", Role.BABY)
        val parent = unit("parent", Role.PARENT)
        baby.controller.startPairing()
        val other = JSONObject(baby.controller.pairing.value!!.codePayload!!)
        other.put("k", PairingPayload.b64(ByteArray(32) { keyByte.toByte() }))
        parent.controller.submitPairingCode(other.toString())
        return parent
    }

    // spec: pairing/wrong-code
    @Test
    fun wrongCodeFailsPairingWithoutSaving() {
        val parent = parentWithAnotherCode(7)
        // Different PSK means a different room: nobody to talk to, nothing saved, nothing verified.
        scheduler.advanceBy(1500)
        assertTrue(!parent.store.exists())
        assertEquals(PairingPhase.CONNECTING, parent.controller.pairing.value?.phase)
    }

    // spec: pairing/baby-unreachable-during-pairing
    @Test
    fun theParentShowsUnreachableAt20000MsAndNotAt19999MsAndStoresNothing() {
        val parent = parentWithAnotherCode(9)
        scheduler.advanceBy(19_999)
        assertEquals(null, parent.controller.pairing.value?.error)
        assertEquals(PairingPhase.CONNECTING, parent.controller.pairing.value?.phase)
        scheduler.advanceBy(1)
        assertEquals(PairingError.UNREACHABLE, parent.controller.pairing.value?.error)
        assertTrue(!parent.store.exists())
    }

    // spec: parent-invite/check-code-at-scan-time
    @Test
    fun theJoiningParentShowsItsCheckCodeFromTheScanOnAndKeepsItWhenUnreachable() {
        val parent = parentWithAnotherCode(11)
        scheduler.advanceBy(1500)
        val code = parent.controller.pairing.value?.checkCode
        assertTrue("code was $code", code != null && Regex("\\d{4}").matches(code))
        scheduler.advanceBy(20_000)
        assertEquals(PairingError.UNREACHABLE, parent.controller.pairing.value?.error)
        assertEquals(code, parent.controller.pairing.value?.checkCode)
    }

    @Test
    fun refusedForegroundServiceIsVisibleAndAlarmsTheParent() {
        val parent = unit("parent", Role.PARENT, UnitOptions(hostThrows = true))
        parent.store.save(
            org.guardedsleep.app.pairing.StoredPairing(
                org.guardedsleep.app.pairing.PairingPayload.b64(ByteArray(32) { 3 }),
                listOf("wss://fake.example"),
                true,
            )
        )
        assertTrue(parent.controller.app.value.backgroundProtection)
        parent.controller.startMonitoring()
        assertEquals(false, parent.controller.app.value.backgroundProtection)
        assertEquals(true, parent.sink.fgsLost.last())
        // A later successful start clears it.
        parent.controller.onServiceRunning(true)
        assertTrue(parent.controller.app.value.backgroundProtection)
        assertEquals(false, parent.sink.fgsLost.last())
    }

    @Test
    fun systemStoppingTheServiceTurnsRed() {
        val (baby, parent) = pair()
        parent.controller.onServiceRunning(false)
        assertEquals(false, parent.controller.app.value.backgroundProtection)
        assertEquals(true, parent.sink.fgsLost.last())
        baby.controller.onServiceRunning(false)
        assertEquals(false, baby.controller.app.value.backgroundProtection)
        // The baby unit never sounds an alarm.
        assertTrue(baby.sink.fgsLost.isEmpty())
        parent.controller.stopMonitoring()
        assertTrue(parent.controller.app.value.backgroundProtection)
    }

    private fun storedPairing() =
        org.guardedsleep.app.pairing.StoredPairing(
            org.guardedsleep.app.pairing.PairingPayload.b64(ByteArray(32) { 3 }),
            listOf("wss://fake.example"),
            true,
        )

    @Test
    fun missingPairingWhileMonitoringIsReportedNotSilentlySkipped() {
        val parent = unit("parent", Role.PARENT)
        parent.controller.startMonitoring()
        assertEquals(LinkController.EnsureRun.NO_PAIRING, parent.controller.ensureRun())
        // The service reports it through the same platform path as a lost foreground service.
        parent.controller.onServiceRunning(false)
        assertEquals(false, parent.controller.app.value.backgroundProtection)
        assertEquals(true, parent.sink.fgsLost.last())
    }

    @Test
    fun transientlyUnreadablePairingIsKeptAndTheRetryResumesTheRun() {
        val cipher = FlakyCipher(1) { java.security.KeyStoreException("keystore busy") }
        val parent = unit("parent", Role.PARENT, UnitOptions(pairingCipher = cipher))
        parent.store.save(storedPairing())
        assertEquals(LinkController.EnsureRun.UNREADABLE, parent.controller.ensureRun())
        assertTrue(parent.store.exists())
        assertEquals(LinkController.EnsureRun.RUNNING, parent.controller.ensureRun())
    }

    @Test
    fun unrecoverablePairingIsClearedAndReportedAsMissing() {
        val cipher = FlakyCipher(1) { javax.crypto.AEADBadTagException() }
        val parent = unit("parent", Role.PARENT, UnitOptions(pairingCipher = cipher))
        parent.store.save(storedPairing())
        assertEquals(LinkController.EnsureRun.NO_PAIRING, parent.controller.ensureRun())
        assertFalse(parent.store.exists())
    }
}
