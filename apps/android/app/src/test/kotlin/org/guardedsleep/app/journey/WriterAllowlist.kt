package org.guardedsleep.app.journey

/**
 * Fields of the UI state models that no journey writes to a non-default value, each with the
 * reason. An entry that a journey starts writing must be removed (the writer check says so), and an
 * entry for a field that no longer exists fails too.
 *
 * Backlog pointers are entries of `docs/backlog.md` (IDEA) found by `ui-journey-tests`.
 */
object WriterAllowlist {
    private const val TALK =
        "talk-back needs an audio path the fake media does not model (parent talk microphone, " +
            "baby playout lease); proven by TalkModelTest, TalkSendControlTest, TalkPlayoutTest, " +
            "LinkControllerTest and the emulator gate"
    private const val NO_STATS = "comes from inbound audio statistics; the fake media reports none"
    private const val STALE =
        "needs the baby unit absent from the relay for ten minutes; the fake relay keeps its member"
    private const val HINTS =
        "calm hints the core raises for conditions no journey creates; the UI renders none yet " +
            "(UiContract.kt)"
    private const val SECURITY =
        "needs a peer that proves a different parent secret; covered at platform level by " +
            "LinkControllerTest (parent pinning)"
    private const val MULTI_PARENT =
        "needs a baby unit with two parent pairings; the journey host pairs one parent; covered at " +
            "platform level by OtherParentStatusTest and ChildStateUiTests and in the UI by KioskTests and " +
            "MonitorBannerTests"
    private const val MANAGER =
        "needs a baby unit that sends the manager flag to a second parent device, which the " +
            "one-parent journey host cannot stage (`parent-manager-role`); proven by " +
            "ManageModelTest and ManagePlacesUiTest"
    private const val INVITE =
        "an invite is made by a manager parent for a second parent device, which the one-parent " +
            "journey host cannot stage (`parent-invites-parent`); proven by InviteGateTest and " +
            "InviteUiTest"
    private const val BABY_INVITE =
        "the baby unit's own invite needs a joining device on the other side, which the " +
            "one-parent journey host cannot stage (`baby-unit-invite`); proven by " +
            "BabyUnitInviteTest and BabyInviteUiTest"
    private const val QUIET_LINK =
        "comes from the core's quality rating or the ICE statistics; the fake media reports none " +
            "(`quiet-link-no-rtp`); proven by QuietLinkModelTest, IceStatsPollTest and QuietLinkUiTest"
    private const val PROJECT_SERVER =
        "set only while the settings list names the project server (a debug-build default, empty " +
            "in release builds until the owner switches it on, alpha-connection-model 10.3); " +
            "LinkConnectionDisclosureTest covers it"
    private const val CHILD_STATE =
        "needs a second parent pairing on the baby hub or a running noise alert (`one-quiet-rule`); " +
            "proven by ChildStateAcceptanceTest, ChildStateUiTests and OtherChildStateNotificationTest"
    private const val NOT_DRIVEN = "no journey drives it yet (candidate for a later journey)"

