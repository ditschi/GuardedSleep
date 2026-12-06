import { expect, test, type Page } from "@playwright/test";
import { PULSES, withDual } from "./utils/dual-test";
import { expectNoAxeViolations, pairWeb } from "./utils/web";

/**
 * The web parent adapts the alert start volume to the room (`adapt-alert-volume-to-surroundings`,
 * `web-client`): the browser permission is asked at the switch and never at an alert, a refusal is
 * final, and the disclosure names where the browser remembers the grant. The stub replaces the
 * browser's permission state and counts every microphone request; it changes no page code (README,
 * "No test hooks in the page").
 */

interface MicProbe {
  state: "prompt" | "granted" | "denied";
  /** Requests that reached the browser while it still had to ask the user. */
  prompts: number;
  calls: MediaStreamConstraints[];
  /** The user says no at the next prompt. */
  refuseNext: boolean;
}

/** Runs inside every page before the app. */
const micProbe = (): void => {
  const probe: MicProbe = { state: "prompt", prompts: 0, calls: [], refuseNext: false };
  (window as unknown as { __mic: MicProbe }).__mic = probe;
  Object.defineProperty(navigator, "permissions", {
    configurable: true,
    value: { query: async () => ({ state: probe.state, addEventListener() {} }) },
  });
  const native = navigator.mediaDevices.getUserMedia.bind(navigator.mediaDevices);
  navigator.mediaDevices.getUserMedia = async (constraints) => {
    probe.calls.push(constraints ?? {});
    if (probe.state === "prompt") {
      probe.prompts++;
      probe.state = probe.refuseNext ? "denied" : "granted";
    }
    if (probe.state === "denied") throw new DOMException("denied", "NotAllowedError");
    return native(constraints);
  };
};

const probeOf = (page: Page): Promise<MicProbe> =>
  page.evaluate(() => (window as unknown as { __mic: MicProbe }).__mic);
const setState = (page: Page, state: MicProbe["state"], refuseNext = false): Promise<void> =>
  page.evaluate(
    ([s, r]) => {
      const p = (window as unknown as { __mic: MicProbe }).__mic;
      p.state = s as MicProbe["state"];
      p.refuseNext = r as boolean;
      p.calls = [];
      p.prompts = 0;
    },
    [state, refuseNext] as const,
  );

async function openSettings(page: Page): Promise<void> {
  await page.getByTestId("tool_settings").click();
  await expect(page.getByTestId("settings_title")).toBeFocused();
}

test("the prompt comes at the switch, never at an alert, and the grant is disclosed", async () => {
  await withDual({ baby: PULSES, stubs: [micProbe] }, async (dual) => {
    const parent = dual.parentPage;
    await pairWeb(dual);
    await openSettings(parent);
    await setState(parent, "prompt");

    // spec: web-client/grant-is-disclosed
    await expect(parent.getByTestId("adapt_volume_disclosure")).toBeVisible();
    await expect(parent.getByTestId("adapt_volume_revoke_help")).toBeVisible();
    await expectNoAxeViolations(parent);

    // spec: web-client/permission-asked-at-the-switch
    await parent.getByTestId("adapt_volume_switch").check();
    await expect(parent.getByTestId("adapt_volume_switch")).toBeChecked();
    expect((await probeOf(parent)).prompts).toBe(1);

    // The browser forgets the grant while an alert arrives: nothing may ask again.
    await setState(parent, "prompt");
    await parent.getByTestId("settings_back").click();
    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });

    // spec: web-client/web-parent-measures
    // spec: web-client/web-keeps-nothing
    const after = await probeOf(parent);
    expect(after.prompts).toBe(0);
    // A measurement that did open the microphone asked for raw audio.
    for (const call of after.calls) {
      expect(call.audio).toMatchObject({
        echoCancellation: false,
        noiseSuppression: false,
        autoGainControl: false,
      });
    }
    const stored = await parent.evaluate(() =>
      JSON.stringify([
        ...Object.entries(localStorage),
        ...Object.entries(sessionStorage),
      ]).toLowerCase(),
    );
    expect(stored).not.toMatch(/ambient|adapt|startvolume/);
  });
});

test("a refusal is final: the switch stays off and shows how to allow it", async () => {
  await withDual({ baby: PULSES, stubs: [micProbe] }, async (dual) => {
    const parent = dual.parentPage;
    await pairWeb(dual);
    await openSettings(parent);
    await setState(parent, "prompt", true);

    // spec: web-client/web-permission-refused-failure
    await parent.getByTestId("adapt_volume_switch").check();
    await expect(parent.getByTestId("adapt_volume_switch")).not.toBeChecked();
    await expect(parent.getByTestId("adapt_volume_denied_help")).toBeVisible();
    expect((await probeOf(parent)).prompts).toBe(1);

    // spec: web-client/refusal-is-final
    await parent.getByTestId("settings_back").click();
    await openSettings(parent);
    await expect(parent.getByTestId("adapt_volume_denied_help")).toBeVisible();
    await parent.getByTestId("adapt_volume_switch").check({ force: true });
    await expect(parent.getByTestId("adapt_volume_switch")).not.toBeChecked();
    expect((await probeOf(parent)).prompts).toBe(1);

    // The alert still arrives and still plays at the fixed start level.
    await parent.getByTestId("settings_back").click();
    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });
    expect((await probeOf(parent)).prompts).toBe(1);
  });
});
