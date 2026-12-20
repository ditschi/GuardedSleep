import { fireEvent, screen, waitFor } from "@testing-library/svelte";
import { tick } from "svelte";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { type LinkUi } from "../lib/contract";
import { type FakeController } from "../lib/contract/fake-controller";
import { elapsedToWall } from "../lib/ui/parent-view";
import { link, open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";
import { elapsedAt } from "../lib/time";

resetScreenAfterEach();

describe("S10 noise alert", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
  });

  function startNoise(): void {
    c.parent.update((p) => ({
      ...p,
      noiseAlertActive: true,
      noiseSinceWallMs: Date.now() - 1000,
      level: 0.8,
    }));
  }

  /** The parent monitor is up and a noise event starts. */
  async function noiseStarts(): Promise<void> {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    startNoise();
  }

  it("takes over the page with title, start time, meter and the pause", async () => {
    await noiseStarts();
    const alert = await screen.findByRole("alertdialog");
    expect(alert).toHaveAccessibleName("The child is making sound");
    expect(screen.getByTestId("alert_since")).toHaveTextContent(/since \d/);
    expect(screen.getByTestId("parent_noise_alert")).toHaveAttribute("data-palette", "noise");
    expect(screen.getByTestId("alert_pause_button")).toHaveTextContent("Quiet");
    expect(screen.queryByTestId("alert_close")).toBeNull();
    expect(screen.getByTestId("alert_meter")).toHaveAccessibleName("Sound level: loud");
    expect(screen.queryByTestId("parent_headline")).toBeNull();
    await waitFor(() => expect(screen.getByTestId("alert_title")).toHaveFocus());
  });

  // spec: parent-alerts/room-sound-label-while-not-connected
  it("does not claim a room sound while the link is not connected", async () => {
    await noiseStarts();
    await screen.findByRole("alertdialog");
    expect(screen.getByTestId("alert_label")).toHaveTextContent("Playing the room sound");
    c.parent.update((p) => ({ ...p, link: link({ phase: "connecting", level: 0 }) }));
    await waitFor(() =>
      expect(screen.getByTestId("alert_label")).not.toHaveTextContent("Playing the room sound"),
    );
    expect(screen.getByTestId("alert_label")).toHaveTextContent("No room sound: not connected");
    expect(screen.queryByTestId("alert_sentence")).toBeNull();
  });

  it("flashes the tab title while it is up and restores it after", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    const before = document.title;
    startNoise();
    await screen.findByRole("alertdialog");
    expect(document.title).toBe("Sound detected");
    await fireEvent.click(screen.getByTestId("alert_pause_button"));
    await waitFor(() => expect(document.title).toBe(before));
  });

  // spec: parent-alerts/quiet-during-a-running-alert
  it("starts Quiet from the alert and returns to the monitor", async () => {
    await noiseStarts();
    await fireEvent.click(await screen.findByTestId("alert_pause_button"));
    expect(c.calls).toContainEqual(["startPause"]);
    expect(await screen.findByTestId("parent_headline")).toBeInTheDocument();
    expect(screen.queryByRole("alertdialog")).toBeNull();
    // Quiet has no Undo.
    expect(screen.queryByTestId("pause_undo_button")).toBeNull();
  });

  it("shows a test alert as a calm confirmation, never as the child making sound", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    c.parent.update((p) => ({ ...p, noiseIsTest: true }));
    expect(await screen.findByTestId("test_alert_title")).toHaveTextContent("Test alert received");
    expect(screen.getByTestId("test_alert_silent")).toHaveTextContent(
      "The baby device stayed silent.",
    );
    expect(screen.queryByTestId("alert_since")).toBeNull();
    expect(screen.queryByTestId("alert_pause_button")).toBeNull();
    await fireEvent.click(screen.getByTestId("test_alert_ok"));
    expect(await screen.findByTestId("parent_headline")).toBeInTheDocument();
  });

  it("a real alert during a test takes over the screen", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    c.parent.update((p) => ({ ...p, noiseIsTest: true }));
    await screen.findByTestId("test_alert_title");
    startNoise();
    expect(await screen.findByTestId("alert_title")).toHaveTextContent("The child is making sound");
    expect(screen.queryByTestId("test_alert_title")).toBeNull();
  });

  it("shows the alert again for the next noise event", async () => {
    await noiseStarts();
    await fireEvent.click(await screen.findByTestId("alert_pause_button"));
    await screen.findByTestId("parent_headline");
    c.parent.update((p) => ({ ...p, noiseAlertActive: false }));
    await tick();
    startNoise();
    expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
  });

  it("lets the parent listen from the alert", async () => {
    await noiseStarts();
    await fireEvent.click(await screen.findByTestId("alert_listen"));
    expect(c.calls).toContainEqual(["setListen", "on"]);
  });

  // spec: parent-alerts/noise-during-listen-alerts-at-once
  it("keeps the alert screen while listening and offers +1 min and Stop on it", async () => {
    await noiseStarts();
    c.parent.update((p) => ({
      ...p,
      listen: "on",
      listenUntilElapsedMs: elapsedAt(Date.now() + 40_000),
    }));
    expect(await screen.findByRole("alertdialog")).toBeInTheDocument();
    expect(await screen.findByTestId("listen_line")).toHaveTextContent(
      /Listening, (3[5-9]|4[0-2]) s/,
    );
    await fireEvent.click(screen.getByTestId("listen_extend_button"));
    expect(c.calls).toContainEqual(["extendListen"]);
  });
});

