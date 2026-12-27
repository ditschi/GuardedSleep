import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { type LinkUi } from "../lib/contract";
import { type FakeController } from "../lib/contract/fake-controller";
import {
  babyController,
  babyFailsWith,
  clickExpectingCall,
  confirmDialog,
  link,
  open,
  parentController,
  resetScreenAfterEach,
} from "../test/screen-fixtures";
import { get } from "svelte/store";
import { locale, t } from "../lib/i18n/store";
import { formatClock } from "../lib/ui/format";
import { durationOf, elapsedAt } from "../lib/time";

resetScreenAfterEach();

describe("S07 baby monitor", () => {
  let c: FakeController;
  beforeEach(() => {
    c = babyController();
  });

  it("shows the connection in words, the mic level and the keep-awake advice", async () => {
    open("/baby", c);
    const status = await screen.findByTestId("baby_status");
    expect(status).toHaveTextContent("Connected to parent device");
    expect(status).toHaveAttribute("data-state", "connected");
    expect(screen.getByTestId("baby_monitoring_line")).toHaveTextContent("Monitoring");
    expect(screen.getByTestId("baby_mic_level")).toHaveAttribute("role", "meter");
    const advice = screen.getByTestId("baby_keep_awake");
    expect(advice).toHaveTextContent("plugged in, lid open, this tab visible");
    expect(advice).toHaveTextContent("Do Not Disturb");
  });

  it("reports silence as unknown and shows the battery where the browser has one", async () => {
    open("/baby", c);
    expect(await screen.findByTestId("baby_silence")).toHaveTextContent("Quiet mode: unknown");
    expect(screen.queryByTestId("baby_battery")).toBeNull();
    c.deviceBattery.set({ pct: 80, charging: true });
    expect(await screen.findByTestId("baby_battery")).toHaveTextContent("charging · 80%");
    c.deviceBattery.set({ pct: 64, charging: false });
    await waitFor(() =>
      expect(screen.getByTestId("baby_battery")).toHaveTextContent("battery 64%"),
    );
  });

  const states: Array<[Partial<LinkUi>, string]> = [
    [{ phase: "connecting" }, "Waiting for parent device"],
    [{ phase: "reconnecting", level: 1 }, "Reconnecting to parent device"],
    [{ phase: "reconnecting", level: 2 }, "Parent device not responding"],
    [{ phase: "peer_stopped" }, "Parent device stopped monitoring"],
    [{ phase: "failed_needs_user", failureKey: "pairing_key_mismatch" }, "no longer paired"],
  ];
  it.each(states)("renders %j as '%s'", async (over, text) => {
    open("/baby", c);
    c.baby.update((b) => ({ ...b, link: link(over) }));
    await waitFor(() => expect(screen.getByTestId("baby_status")).toHaveTextContent(text));
  });

  it("says when the parent is listening", async () => {
    open("/baby", c);
    expect(screen.queryByTestId("baby_listening")).toBeNull();
    c.baby.update((b) => ({ ...b, parentListening: true }));
    expect(await screen.findByTestId("baby_listening")).toHaveTextContent("Parent is listening");
  });

  it("names a refused microphone and lets the user try again", async () => {
    babyFailsWith(c, "mic_denied");
    open("/baby", c);
    expect(await screen.findByTestId("baby_failure")).toHaveTextContent(
      "The microphone is blocked",
    );
    await clickExpectingCall(c, "baby_retry", ["startMonitoring"]);
  });

  it("names a missing microphone", async () => {
    babyFailsWith(c, "mic_unavailable");
    open("/baby", c);
    expect(await screen.findByTestId("baby_failure")).toHaveTextContent("No microphone");
  });

  it("warns when the microphone delivers only silence", async () => {
    open("/baby", c);
    c.baby.update((b) => ({ ...b, micSilent: true }));
    expect(await screen.findByTestId("baby_mic_silent")).toBeInTheDocument();
  });

  it("asks before it stops, then returns to the start screen", async () => {
    open("/baby", c);
    await confirmDialog("baby_stop", "stop", ["The parent device will stop getting alerts."]);
    expect(c.calls).toContainEqual(["stopMonitoring"]);
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });

  it("keeps monitoring when the user declines", async () => {
    open("/baby", c);
    await fireEvent.click(await screen.findByTestId("baby_stop"));
    await fireEvent.click(screen.getByTestId("dialog_stop_cancel"));
    expect(c.calls).not.toContainEqual(["stopMonitoring"]);
    expect(window.location.pathname).toBe("/baby");
  });
});

