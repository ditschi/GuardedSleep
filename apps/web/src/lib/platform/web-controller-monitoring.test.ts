import { get, writable } from "svelte/store";
import { describe, expect, it } from "vitest";
import type { DeviceBattery } from "../contract";
import { WebController } from "./web-controller";
import {
  RELAY,
  RELAY_MAILBOX,
  emit,
  emitStatus,
  flush,
  pairedParent,
  realCore,
  setup,
  startBabyPairing,
  submitInvite,
} from "../../test/controller-fixtures";

describe("WebController: monitoring", () => {
  it("restarts from the in-memory pairing with paired_before set", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.stopMonitoring();
    expect(get(t.controller.app).monitoring).toBe(false);
    t.time.advance(600);
    await flush();
    t.controller.startMonitoring();
    await flush();
    expect(get(t.controller.app).monitoring).toBe(true);
    expect(t.core.configs).toHaveLength(2);
    expect(t.core.configs[1]).toMatchObject({ role: "parent", paired_before: true });
    expect(t.core.configs[1]?.psk_b64url).toBe(t.core.configs[0]?.psk_b64url);
  });

  it("does nothing without a pairing, and forgetting one removes it", async () => {
    const t = setup();
    t.controller.chooseRole("parent");
    t.controller.startMonitoring();
    await flush();
    expect(t.core.configs).toHaveLength(0);
    await pairedParent(t);
    t.controller.forgetPairing();
    expect(get(t.controller.app)).toMatchObject({ paired: false, monitoring: false });
    t.controller.startMonitoring();
    await flush();
    expect(t.core.configs).toHaveLength(1);
  });

  it("switching the role forgets the pairing", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.chooseRole("baby");
    expect(get(t.controller.app)).toMatchObject({ role: "baby", paired: false });
  });

  it("stop announces the stop to the peer and silences the alerts", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.stopMonitoring();
    expect(t.core.types()).toContain("stop");
    expect(t.alerts.log).toContain("clear");
    expect(t.network.stopped).toBeGreaterThan(0);
  });

  it("the network coming back is an input for the core, not a decision here", async () => {
    const t = setup();
    await pairedParent(t);
    t.network.fire();
    expect(t.core.types()).toContain("network_available");
    t.controller.tryReconnectNow();
    expect(t.core.types().filter((x) => x === "network_available")).toHaveLength(2);
  });

  it("the link config follows the settings within the core's limits", async () => {
    const t = setup();
    t.controller.updateSettings((s) => ({
      ...s,
      heartbeatSeconds: 10,
      threshold: 0.3,
      holdSeconds: 7,
    }));
    await pairedParent(t);
    expect(t.core.configs[0]).toMatchObject({
      heartbeat_interval_ms: 10_000,
      noise_threshold: 0.3,
      noise_hold_ms: 7_000,
    });
    const hb = t.core.configs[0]?.heartbeat_interval_ms ?? 0;
    expect(t.core.configs[0]?.alarm_after_ms).toBeGreaterThanOrEqual(2 * hb + 5_000 + 20_000);
    // Out-of-range heartbeats are clamped, never passed through.
    const low = setup();
    low.controller.updateSettings((s) => ({ ...s, heartbeatSeconds: 1 }));
    await pairedParent(low);
    expect(low.core.configs[0]?.heartbeat_interval_ms).toBe(5_000);
    const high = setup();
    high.controller.updateSettings((s) => ({ ...s, heartbeatSeconds: 15 }));
    await pairedParent(high);
    expect(high.core.configs[0]?.heartbeat_interval_ms).toBe(10_000);
  });

  it("the pairing record is the only mailbox source: the advanced list never overrides an invite", async () => {
    const t = setup();
    t.controller.updateSettings((s) => ({
      ...s,
      advancedEnabled: true,
      signalingUrls: ["wss://mine.example"],
    }));
    await submitInvite(t, { fill: 5, mailboxes: [RELAY_MAILBOX] });
    expect(t.core.configs[0]?.mailboxes).toEqual([RELAY_MAILBOX]);
  });

  it("a stored record without mailboxes starts with none: no fallback to a default or a setting", async () => {
    const t = setup({ defaultUrls: ["wss://default.example"] });
    t.controller.updateSettings((s) => ({ ...s, signalingUrls: ["wss://mine.example"] }));
    t.controller.chooseRole("parent");
    // An invite whose only mailbox is unusable here yields an empty record.
    t.core.parseInvite = (text, now) => {
      const parsed = realCore.parseInvite(text, now);
      return parsed.ok ? { ...parsed, invite: { ...parsed.invite, mailboxes: [] } } : parsed;
    };
    const invite = realCore.buildInvite(new Uint8Array(32).fill(5), [RELAY_MAILBOX], 1e10);
    if (!invite.ok) throw new Error("invite");
    t.controller.submitPairingCode(invite.text);
    await flush();
    expect(t.core.configs[0]?.mailboxes).toEqual([]);
  });

  it("ignores invite hosts outside the deployment CSP connect-src", async () => {
    const t = setup({ connectAllowed: (url) => url.startsWith("wss://relay.test") });
    t.controller.chooseRole("parent");
    const invite = realCore.buildInvite(
      new Uint8Array(32).fill(6),
      [RELAY_MAILBOX, { kind: "relay", url: "wss://elsewhere.example/x" }],
      1e10,
    );
    if (!invite.ok) throw new Error("invite");
    t.controller.submitPairingCode(invite.text);
    await flush();
    expect(t.core.configs[0]?.mailboxes).toEqual([RELAY_MAILBOX]);
  });

  describe("the project server and its off switch", () => {
    const PROJECT = "wss://gs.project.test/signaling";
    const projectServer = { mailboxUrl: PROJECT, host: "gs.project.test", enabled: true };

    it("a build that offers it puts it into new invites, the own /signaling otherwise", () => {
      const on = setup({ projectServer });
      on.controller.chooseRole("baby");
      on.controller.startPairing();
      const p = realCore.parseInvite(
        get(on.controller.pairing)?.codePayload ?? "",
        on.time.wallMs() / 1000,
      );
      expect(p.ok && p.invite.mailboxes.map((m) => m.url)).toEqual([PROJECT]);

      const off = setup({ projectServer: { ...projectServer, enabled: false } });
      off.controller.chooseRole("baby");
      off.controller.startPairing();
      const q = realCore.parseInvite(
        get(off.controller.pairing)?.codePayload ?? "",
        off.time.wallMs() / 1000,
      );
      expect(q.ok && q.invite.mailboxes.map((m) => m.url)).toEqual([RELAY]);
    });

    it("on: new invites leave it out and the switch reaches the core as only_local", async () => {
      const baby = setup({ projectServer });
      baby.controller.updateSettings((x) => ({ ...x, onlyLocal: true }));
      await startBabyPairing(baby);
      expect(baby.core.configs[0]?.mailboxes).toEqual([RELAY_MAILBOX]);
      expect(baby.core.configs[0]?.only_local).toBe(true);
      expect(baby.core.configs[0]?.project_host).toBe("gs.project.test");
    });

    it("on: an invite built with the project server in the advanced list is filtered", () => {
      const baby = setup({ projectServer });
      baby.controller.updateSettings((x) => ({
        ...x,
        onlyLocal: true,
        advancedEnabled: true,
        signalingUrls: [PROJECT, RELAY],
      }));
      baby.controller.chooseRole("baby");
      baby.controller.startPairing();
      const p = realCore.parseInvite(
        get(baby.controller.pairing)?.codePayload ?? "",
        baby.time.wallMs() / 1000,
      );
      expect(p.ok && p.invite.mailboxes.map((m) => m.url)).toEqual([RELAY]);
    });

    it("off: a project-server entry in an invite is used", async () => {
      const parent = setup({ projectServer });
      parent.controller.chooseRole("parent");
      const invite = realCore.buildInvite(
        new Uint8Array(32).fill(8),
        [{ kind: "relay", url: PROJECT }],
        1e10,
      );
      if (!invite.ok) throw new Error("invite");
      parent.controller.submitPairingCode(invite.text);
      await flush();
      expect(parent.core.configs[0]?.mailboxes).toEqual([{ kind: "relay", url: PROJECT }]);
      expect(parent.core.configs[0]?.only_local).toBe(false);
      expect(parent.core.configs[0]?.project_host).toBeUndefined();
    });
  });
});

