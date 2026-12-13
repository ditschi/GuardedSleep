import type { DeviceStatus, LinkEvent } from "@guardedsleep/core-wasm";
import { describe, expect, it } from "vitest";
import { Effects, Sink, parentModelHarness } from "../../test/parent-model-harness";
import { linkStatus } from "../../test/link-status";
import { elapsedAt } from "../time";

type OtherParent = NonNullable<DeviceStatus["other_parent"]>;

const peer = (otherParent: OtherParent): DeviceStatus => ({
  battery_pct: 80,
  charging: true,
  ringer: "normal",
  dnd: "off",
  dnd_access: true,
  alarms_allowed: true,
  other_parent: otherParent,
});

/** A parent model that is connected to a baby unit whose hub reports `otherParent`. */
function setup(otherParent: OtherParent) {
  const sink = new Sink();
  const h = parentModelHarness(sink, new Effects(), 0.12);
  const now = () => elapsedAt(h.time.now);
  const event = (e: LinkEvent): void => h.model.onEvent(e, now());
  h.model.onStatus(linkStatus("connected"), now());
  event({ type: "peer_status", status: peer(otherParent) });
  return {
    sink,
    get state() {
      return h.state;
    },
    event,
    /** A real noise event: the core's start, then its first report. */
    noise: (eventId = 1): void => {
      event({ type: "noise_alert_started", event_id: eventId, soft: false, test: false });
      event({ type: "noise_alert", rms: 0.5, probe: false, event_id: eventId, continued: false });
    },
    probe: (): void =>
      event({ type: "noise_alert", rms: 0.5, probe: true, event_id: 9, continued: false }),
  };
}

describe("going-to-the-baby claim (multi-parent-pairings slice g)", () => {
  // spec: parent-alerts/claim-during-an-alert
  it("offers the claim during a running alert while a second parent is connected", () => {
    const t = setup("connected");
    expect(t.state.claimOffered).toBe(false);

    t.noise();

    expect(t.state.claimOffered).toBe(true);
  });

  // spec: parent-alerts/single-parent-connected
  it.each<OtherParent>(["none", "absent"])("offers no claim when the other parent is %s", (o) => {
    const t = setup(o);

    t.noise();

    expect(t.state.noiseAlertActive).toBe(true);
    expect(t.state.claimOffered).toBe(false);
  });

  // spec: parent-alerts/connection-alarm-stays
  it("offers no claim for a test alert", () => {
    const t = setup("connected");

    t.probe();

    expect(t.state.claimOffered).toBe(false);
  });

  // spec: parent-alerts/claim-delivered
  it("shows delivered and stops offering the claim once the baby answered", () => {
    const t = setup("connected");
    t.noise();

    t.event({ type: "noise_claim_result", event_id: 1, delivered: true, nobody_else: false });

    expect(t.state.claimResult).toBe("delivered");
    expect(t.state.claimOffered).toBe(false);
  });

  // spec: parent-alerts/claim-not-delivered
  it("shows not delivered when the claim did not reach the other phone", () => {
    const t = setup("connected");
    t.noise();

    t.event({ type: "noise_claim_result", event_id: 1, delivered: false, nobody_else: false });

    expect(t.state.claimResult).toBe("not_delivered");
  });

  // spec: parent-alerts/other-phone-goes-quiet
  it("shows who is going to the baby and silences tone and vibration", () => {
    const t = setup("connected");
    t.noise();

    t.event({ type: "noise_claimed_elsewhere", event_id: 1, since_ms: 5_000 });

    expect(t.state.claimedElsewhere).toMatchObject({ name: null });
    expect(t.state.claimedElsewhere?.sinceWallMs).toBeTypeOf("number");
    expect(t.state.noiseAlertActive).toBe(true);
    expect(t.sink.log).toContain("claimedElsewhere:true");
  });

  // spec: parent-alerts/claimer-link-drops
  it("resumes the alert when the claim ends", () => {
    const t = setup("connected");
    t.noise();
    t.event({ type: "noise_claimed_elsewhere", event_id: 1, since_ms: 5_000 });
    expect(t.state.claimedElsewhere).not.toBeNull();

    t.event({ type: "noise_claim_ended", event_id: 1 });

    expect(t.state.claimedElsewhere).toBeNull();
    expect(t.sink.log).toContain("claimedElsewhere:false");
  });

  // spec: parent-alerts/new-event-after-a-claim
  it("forgets the claim when the event ends", () => {
    const t = setup("connected");
    t.noise();
    t.event({ type: "noise_claim_result", event_id: 1, delivered: true, nobody_else: false });
    t.event({ type: "noise_claimed_elsewhere", event_id: 1, since_ms: 5_000 });
    expect(t.state.claimResult).toBe("delivered");

    t.event({ type: "noise_ended", event_id: 1, last_loud_ms: 1, ended_ms: 2, reacted: true });

    expect(t.state.claimedElsewhere).toBeNull();
    expect(t.state.claimResult).toBeNull();
    expect(t.state.claimOffered).toBe(false);
  });
});