/** The one entry of the test alert: Settings, Alerts, then the button; it returns to the monitor. */
async function openTestAlertFromSettings(): Promise<void> {
  await fireEvent.click(await screen.findByTestId("settings_row_alerts"));
  await fireEvent.click(await screen.findByTestId("settings_test_alert"));
  await screen.findByTestId("sheet_probe");
}

describe("S09 parent monitor", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
  });

  it("shows the connection question as a card with both actions while the baby device is absent", async () => {
    // spec: connection-status/prompt-as-heads-up-and-card
    // spec: connection-status/keep-trying-restarts-the-chain
    // spec: connection-status/hint-with-the-prompt
    // spec: connection-status/stop-monitoring-from-the-prompt
    c.parent.update((p) => ({
      ...p,
      link: link({ phase: "connecting", level: 1 }),
      connectionPrompt: true,
    }));
    open("/parent", c);
    const card = await screen.findByTestId("parent_connection_prompt");
    expect(card).toHaveTextContent(get(t)("native.notif.promptTitle"));
    expect(within(card).getByTestId("parent_prompt_baby_hint")).toHaveTextContent(
      get(t)("native.ui.troubleshoot.babyDeviceHint"),
    );
    expect(screen.getByTestId("parent_bar")).toHaveAttribute("data-tone", "orange");
    await clickExpectingCall(c, "parent_prompt_keep_trying", ["keepTrying"]);
    await clickExpectingCall(c, "parent_prompt_stop", ["stopMonitoring"]);
    // Stops without a confirmation, like the notification action.
    expect(screen.queryByTestId("dialog_stop")).toBeNull();
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });

  it("opens the troubleshooter with the peer-absent cause from the orange state", async () => {
    // spec: connection-status/help-before-the-first-connection
    c.parent.update((p) => ({
      ...p,
      link: link({ phase: "connecting", level: 1, causeHint: "peer_absent" }),
    }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_bar")).toHaveAttribute("data-tone", "orange");
    await fireEvent.click(screen.getByTestId("parent_help_reconnect"));
    const sheet = screen.getByTestId("sheet_help_reconnect");
    expect(within(sheet).getByTestId("help_reconnect_cause")).toHaveTextContent(
      get(t)("native.ui.connAlert.cause.peerAbsent.line"),
    );
    expect(sheet).toHaveTextContent(get(t)("native.ui.help.reconnect.step1"));
  });

  it("shows no connection question before the core asks for it", async () => {
    // spec: connection-status/no-hint-before-the-prompt
    c.parent.update((p) => ({ ...p, link: link({ phase: "connecting", level: 1 }) }));
    open("/parent", c);
    await screen.findByTestId("parent_bar");
    expect(screen.queryByTestId("parent_connection_prompt")).toBeNull();
    expect(screen.queryByTestId("parent_prompt_baby_hint")).toBeNull();
  });

  it("shows the status bar, the headline and the quiet meter", async () => {
    c.app.update((s) => ({ ...s, peerName: "Nursery" }));
    open("/parent", c);
    const bar = await screen.findByTestId("parent_bar");
    // Neutral, with the connection name after the state; colour only ever means a change.
    expect(bar).toHaveTextContent("Connected · Nursery");
    expect(bar).toHaveAttribute("data-tone", "ok");
    expect(bar.querySelector("svg")).not.toBeNull();
    expect(screen.getByTestId("parent_headline")).toHaveTextContent("All quiet");
    expect(screen.getByTestId("parent_headline_since")).toHaveTextContent(/since \d/);
    expect(screen.getByTestId("parent_meter")).toHaveAccessibleName("Sound level: quiet");
    expect(screen.getByTestId("parent_banner_browser_keep_open")).toHaveTextContent(
      "Keep this page open and the screen on",
    );
  });

  // spec: web-client/quiet-mode-explained-in-the-browser
  it("explains Quiet mode of an Android baby device and shows no line for a browser baby", async () => {
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, isWebClient: false, silence: "silent" } }));
    open("/parent", c);
    expect(await screen.findByTestId("quiet_explainer")).toHaveTextContent(
      "Calls and messages won't ring or buzz this device.",
    );
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, isWebClient: true, silence: "unknown" } }));
    await waitFor(() => expect(screen.queryByTestId("quiet_explainer")).toBeNull());
  });

  it("words the silence of a browser baby device as unknown and offers no silence request", async () => {
    c.parent.update((p) => ({
      ...p,
      peer: { ...p.peer, isWebClient: true, batteryPct: 80, silence: "unknown" },
    }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_silence_state")).toHaveTextContent(
      "Quiet mode unknown · turn it on at the baby device",
    );
    expect(screen.getByTestId("parent_bar_battery")).toHaveTextContent("80%");
    expect(screen.getByTestId("parent_bar_battery")).toHaveTextContent(
      "Baby device battery 80 percent",
    );
    expect(screen.queryByTestId("parent_banner_silence")).toBeNull();
  });

  // spec: audio-monitoring/caveat-in-every-state
  // spec: audio-monitoring/next-alarm-shown
  it("shows the alarm caveat and the next alarm under the silence state", async () => {
    c.parent.update((p) => ({
      ...p,
      peer: { ...p.peer, silence: "silent", nextAlarmMinutes: 90 },
    }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_silence_caveat")).toHaveTextContent(
      "Alarm clocks and emergency alerts on it can still ring.",
    );
    expect(screen.getByTestId("parent_silence_next_alarm")).toHaveTextContent(
      "Next alarm clock on it in 1 h 30 min",
    );
  });

  // spec: audio-monitoring/no-next-alarm
  it("shows no next-alarm line when the baby device reports none", async () => {
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, silence: "may_ring" } }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_silence_caveat")).toBeInTheDocument();
    expect(screen.queryByTestId("parent_silence_next_alarm")).toBeNull();
  });

  it("offers 'Fix' for a native baby device that may ring", async () => {
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, silence: "may_ring" } }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_banner_silence")).toHaveTextContent(
      "Baby device may ring",
    );
    await clickExpectingCall(c, "parent_banner_silence_action", ["requestSilenceBaby"]);
  });

  // spec: audio-monitoring/no-do-not-disturb-access-on-the-baby
  it("words a pending silence request and its failure with the catalogue's copy", async () => {
    c.parent.update((p) => ({
      ...p,
      peer: { ...p.peer, silence: "may_ring" },
      silenceRequest: "pending",
    }));
    open("/parent", c);
    const action = await screen.findByTestId("parent_banner_silence_action");
    expect(action).toHaveTextContent(get(t)("native.ui.silence.pending"));
    expect(action).toBeDisabled();
    c.parent.update((p) => ({ ...p, silenceRequest: "failed" }));
    const banner = await screen.findByTestId("parent_banner_silence");
    await waitFor(() => expect(banner).toHaveTextContent(get(t)("native.ui.silence.failed")));
    expect(screen.getByTestId("parent_banner_silence_action")).toHaveTextContent(
      get(t)("native.ui.banner.fix"),
    );
  });

  // spec: audio-monitoring/parent-cannot-turn-quiet-mode-off
  it("offers no control that ends quiet mode on the baby device", async () => {
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, silence: "silent" } }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_silence_state")).toBeInTheDocument();
    expect(screen.queryByTestId("parent_banner_silence_action")).toBeNull();
    const ids = [...document.querySelectorAll("[data-testid]")].map((e) =>
      e.getAttribute("data-testid"),
    );
    expect(
      ids.filter((id) => /silence.*(off|stop|disable|end|cancel|undo)/.test(id ?? "")),
    ).toEqual([]);
  });

  it("shows the baby battery with a bolt while it charges, and nothing while unknown", async () => {
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, batteryPct: 82, charging: true } }));
    open("/parent", c);
    const battery = await screen.findByTestId("parent_bar_battery");
    expect(battery.querySelector("svg")).not.toBeNull();
    expect(battery).toHaveTextContent("charging");
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, batteryPct: null } }));
    await waitFor(() => expect(screen.queryByTestId("parent_bar_battery")).toBeNull());
  });

  it("never says 'All quiet' while the microphone is silent, and hatches the strip", async () => {
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, micSilent: true } }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_headline")).toHaveTextContent("Can't hear the room");
    expect(screen.getByTestId("parent_meter")).toHaveAttribute("data-state", "mic_silent");
    expect(screen.getByTestId("parent_meter")).toHaveAccessibleName("Microphone silent");
    expect(screen.getByTestId("parent_banner_mic_silent")).toHaveAttribute("role", "status");
  });

  it("shows how long the monitoring has run, only while connected", async () => {
    c.parent.update((p) => ({
      ...p,
      monitoringSinceElapsedMs: elapsedAt(Date.now() - 87 * 60_000),
    }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_monitoring_for")).toHaveTextContent(
      "Monitoring for 87 min",
    );
    c.parent.update((p) => ({ ...p, link: link({ phase: "reconnecting", level: 0 }) }));
    await waitFor(() => expect(screen.queryByTestId("parent_monitoring_for")).toBeNull());
    expect(screen.getByTestId("parent_meter")).toHaveAttribute("data-state", "offline");
  });

  it("says when the alerts were last tested", async () => {
    c.settings.update((st) => ({ ...st, lastTestWallMs: Date.now() }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_last_test")).toHaveTextContent(/Alerts tested \d/);
  });

  it("puts the settings gear last in the tab order and opens Settings", async () => {
    open("/parent", c);
    const night = await screen.findByTestId("parent_black_open");
    const gear = screen.getByTestId("settings_gear");
    expect(gear).toHaveAccessibleName("Settings");
    expect(night.compareDocumentPosition(gear) & Node.DOCUMENT_POSITION_FOLLOWING).toBeTruthy();
    expect(screen.queryByTestId("parent_settings")).toBeNull();
    await fireEvent.click(gear);
    await waitFor(() => expect(window.location.pathname).toBe("/settings"));
  });

  it("turns the headline into 'last contact' and disables Listen when the link is down", async () => {
    open("/parent", c);
    c.parent.update((p) => ({
      ...p,
      link: link({ phase: "reconnecting", level: 1, lastAliveElapsedMs: elapsedAt(Date.now()) }),
      quietSinceWallMs: null,
    }));
    await waitFor(() =>
      expect(screen.getByTestId("parent_headline")).toHaveTextContent(/Last contact \d/),
    );
    expect(screen.getByTestId("parent_headline")).not.toHaveTextContent("All quiet");
    expect(screen.getByTestId("parent_listen")).toBeDisabled();
    expect(screen.getByTestId("parent_listen")).toHaveTextContent("Listen when connected");
  });

  // spec: audio-monitoring/one-tap-at-3-am
  it("starts Listen with one tap and then shows the line with +1 min and Stop", async () => {
    open("/parent", c);
    const listen = await screen.findByTestId("parent_listen");
    expect(listen).toHaveTextContent("Listen in for 1 min");
    await fireEvent.click(listen);
    expect(c.calls).toContainEqual(["setListen", "on"]);
    c.parent.update((p) => ({
      ...p,
      listen: "on",
      listenUntilElapsedMs: elapsedAt(Date.now() + 59_000),
    }));
    expect(await screen.findByTestId("listen_line")).toHaveTextContent(/Listening, (5[5-9]|60) s/);
    expect(screen.getByTestId("listen_extend_button")).toHaveTextContent("+1 min");
    expect(screen.getByTestId("listen_stop_button")).toHaveTextContent("Stop");
    expect(screen.getByTestId("parent_listen")).toHaveAttribute("data-listen", "on");
  });

  // spec: audio-monitoring/extending-listen
  it("sends +1 min and Stop to the controller", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_listen");
    c.parent.update((p) => ({
      ...p,
      listen: "on",
      listenUntilElapsedMs: elapsedAt(Date.now() + 30_000),
    }));
    await fireEvent.click(await screen.findByTestId("listen_extend_button"));
    expect(c.calls).toContainEqual(["extendListen"]);
    await fireEvent.click(screen.getByTestId("listen_stop_button"));
    expect(c.calls).toContainEqual(["setListen", "off"]);
  });

  it("has no hold or slide gesture on Listen", async () => {
    open("/parent", c);
    const listen = await screen.findByTestId("parent_listen");
    await fireEvent.pointerDown(listen, { pointerId: 1, button: 0, clientY: 300 });
    await fireEvent.pointerUp(listen, { pointerId: 1, button: 0, clientY: 200 });
    expect(c.calls.filter((call) => call[0] === "setListen")).toEqual([]);
  });

  it("covers the monitor with the sound gate until the sound is unlocked, bar and dock stay", async () => {
    c.soundUnlocked.set(false);
    open("/parent", c);
    const gate = await screen.findByTestId("sound_gate");
    expect(gate).toHaveTextContent("Alert sound is off");
    expect(screen.getByTestId("sound_gate_unlock")).toHaveTextContent("Tap to turn on alert sound");
    // The status bar and the dock are still there; the hero and the strip are covered.
    expect(screen.getByTestId("parent_bar")).toBeInTheDocument();
    expect(screen.getByTestId("parent_listen")).toBeInTheDocument();
    expect(screen.queryByTestId("parent_headline")).toBeNull();
    expect(screen.queryByTestId("parent_banner_browser_sound_gate")).toBeNull();
    await fireEvent.click(screen.getByTestId("sound_gate_unlock"));
    expect(c.calls).toContainEqual(["unlockSound"]);
    await waitFor(() => expect(screen.queryByTestId("sound_gate")).toBeNull());
    expect(screen.getByTestId("parent_headline")).toBeInTheDocument();
  });

  it("unlocks the sound on the first tap of any control", async () => {
    c.soundUnlocked.set(false);
    open("/parent", c);
    await screen.findByTestId("sound_gate");
    await fireEvent.click(screen.getByTestId("parent_overflow"));
    expect(c.calls).toContainEqual(["unlockSound"]);
    await waitFor(() => expect(screen.queryByTestId("sound_gate")).toBeNull());
  });

  // spec: parent-alerts/tap-starts-quiet-for-10-minutes
  it("starts Quiet with one tap on the tile, then the chip ends it", async () => {
    open("/parent", c);
    const tile = await screen.findByTestId("alert_pause_button");
    expect(tile).toHaveAccessibleName("Quiet");
    await fireEvent.click(tile);
    expect(c.calls).toContainEqual(["startPause"]);
    expect(await screen.findByTestId("pause_banner")).toBeTruthy();
    expect(screen.getByTestId("pause_rule")).toHaveTextContent(
      "Only this device. Alerts again after 1 min of crying.",
    );
    await fireEvent.click(screen.getByTestId("quiet_chip"));
    expect(c.calls).toContainEqual(["endPause"]);
    expect(get(c.parent).pause).toBeNull();
  });

  // spec: parent-alerts/quiet-with-no-alert-running
  it("says the end time once, in the status line", async () => {
    open("/parent", c);
    const tile = await screen.findByTestId("alert_pause_button");
    expect(await screen.findByTestId("status_line")).toHaveTextContent(
      "Alerts on. Noise alerts you at once",
    );
    await fireEvent.click(tile);
    await waitFor(() =>
      expect(screen.getByTestId("status_line")).toHaveTextContent(/^Quiet until .+$/),
    );
    expect(screen.getByTestId("pause_banner")).not.toHaveTextContent("Quiet until");
  });

  // spec: parent-alerts/extending-quiet-is-capped-at-30-minutes-remaining
  it("extends Quiet from the banner with no duration to choose", async () => {
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("alert_pause_button"));
    await fireEvent.click(await screen.findByTestId("quiet_extend_button"));
    expect(c.calls).toContainEqual(["extendPause"]);
    expect(screen.queryByTestId("pause_duration_30")).toBeNull();
    expect(screen.queryByTestId("pause_end_button")).toBeNull();
  });

  // spec: parent-alerts/a-tap-on-the-quiet-chip-ends-quiet
  it("reads Alerts on. after a tap on the chip", async () => {
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("alert_pause_button"));
    await fireEvent.click(await screen.findByTestId("quiet_chip"));
    await waitFor(() =>
      expect(screen.getByTestId("pause_ended_note")).toHaveTextContent(/^Alerts on\.$/),
    );
  });

  // spec: parent-alerts/quiet-ends-at-its-time-in-a-quiet-room
  it("reads Alerts on again. Gentle until the time while the gentle start runs", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    c.parent.update((p) => ({ ...p, softWindowUntilWallMs: Date.now() + 600_000 }));
    await waitFor(() =>
      expect(screen.getByTestId("status_line")).toHaveTextContent(
        /^Alerts on again\. Gentle until .+$/,
      ),
    );
  });

  // spec: parent-alerts/sustained-crying-breaks-through-quiet
  it("reads Loud for 1 min. Quiet ended after a breakthrough", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    c.parent.update((p) => ({
      ...p,
      pauseEndedNoteUntilWallMs: Date.now() + 5_000,
      pauseEndedByTap: false,
    }));
    await waitFor(() =>
      expect(screen.getByTestId("pause_ended_note")).toHaveTextContent(
        /^Loud for 1 min\. Quiet ended$/,
      ),
    );
  });

  // spec: parent-alerts/tap-starts-quiet-for-10-minutes
  it("offers no Undo and no gentle-start setting", async () => {
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("alert_pause_button"));
    await screen.findByTestId("pause_banner");
    expect(screen.queryByTestId("parent_pause_snackbar")).toBeNull();
    expect(screen.queryByTestId("pause_undo_button")).toBeNull();
  });

  it("runs a test alert and asks whether it was heard", async () => {
    open("/settings", c);
    await openTestAlertFromSettings();
    expect(screen.getByTestId("sheet_probe")).toHaveTextContent("The baby device stays silent.");
    await fireEvent.click(screen.getByTestId("sheet_probe_run"));
    expect(c.calls).toContainEqual(["requestTestAlert"]);
    // The baby device answers with a test alert; its screen is the test confirmation.
    c.parent.update((p) => ({ ...p, noiseIsTest: true }));
    expect(await screen.findByTestId("test_alert_title")).toHaveTextContent("Test alert received");
    await fireEvent.click(screen.getByTestId("test_alert_ok"));
    const question = await screen.findByTestId("sheet_probe_question");
    await fireEvent.click(within(question).getByTestId("sheet_probe_yes"));
    expect(c.calls).toContainEqual(["reportTestResult", true]);
  });

  it("asks at once when the test only sounded on this device", async () => {
    c.parent.update((p) => ({ ...p, link: link({ phase: "reconnecting", level: 1 }) }));
    open("/settings", c);
    await openTestAlertFromSettings();
    await fireEvent.click(screen.getByTestId("sheet_probe_run"));
    const question = await screen.findByTestId("sheet_probe_question");
    expect(question).toHaveTextContent("Tested this device only");
    await fireEvent.click(within(question).getByTestId("sheet_probe_no"));
    expect(c.calls).toContainEqual(["reportTestResult", false]);
  });

  // spec: device-setup/one-stop-entry-on-each-monitor
  it("shows Stop monitoring on the monitor, none in More, and asks before it stops", async () => {
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    const sheet = await screen.findByTestId("sheet_more");
    expect(within(sheet).queryByTestId("parent_stop")).toBeNull();
    await fireEvent.click(within(sheet).getByTestId("sheet_close"));
    await fireEvent.click(screen.getByTestId("parent_stop"));
    const dialog = screen.getByTestId("dialog_stop");
    await fireEvent.click(within(dialog).getByTestId("dialog_stop_confirm"));
    expect(c.calls).toContainEqual(["stopMonitoring"]);
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });

  it("shows the missed-events summary after an outage and lets the user dismiss it", async () => {
    c.parent.update((p) => ({
      ...p,
      missed: { downMs: 120_000, count: 2, complete: true, endWallMs: null, loudest: 0.7 },
    }));
    open("/parent", c);
    const card = await screen.findByTestId("card_missed_events");
    expect(card).toHaveTextContent("While disconnected: 2 sounds");
    await fireEvent.click(within(card).getByRole("button"));
    expect(c.calls).toContainEqual(["dismissMissedEvents"]);
  });

  it("keeps the 'Connected again' card until OK and shows the sound result", async () => {
    c.parent.update((p) => ({
      ...p,
      restoredAfterMs: durationOf(108_000),
      missed: { downMs: 108_000, count: 0, complete: true, endWallMs: null, loudest: null },
    }));
    open("/parent", c);
    const card = await screen.findByTestId("restored_card");
    expect(card).toHaveTextContent("Connected again");
    expect(screen.getByTestId("restored_body")).toHaveTextContent(
      "Monitoring was interrupted for 1 min 48 s.",
    );
    expect(screen.getByTestId("restored_result")).toHaveTextContent(
      "The baby device heard no sound during that time.",
    );
    await fireEvent.click(screen.getByTestId("restored_ok"));
    expect(c.calls).toContainEqual(["dismissRestored"]);
    await waitFor(() => expect(screen.queryByTestId("restored_card")).toBeNull());
  });

  it("says sounds were heard, or that it does not know, without a count", async () => {
    c.parent.update((p) => ({
      ...p,
      restoredAfterMs: durationOf(90_000),
      missed: { downMs: 90_000, count: 2, complete: true, endWallMs: null, loudest: 0.7 },
    }));
    open("/parent", c);
    expect(await screen.findByTestId("restored_result")).toHaveTextContent("It heard 2 sounds.");
    c.parent.update((p) => ({
      ...p,
      missed: { downMs: 90_000, count: 2, complete: false, endWallMs: null, loudest: null },
    }));
    await waitFor(() =>
      expect(screen.getByTestId("restored_result")).toHaveTextContent(
        "We don't know whether there were sounds.",
      ),
    );
    expect(screen.getByTestId("restored_result")).not.toHaveTextContent("2");
  });

  it("replaces the card when the link drops again", async () => {
    c.parent.update((p) => ({ ...p, restoredAfterMs: durationOf(90_000) }));
    open("/parent", c);
    await screen.findByTestId("restored_card");
    c.parent.update((p) => ({
      ...p,
      restoredAfterMs: null,
      link: link({ phase: "reconnecting", level: 0, downSinceElapsedMs: elapsedAt(Date.now()) }),
    }));
    await waitFor(() => expect(screen.queryByTestId("restored_card")).toBeNull());
    expect(screen.getByTestId("parent_bar")).toHaveAttribute("data-state", "reconnecting");
  });

  it("shows at most two notices and folds the rest into a list", async () => {
    c.parent.update((p) => ({
      ...p,
      peer: { ...p.peer, unitWarnings: ["page_hidden", "wake_lock_off", "resumed_from_sleep"] },
    }));
    open("/parent", c);
    await screen.findByTestId("parent_bar");
    // The baby device's warnings come first; the plain keep-open note folds before any of them.
    expect(screen.getByTestId("parent_banner_unit_warning_page_hidden")).toBeInTheDocument();
    expect(screen.getByTestId("parent_banner_unit_warning_wake_lock_off")).toBeInTheDocument();
    expect(screen.queryByTestId("parent_banner_browser_keep_open")).toBeNull();
    const more = screen.getByTestId("parent_banner_more");
    expect(more).toHaveTextContent("+2 more");
    // The accessible name starts with the visible words and lists the folded notices.
    expect(more).toHaveAccessibleName(/^\+2 more.*Baby device woke from sleep/);
    await fireEvent.click(more);
    const list = screen.getByTestId("sheet_banners");
    expect(
      within(list).getByTestId("parent_banner_unit_warning_resumed_from_sleep"),
    ).toBeInTheDocument();
    expect(within(list).getByTestId("parent_banner_browser_keep_open")).toBeInTheDocument();
  });

  it("puts the keep-open note away for the page's life, but never the wake lock warning", async () => {
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_banner_browser_keep_open_action"));
    await waitFor(() => expect(screen.queryByTestId("parent_banner_browser_keep_open")).toBeNull());
    c.pageGuard.update((g) => ({ ...g, wakeLock: "lost" }));
    expect(await screen.findByTestId("parent_banner_browser_keep_open_lost")).toBeInTheDocument();
  });

  it("announces a warn notice through a status region and the security warning as an alert", async () => {
    c.parent.update((p) => ({
      ...p,
      securityWarning: true,
      readiness: ["alarm_volume_zero"],
    }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_banner_security")).toHaveAttribute("role", "alert");
    expect(screen.getByTestId("parent_banner_alarm_volume_zero")).toHaveAttribute("role", "status");
    // The note-level keep-open banner is folded and announces nothing.
    expect(screen.queryByTestId("parent_banner_browser_keep_open")).toBeNull();
  });

  it("shows the worst readiness issue, with Fix only where the page can act", async () => {
    c.parent.update((p) => ({ ...p, readiness: ["parent_battery_low", "never_tested"] }));
    open("/parent", c);
    expect(await screen.findByTestId("parent_banner_parent_battery_low")).toHaveTextContent(
      "This device's battery is low",
    );
    expect(screen.queryByTestId("parent_banner_parent_battery_low_action")).toBeNull();
    c.parent.update((p) => ({ ...p, readiness: ["never_tested"] }));
    await fireEvent.click(await screen.findByTestId("parent_banner_never_tested_action"));
    expect(await screen.findByTestId("sheet_probe")).toBeVisible();
  });
});