describe("WebController: contract state from the core", () => {
  it("parent: status and events reach the parent store", async () => {
    const t = setup();
    await pairedParent(t);
    expect(get(t.controller.parent).link.phase).toBe("connected");
    t.core.script = () => [
      emitStatus({ state: "reconnecting", level: 2, cause: "server_unreachable" }),
      { type: "emit", event: { type: "link_lost", down_ms: 61_000 } },
    ];
    t.time.advance(250);
    expect(get(t.controller.parent).link).toMatchObject({
      phase: "reconnecting",
      level: 2,
      causeHint: "server_unreachable",
    });
    expect(t.alerts.log).toContain("linkState");
  });

  it("baby: status and the mic level reach the baby store", async () => {
    const t = setup();
    t.controller.chooseRole("baby");
    t.core.script = () => [emitStatus({ state: "connected" })];
    t.controller.startPairing();
    await flush();
    t.time.advance(250);
    expect(get(t.controller.baby).link.phase).toBe("connected");
    t.medias[0]!.micRms = 0.25;
    t.time.advance(100);
    expect(get(t.controller.baby).micLevel).toBeCloseTo(0.25);
    expect(t.core.types()).toContain("audio_level");
  });

  // spec: parent-invite/web-baby
  it("baby: the browser offers no add action and never opens an invite", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.controller.addParentDevice();
    t.time.advance(250);
    expect(get(t.controller.baby).invite).toBeNull();
    expect(t.core.types().filter((x) => x.includes("invite"))).toEqual([]);
  });

  it("baby: a browser reports its own device status, never a ringer", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.time.advance(2_000);
    const sent = t.core.inputs.find((i) => i.type === "device_status");
    expect(sent).toEqual({ type: "device_status", status: {} });
  });

  it("listen, pause, acknowledge, silence and probe become core inputs", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.setListen("on");
    t.controller.startPause();
    t.controller.endPause();
    t.controller.acknowledgeAlarm();
    t.controller.requestSilenceBaby();
    t.controller.requestTestAlert();
    const inputs = t.core.inputs.filter((i) => i.type !== "tick" && i.type !== "start");
    // The setting goes to the core when the session starts and again before a probe, which is
    // judged against what is running.
    const setting = {
      type: "set_alert_setting",
      vibration: { on: true, delay_ms: 0 },
      sound: { on: true, delay_ms: 0 },
    };
    expect(inputs).toEqual([
      setting,
      { type: "set_adapt_start_volume", enabled: false },
      { type: "set_microphone_allowed", allowed: false },
      { type: "set_listen", enabled: true },
      { type: "start_pause" },
      { type: "end_pause" },
      { type: "acknowledge_alarm" },
      { type: "request_quiet" },
      setting,
      { type: "request_probe" },
    ]);
    expect(get(t.controller.parent).listen).toBe("on");
    expect(get(t.controller.parent).silenceRequest).toBe("pending");
  });

  it("fills parent_battery_low from the own battery reading, not while charging", async () => {
    const battery = writable<DeviceBattery | null>(null);
    const t = setup({ battery });
    expect(get(t.controller.parent).readiness).toEqual([]);
    battery.set({ pct: 19, charging: false });
    expect(get(t.controller.parent).readiness).toEqual(["parent_battery_low"]);
    expect(get(t.controller.parent).ownBatteryPct).toBe(19);
    battery.set({ pct: 19, charging: true });
    expect(get(t.controller.parent).readiness).toEqual([]);
    battery.set({ pct: 20, charging: false });
    expect(get(t.controller.parent).readiness).toEqual([]);
    battery.set({ pct: 12, charging: null });
    expect(get(t.controller.parent).readiness).toEqual(["parent_battery_low"]);
  });

  it("baby: remembers that the charger was plugged in during the run, and forgets it with the run", async () => {
    const battery = writable<DeviceBattery | null>(null);
    const t = setup({ battery });
    await startBabyPairing(t);
    expect(get(t.controller.baby).chargerSeen).toBe(false);
    battery.set({ pct: 80, charging: false });
    expect(get(t.controller.baby).chargerSeen).toBe(false);
    battery.set({ pct: 81, charging: true });
    expect(get(t.controller.baby).chargerSeen).toBe(true);
    // Pulled again: the flag stays, which is what "not charging" needs.
    battery.set({ pct: 80, charging: false });
    expect(get(t.controller.baby).chargerSeen).toBe(true);
    // A new run starts clean, and a charger plugged in at its start counts as seen.
    battery.set({ pct: 80, charging: false });
    t.controller.refreshPairingCode();
    await flush();
    expect(get(t.controller.baby).chargerSeen).toBe(false);
    battery.set({ pct: 79, charging: true });
    t.controller.refreshPairingCode();
    await flush();
    expect(get(t.controller.baby).chargerSeen).toBe(true);
  });

  it("the parent run never tracks the charger", async () => {
    const battery = writable<DeviceBattery | null>({ pct: 50, charging: true });
    const t = setup({ battery });
    await pairedParent(t);
    battery.set({ pct: 51, charging: true });
    expect(get(t.controller.baby).chargerSeen).toBe(false);
  });

  it("counts 'Monitoring for' from the start of a parent run", async () => {
    const t = setup();
    t.time.advance(5_000);
    await pairedParent(t);
    expect(get(t.controller.parent).monitoringSinceElapsedMs).not.toBeNull();
    expect(get(t.controller.parent).monitoringSinceElapsedMs).toBeLessThanOrEqual(t.time.now);
  });

  it("listen is refused while the link is down", async () => {
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [emitStatus({ state: "reconnecting", level: 1 })];
    t.time.advance(250);
    t.controller.setListen("on");
    expect(get(t.controller.parent).listen).toBe("off");
    expect(t.core.inputs.some((i) => i.type === "set_listen")).toBe(false);
  });

  it("a test alert without a link runs the local chain and records the time", async () => {
    const t = setup();
    t.controller.chooseRole("parent");
    t.controller.requestTestAlert();
    expect(t.alerts.noise).toEqual([["new", true]]);
    expect(get(t.controller.settings).lastTestWallMs).toBe(t.time.wallMs());
  });

  it("a probe from the baby sets the last test time", async () => {
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [
      {
        type: "emit",
        event: {
          type: "noise_alert",
          rms: 0.5,
          probe: true,
          event_id: 1,
          continued: false,
        },
      },
    ];
    t.time.advance(250);
    expect(get(t.controller.settings).lastTestWallMs).toBe(t.time.wallMs());
    expect(get(t.controller.parent)).toMatchObject({ noiseAlertActive: false, noiseIsTest: true });
  });

  it("baby settings changes reach the core's noise gate", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.controller.updateSettings((s) => ({ ...s, threshold: 0.4, holdSeconds: 9 }));
    expect(t.core.inputs).toContainEqual({
      type: "set_noise_gate",
      threshold: 0.4,
      hold_ms: 9_000,
      window_ms: 20_000,
    });
    expect(get(t.controller.baby)).toMatchObject({ threshold: 0.4, holdSeconds: 9 });
  });

  // spec: audio-monitoring/web-baby-follows-the-tail-rules
  it("a baby's audio tail change reaches the core as set_audio_tail", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.controller.updateSettings((s) => ({ ...s, audioTailSeconds: 30 }));
    expect(t.core.inputs).toContainEqual({ type: "set_audio_tail", tail_ms: 30_000 });
  });

  // spec: audio-monitoring/web-baby-follows-the-tail-rules
  it("a hold of 1 s reaches the core's noise gate", async () => {
    const t = setup();
    await startBabyPairing(t);
    t.controller.updateSettings((s) => ({ ...s, holdSeconds: 1 }));
    expect(t.core.inputs).toContainEqual(
      expect.objectContaining({ type: "set_noise_gate", hold_ms: 1_000 }),
    );
  });

  it("the most sensitive slider setting reaches the core above its lowest limit", async () => {
    const t = setup();
    await startBabyPairing(t);
    // Below the core's lowest threshold: raised to it, never sent as a value the core refuses.
    t.controller.updateSettings((s) => ({ ...s, threshold: 0.0005 }));
    expect(t.core.inputs).toContainEqual({
      type: "set_noise_gate",
      threshold: realCore.minNoiseThreshold(),
      hold_ms: 5_000,
      window_ms: 20_000,
    });
    // The slider's own end is already above it and is sent as it is.
    t.controller.updateSettings((s) => ({ ...s, threshold: 0.0018 }));
    expect(t.core.inputs).toContainEqual({
      type: "set_noise_gate",
      threshold: 0.0018,
      hold_ms: 5_000,
      window_ms: 20_000,
    });
  });

  it("OK, stop here too goes to the core and ends the run when it says stopped", async () => {
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [emitStatus({ state: "peer_stopped" })];
    t.time.advance(250);
    t.controller.acknowledgePeerStopped();
    expect(t.core.inputs).toContainEqual({ type: "acknowledge_peer_stopped" });
    t.core.script = () => [emitStatus({ state: "stopped" })];
    t.time.advance(250);
    t.time.advance(250);
    expect(get(t.controller.app).monitoring).toBe(false);
  });

  it("a stale OK, stop here too keeps monitoring when the core ignores it", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.acknowledgePeerStopped();
    t.core.script = () => [emitStatus({ state: "connected" })];
    t.time.advance(250);
    t.time.advance(250);
    expect(get(t.controller.app).monitoring).toBe(true);
  });

  it("the alert gain reaches the parent's playout", async () => {
    const t = setup();
    await pairedParent(t);
    t.controller.updateSettings((s) => ({ ...s, alertGainPct: 130 }));
    expect(t.medias[0]?.calls).toContain("gain:130");
  });

  it("the missed summary can be dismissed", async () => {
    const t = setup();
    await pairedParent(t);
    t.core.script = () => [
      {
        type: "emit",
        event: { type: "missed_events", count: 1, max_rms: 0.5, complete: true, down_ms: 1000 },
      },
    ];
    t.time.advance(250);
    expect(get(t.controller.parent).missed).not.toBeNull();
    t.controller.dismissMissedEvents();
    expect(get(t.controller.parent).missed).toBeNull();
  });

  it("small flags: onboarding, kiosk, test result", () => {
    const t = setup();
    t.controller.completeOnboarding();
    expect(get(t.controller.app).onboardingDone).toBe(true);
    t.controller.setKioskLocked(true);
    expect(get(t.controller.baby).kioskLocked).toBe(true);
    t.controller.reportTestResult(false);
    expect(get(t.controller.settings).lastTestWallMs).toBeNull();
    t.controller.reportTestResult(true);
    expect(get(t.controller.settings).lastTestWallMs).toBe(t.time.wallMs());
  });
});

describe("following the other parent's child state (one-quiet-rule)", () => {
  // spec: parent-alerts/alerts-on-ends-the-silence-on-one-device
  it("alertsOn becomes the core input alerts_on and starts no state", async () => {
    const t = setup();
    await pairedParent(t);

    t.controller.alertsOn();

    expect(t.core.types()).toContain("alerts_on");
    expect(t.core.types()).not.toContain("start_child_state");
  });
});