describe("S11 connection alert", () => {
  let c: FakeController;
  beforeEach(() => {
    c = parentController();
  });

  /** The parent monitor is up and the link is lost. */
  async function alarmRaised(over: Partial<LinkUi> = {}): Promise<HTMLElement> {
    open("/parent", c);
    lose(over);
    return screen.findByRole("alertdialog");
  }

  /** Down for 2 min with the core's timing fields: the next level (loud alarm) is 60 s ahead. */
  function lose(over: Partial<LinkUi> = {}): void {
    const now = Date.now();
    c.parent.update((p) => ({
      ...p,
      link: link({
        phase: "reconnecting",
        level: 2,
        lastAliveElapsedMs: elapsedAt(now - 120_500),
        downSinceElapsedMs: elapsedAt(now - 120_500),
        nextLevelAtElapsedMs: elapsedAt(now + 60_000),
        causeHint: "peer_absent",
        ...over,
      }),
      quietSinceWallMs: null,
    }));
  }

  it("takes over the page with label, headline, counter and the next stage", async () => {
    // A frozen Date keeps the counter at 2:00 however long rendering takes under load; the
    // ticker's interval stays real, so findBy* polling is unaffected.
    vi.useFakeTimers({ toFake: ["Date"] });
    try {
      open("/parent", c);
      await screen.findByTestId("parent_headline");
      lose();
      const alarm = await screen.findByRole("alertdialog");
      expect(alarm).toHaveAccessibleName("Please check on the child");
      expect(screen.getByTestId("link_alarm_since")).toHaveTextContent("2:00");
    } finally {
      vi.useRealTimers();
    }
    expect(screen.getByTestId("alert_label")).toHaveTextContent("This device is sounding an alert");
    expect(screen.getByTestId("link_alarm_since")).toHaveTextContent("without connection");
    expect(screen.getByTestId("link_alarm_sentence")).toHaveTextContent(
      "You can't hear the child. Loud alarm at",
    );
    expect(screen.getByTestId("link_alarm_cause")).toHaveTextContent(
      "The baby device isn't online.",
    );
    expect(screen.getByTestId("link_alarm_step")).toHaveTextContent("plugged in");
  });

  it("names a blocked path, keeps Try now and does not replace the alarm", async () => {
    // spec: signaling-relay/no-direct-path-between-the-networks
    await alarmRaised({ causeHint: "media_blocked" });
    expect(screen.getByTestId("link_alarm_cause")).toHaveAttribute("data-cause", "media_blocked");
    expect(screen.getByTestId("parent_link_alarm")).toBeInTheDocument();
    // The TURN setting lives under Advanced in Settings, never on the troubleshooter card.
    expect(screen.queryByTestId("settings_turn")).toBeNull();
    await fireEvent.click(screen.getByTestId("link_alarm_try_now"));
    expect(c.calls).toContainEqual(["tryReconnectNow"]);
  });

  it("states the counter in words and keeps it out of every live region", async () => {
    open("/parent", c);
    lose();
    const counter = await screen.findByTestId("link_alarm_since");
    expect(counter).toHaveTextContent("2 minutes");
    expect(counter.closest("[aria-live], [role=alert], [role=status]")).toBeNull();
    expect(counter).not.toHaveAttribute("aria-live");
  });

  it("shows the next-stage time as next_level_at_ms on the wall clock", async () => {
    open("/parent", c);
    const at = elapsedAt(Date.now() + 90_000);
    lose({ nextLevelAtElapsedMs: at });
    const expected = new Intl.DateTimeFormat("en", { hour: "2-digit", minute: "2-digit" }).format(
      elapsedToWall(at, { elapsedMs: elapsedAt(Date.now()), wallMs: Date.now() }),
    );
    expect(await screen.findByTestId("link_alarm_sentence")).toHaveTextContent(expected);
  });

  it("names the loud alarm at level 3 without a level number", async () => {
    const alarm = await alarmRaised({ level: 3, nextLevelAtElapsedMs: null });
    expect(alarm).toHaveAccessibleName("Still no connection");
    expect(screen.getByTestId("alert_label")).toHaveTextContent("Loud alarm sounding");
    expect(screen.getByTestId("link_alarm_sentence")).toHaveTextContent("Go to the child now.");
    expect(alarm).not.toHaveTextContent(/level/i);
  });

  it("says 'Couldn't connect' when monitoring never started", async () => {
    open("/parent", c);
    lose({ phase: "connecting", lastAliveElapsedMs: null });
    expect(await screen.findByRole("alertdialog")).toHaveAccessibleName("Couldn't connect");
    expect(screen.getByTestId("link_alarm_sentence")).toHaveTextContent(
      "Monitoring never started.",
    );
  });

  it("acknowledges with 'I'm checking' and then stays red as 'Alarm paused'", async () => {
    open("/parent", c);
    lose();
    await fireEvent.click(await screen.findByTestId("link_alarm_ack"));
    expect(c.calls).toContainEqual(["acknowledgeAlarm"]);
    c.parent.update((p) => ({
      ...p,
      link: {
        ...p.link,
        nextLevelAtElapsedMs: null,
        acknowledgedUntilElapsedMs: elapsedAt(Date.now() + 300_000),
      },
    }));
    await waitFor(() =>
      expect(screen.getByTestId("alert_label")).toHaveTextContent("Alarm paused"),
    );
    expect(screen.getByTestId("link_alarm_title")).toHaveTextContent("Comes back at");
    expect(screen.queryByTestId("link_alarm_ack")).toBeNull();
    expect(screen.getByTestId("parent_link_alarm")).toBeInTheDocument();
  });

  it("folds the further steps behind a disclosure button with an expanded state", async () => {
    open("/parent", c);
    lose();
    const more = await screen.findByTestId("link_alarm_more_steps");
    expect(more).toHaveAttribute("aria-expanded", "false");
    expect(screen.queryByTestId("link_alarm_more_0")).toBeNull();
    await fireEvent.click(more);
    expect(more).toHaveAttribute("aria-expanded", "true");
    expect(await screen.findByTestId("link_alarm_more_0")).toHaveTextContent("Is it on Wi-Fi?");
    expect(screen.getByTestId("link_alarm_more_0")).toHaveFocus();
  });

  it("'Try now' resets the backoff through the existing input", async () => {
    open("/parent", c);
    lose();
    await fireEvent.click(await screen.findByTestId("link_alarm_try_now"));
    expect(c.calls).toContainEqual(["tryReconnectNow"]);
  });

  it("asks before it stops: the confirmation silences and acknowledges nothing", async () => {
    open("/parent", c);
    lose({ level: 3, nextLevelAtElapsedMs: null });
    await fireEvent.click(await screen.findByTestId("link_alarm_stop"));
    expect(await screen.findByTestId("dialog_stop")).toBeVisible();
    // Opening the confirmation did not touch the alarm; "Keep monitoring" returns to it unchanged.
    expect(c.calls.map((x) => x[0])).not.toContain("acknowledgeAlarm");
    expect(c.calls.map((x) => x[0])).not.toContain("stopAlertSound");
    expect(c.calls.map((x) => x[0])).not.toContain("stopMonitoring");
    await fireEvent.click(screen.getByTestId("dialog_stop_cancel"));
    expect(screen.getByTestId("parent_link_alarm")).toBeInTheDocument();
    expect(c.calls.map((x) => x[0])).not.toContain("stopMonitoring");
  });

  it("stops monitoring from the alarm only after the confirmation", async () => {
    open("/parent", c);
    lose();
    await fireEvent.click(await screen.findByTestId("link_alarm_stop"));
    await fireEvent.click(await screen.findByTestId("dialog_stop_confirm"));
    expect(c.calls).toContainEqual(["stopMonitoring"]);
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });

  it("'Wrong connection?' on the red screen goes through the stop confirmation", async () => {
    open("/parent", c);
    lose({ phase: "connecting", lastAliveElapsedMs: null });
    await fireEvent.click(await screen.findByTestId("link_alarm_wrong_connection"));
    expect(c.calls.map((x) => x[0])).not.toContain("chooseAnotherConnection");
    await fireEvent.click(await screen.findByTestId("dialog_choose_other_confirm"));
    expect(c.calls).toContainEqual(["chooseAnotherConnection"]);
  });

  it("'Wrong connection?' on the blue monitor stops with one tap", async () => {
    c.parent.update((p) => ({ ...p, link: link({ phase: "connecting", level: 0 }) }));
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_choose_other_connection"));
    expect(c.calls).toContainEqual(["chooseAnotherConnection"]);
  });

  it("puts the lost connection before a noise alert", async () => {
    open("/parent", c);
    await screen.findByTestId("parent_headline");
    c.parent.update((p) => ({ ...p, noiseAlertActive: true, noiseSinceWallMs: Date.now() }));
    await screen.findByTestId("alert_title");
    lose();
    expect(await screen.findByTestId("link_alarm_title")).toBeInTheDocument();
    expect(screen.queryByTestId("alert_title")).toBeNull();
  });

  it("tells the parent that the baby device stopped, and closes with OK", async () => {
    open("/parent", c);
    c.parent.update((p) => ({ ...p, link: link({ phase: "peer_stopped" }) }));
    const alarm = await screen.findByRole("alertdialog");
    expect(alarm).toHaveAccessibleName("Baby device stopped monitoring");
    expect(screen.queryByTestId("link_alarm_ack")).toBeNull();
    await fireEvent.click(screen.getByTestId("link_alarm_ok"));
    expect(await screen.findByTestId("parent_headline")).toBeInTheDocument();
    expect(screen.getByTestId("parent_bar")).toHaveTextContent("Stopped");
  });

  it("'OK, stop here too' acknowledges through the core and leaves for the start page", async () => {
    open("/parent", c);
    c.parent.update((p) => ({ ...p, link: link({ phase: "peer_stopped" }) }));
    await screen.findByRole("alertdialog");
    // The stopped notice has no separate stop button: the primary answer is the acknowledgment.
    expect(screen.queryByTestId("link_alarm_stop")).toBeNull();
    await fireEvent.click(screen.getByTestId("link_alarm_stop_here"));
    expect(c.calls).toContainEqual(["acknowledgePeerStopped"]);
    expect(c.calls.map((x) => x[0])).not.toContain("stopMonitoring");
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });

  it("a lost connection has no path that stops monitoring without the confirmation", async () => {
    open("/parent", c);
    lose();
    await screen.findByTestId("link_alarm_title");
    expect(screen.queryByTestId("link_alarm_stop_here")).toBeNull();
    await fireEvent.click(screen.getByTestId("link_alarm_stop"));
    expect(c.calls.map((x) => x[0])).not.toContain("stopMonitoring");
    expect(c.calls.map((x) => x[0])).not.toContain("acknowledgePeerStopped");
  });

  it("warns about an almost empty baby device battery", async () => {
    open("/parent", c);
    c.parent.update((p) => ({ ...p, peer: { ...p.peer, batteryPct: 3, charging: false } }));
    const alarm = await screen.findByRole("alertdialog");
    expect(alarm).toHaveAccessibleName("The baby device is almost empty");
    expect(screen.getByTestId("battery_alert_template")).toHaveAttribute("data-palette", "battery");
    expect(screen.getByTestId("battery_alert_counter")).toHaveTextContent("3%");
    // Not snoozable: no pause buttons on this screen.
    expect(screen.queryByTestId("alert_snooze_10")).toBeNull();
    await fireEvent.click(screen.getByTestId("battery_alert_ok"));
    expect(await screen.findByTestId("parent_headline")).toBeInTheDocument();
  });

  it("asks to pair again when the key no longer matches", async () => {
    open("/parent", c);
    c.parent.update((p) => ({
      ...p,
      link: link({ phase: "failed_needs_user", failureKey: "pairing_key_mismatch" }),
    }));
    await fireEvent.click(await screen.findByTestId("link_alarm_pair_again"));
    expect(c.calls).toContainEqual(["forgetPairing"]);
    await waitFor(() => expect(window.location.pathname).toBe("/parent/pair"));
  });

  it("opens the reconnect help from the monitor while the connection is in trouble", async () => {
    open("/parent", c);
    c.parent.update((p) => ({
      ...p,
      link: link({ phase: "reconnecting", level: 1, lastAliveElapsedMs: elapsedAt(Date.now()) }),
    }));
    await fireEvent.click(await screen.findByTestId("parent_help_reconnect"));
    expect(screen.getByTestId("sheet_help_reconnect")).toHaveTextContent(
      "Is the baby device on and showing GuardedSleep?",
    );
  });
});