    val entries: Map<String, String> =
        mapOf(
            "ParentMonitorState.alertSetting.vibration.delayMs" to
                "no preset the journeys use delays the vibration; the core's delay sequence is proven " +
                    "by the Rust scenarios, the mapping by AlertSettingCodecTest",
            "AppState.backgroundProtection" to
                "false only after the foreground service was refused or lost; Robolectric cannot " +
                    "model service start rules (emulator gate)",
            "AppState.projectServer.operator" to PROJECT_SERVER,
            "AppState.projectServer.country" to PROJECT_SERVER,
            "AppState.projectServer.privacyPolicy" to PROJECT_SERVER,
            "AppState.projectServer.imprint" to PROJECT_SERVER,
            "AppState.onlyLocalPeerHint" to
                "needs the only-local switch on and a pairing that names the project server; " +
                    "LinkConnectionDisclosureTest covers it, ConnectionDisclosureTests the screen",
            "ParentMonitorState.childNote" to CHILD_STATE,
            "ParentMonitorState.childQuestion.loudChild" to CHILD_STATE,
            "ParentMonitorState.childQuestion.otherName" to CHILD_STATE,
            "ParentMonitorState.childState.mode" to CHILD_STATE,
            "ParentMonitorState.childState.nobodyElse" to CHILD_STATE,
            "ParentMonitorState.childState.untilWallMs" to CHILD_STATE,
            "ParentMonitorState.otherChildEnd.end" to CHILD_STATE,
            "ParentMonitorState.otherChildEnd.name" to CHILD_STATE,
            "ParentMonitorState.otherChildState.mode" to CHILD_STATE,
            "ParentMonitorState.otherChildState.name" to CHILD_STATE,
            "ParentMonitorState.otherChildState.sinceWallMs" to CHILD_STATE,
            "ParentMonitorState.otherChildState.untilWallMs" to CHILD_STATE,
            "ParentMonitorState.connectionPath" to NO_STATS,
            "AppState.microphoneNeeded" to
                "a baby start refused for the microphone needs a denied permission; " +
                    "LinkControllerTest covers it",
            "BabyMonitorState.link.rttMs" to QUIET_LINK,
            "BabyMonitorState.link.slowCause" to QUIET_LINK,
            "BabyMonitorState.link.slowDelaySeconds" to QUIET_LINK,
            "BabyMonitorState.quietSendMegabytes" to QUIET_LINK,
            "ParentMonitorState.link.rttMs" to QUIET_LINK,
            "ParentMonitorState.link.slowCause" to QUIET_LINK,
            "ParentMonitorState.link.slowDelaySeconds" to QUIET_LINK,
            "ParentMonitorState.peer.noSound" to QUIET_LINK,
            "ParentMonitorState.peer.sendLeakKbps" to QUIET_LINK,
            "BabyMonitorState.invite" to BABY_INVITE,
            "BabyMonitorState.removalNotice" to MANAGER,
            "ParentMonitorState.places.answer" to MANAGER,
            "ParentMonitorState.places.capacity" to MANAGER,
            "ParentMonitorState.places.connected" to MANAGER,
            "ParentMonitorState.places.places" to MANAGER,
            "ParentMonitorState.removalNotice" to MANAGER,
            "ParentMonitorState.invite" to INVITE,
            "PairingState.checkCode" to
                "shown only on the device that joins through a parent invite, while it connects; " +
                    "an invite needs a manager parent and a baby unit with a free place, which " +
                    "the one-parent journey host cannot stage (`parent-invites-parent`); proven " +
                    "by InviteJoinerTest, InviteUiTest and InviteGateTest",
            "ParentMonitorState.removed" to
                "a removal needs a second parent device and a baby unit with a manager, which a " +
                    "one-device journey cannot stage (`parent-manager-role`); proven at platform " +
                    "level by RemovedDeviceTest, RemovedModelTest and ManageModelTest, by " +
                    "ManagePlacesUiTest and by the simulation scenario",
            "BabyMonitorState.lastTalk.atWallMs" to TALK,
            "BabyMonitorState.lastTalk.durationMs" to TALK,
            "BabyMonitorState.lastTalk.name" to TALK,
            "BabyMonitorState.parentTalking" to TALK,
            "ParentMonitorState.noisePause" to TALK,
            "ParentMonitorState.talkAudibleUncertain" to TALK,
            "ParentMonitorState.talkEnd" to TALK,
            "ParentMonitorState.talkMicSilent" to TALK,
            "ParentMonitorState.talkPermission" to TALK,
            "ParentMonitorState.talkUnconfirmed" to TALK,
            "BabyMonitorState.link.acknowledgedUntilElapsedMs" to
                "acknowledging an alarm exists on the parent's link only",
            "BabyMonitorState.link.placesTaken" to
                "\"places full\" is answered to a parent link only; the baby's link never carries " +
                    "it (PlacesFullJourneyTest writes it on the parent's)",
            "BabyMonitorState.link.hints" to HINTS,
            "ParentMonitorState.link.hints" to HINTS,
            "BabyMonitorState.link.quality" to "link quality $NO_STATS",
            "ParentMonitorState.link.quality" to "link quality $NO_STATS",
            "BabyMonitorState.link.stalePairingHint" to STALE,
            "ParentMonitorState.link.stalePairingHint" to STALE,
            "BabyMonitorState.micSilent" to
                "needs microphone samples of exactly zero for the silent-mic window (BabyModelTest)",
            "BabyMonitorState.securityWarning" to SECURITY,
            "ParentMonitorState.securityWarning" to SECURITY,
            "BabyMonitorState.silenceRestoredNotice" to
                "needs do-not-disturb state left over by a killed process; the fake silence " +
                    "gateway restores nothing (emulator gate)",
            "ParentMonitorState.missed.endWallMs" to
                "no journey ends an outage with the baby unit replaying its event log",
            "ParentMonitorState.missed.loudest" to
                "no journey ends an outage with the baby unit replaying its event log",
            "ParentMonitorState.peer.nextAlarmMinutes" to
                "the fake silence gateway reports no alarm clock",
            "ParentMonitorState.peer.unitWarnings" to
                "the baby unit's own warnings come from device facts the fakes keep healthy",
            "BabyMonitorState.silenceByParent" to
                "quiet mode turned on by the parent device is $NOT_DRIVEN; proven by the " +
                    "acceptance scenarios and BabySilenceLineTests",
            "ParentMonitorState.silenceRequest" to
                "\"silence the baby unit\" from the parent is $NOT_DRIVEN",
        )
}
