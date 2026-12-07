import { describe, expect, it } from "vitest";
import { defaultLinkUi, type LinkUi } from "../contract";
import { elapsedAt } from "../time";
import { REACH_HINT_AFTER_MS, laptopGateStage } from "./laptop-gate";

const link = (over: Partial<LinkUi>): LinkUi => ({ ...defaultLinkUi(), ...over });

describe("laptopGateStage", () => {
  // spec: offline-lan/laptop-as-parent-unit
  it("asks for the test tone first, then waits for a working path", () => {
    const down = link({ phase: "connecting" });
    expect(laptopGateStage({ localMode: true, toneConfirmed: false, link: down })).toBe("tone");
    expect(laptopGateStage({ localMode: true, toneConfirmed: true, link: down })).toBe("reach");
  });

  // spec: offline-lan/laptop-as-parent-unit
  it("never says started on a confirmed tone alone, nor on a connected link alone", () => {
    const up = link({ phase: "connected" });
    expect(laptopGateStage({ localMode: true, toneConfirmed: false, link: up })).toBe("tone");
    expect(laptopGateStage({ localMode: true, toneConfirmed: true, link: up })).toBe("ready");
  });

  it("counts a link that was alive once as reached", () => {
    const was = link({ phase: "reconnecting", lastAliveElapsedMs: elapsedAt(1000) });
    expect(laptopGateStage({ localMode: true, toneConfirmed: true, link: was })).toBe("ready");
  });

  it("leaves a normal internet-mode parent alone", () => {
    const down = link({ phase: "connecting" });
    expect(laptopGateStage({ localMode: false, toneConfirmed: false, link: down })).toBe("ready");
  });
});

describe("reach hint", () => {
  it("waits about 20 s, so a normal connect never shows it", () => {
    expect(REACH_HINT_AFTER_MS).toBe(20_000);
  });
});