describe("room activity on the monitor", () => {
  const activeSince = (): number => Date.now() - 120_000;

  async function openActive(since: number = activeSince()) {
    const c = parentController();
    c.parent.update((p) => ({ ...p, roomActiveSinceWallMs: since }));
    open("/parent", c);
    const line = await screen.findByTestId("room_activity");
    return { c, line };
  }

  // spec: audio-monitoring/parent-sees-room-activity
  it("shows the calm line instead of 'All quiet' and plays no alert sound", async () => {
    const since = activeSince();
    const { c, line } = await openActive(since);
    // Selected by id; the time is built with the formatter the screen uses, not matched as copy.
    expect(line).toHaveTextContent("Activity in the room");
    expect(screen.getByTestId("parent_headline_since")).toHaveTextContent(
      formatClock(since, get(locale)),
    );
    expect(screen.queryByTestId("parent_headline")).toBeNull();
    expect(c.calls.map((x) => x[0])).not.toContain("stopAlertSound");
  });

  // spec: audio-monitoring/noise-alert-takes-precedence
  it("hides the line while a noise alert runs", async () => {
    const { c } = await openActive();
    c.parent.update((p) => ({ ...p, noiseAlertActive: true, noiseSinceWallMs: Date.now() }));
    await screen.findByTestId("alert_pause_button");
    expect(screen.queryByTestId("room_activity")).toBeNull();
  });

  // spec: audio-monitoring/activity-ends-with-the-link
  it("drops the line when the link is lost", async () => {
    const { c } = await openActive();
    c.parent.update((p) => ({
      ...p,
      roomActiveSinceWallMs: null,
      link: link({ phase: "reconnecting" }),
    }));
    await waitFor(() => expect(screen.queryByTestId("room_activity")).toBeNull());
  });

  // spec: audio-monitoring/baby-shows-nothing
  it("never shows the line on the baby screen", async () => {
    open("/baby", babyController());
    await screen.findByTestId("baby_status");
    expect(screen.queryByTestId("room_activity")).toBeNull();
  });
});
