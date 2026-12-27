import { expect, test, type Page } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import { pairWeb } from "./utils/web";

/**
 * The parent monitor's two columns from 960 px window width. One pairing serves the three
 * scenarios: the sound gate first (audio still locked), then the columns, then the phone layout.
 */

/** Keeps the page's audio locked until the test sets `window.__allowSound`. */
const lockedSoundStub = (): void => {
  const real = Object.getOwnPropertyDescriptor(BaseAudioContext.prototype, "state")!;
  Object.defineProperty(AudioContext.prototype, "state", {
    configurable: true,
    get(this: AudioContext) {
      return (window as unknown as { __allowSound?: boolean }).__allowSound
        ? (real.get!.call(this) as AudioContextState)
        : "suspended";
    },
  });
};

async function box(page: Page, id: string) {
  const found = await page.getByTestId(id).boundingBox();
  expect(found, id).not.toBeNull();
  const { x, y, width, height } = found!;
  return { x, y, width, height, right: x + width, bottom: y + height };
}

const CONTROLS = ["parent_listen", "parent_talk", "alert_pause_button", "parent_stop"];

test("the parent monitor in a wide and a narrow window", async () => {
  await withDual({}, async (dual) => {
    const parent = dual.parentPage;
    await dual.parent.addInitScript(lockedSoundStub);
    await parent.setViewportSize({ width: 1280, height: 800 });
    await pairWeb(dual);

    // spec: web-client/sound-gate-in-a-wide-window-failure
    await expect(parent.getByTestId("sound_gate")).toBeVisible();
    const gate = await box(parent, "sound_gate");
    const bar = await box(parent, "parent_bar");
    const stop = await box(parent, "parent_stop");
    expect(stop.width).toBeCloseTo(320, 0);
    // The gate is as wide as both columns together, and the status bar stays above it.
    expect(gate.x).toBeLessThanOrEqual(bar.x + 1);
    expect(gate.right).toBeGreaterThanOrEqual(stop.right - 1);
    expect(gate.width).toBeGreaterThan(stop.width * 2);
    expect(gate.y).toBeGreaterThanOrEqual(bar.bottom);

    await parent.evaluate(() => {
      (window as unknown as { __allowSound: boolean }).__allowSound = true;
    });
    await parent.getByTestId("sound_gate_unlock").click();
    await expect(parent.getByTestId("sound_gate")).toHaveCount(0);

    // spec: web-client/wide-window
    const headline = await box(parent, "parent_headline");
    const meter = await box(parent, "parent_meter");
    const quiet = await box(parent, "alert_pause_button");
    expect(quiet.width).toBeCloseTo(320, 0);
    for (const id of CONTROLS) {
      const control = await box(parent, id);
      expect(control.x, id).toBeGreaterThanOrEqual(quiet.x - 1);
      expect(control.right, id).toBeLessThanOrEqual(quiet.right + 1);
      expect(control.x, id).toBeGreaterThan(Math.max(headline.right, meter.right));
    }
    expect((await box(parent, "parent_stop")).y).toBeGreaterThanOrEqual(quiet.bottom);
    expect(meter.width).toBeGreaterThan(quiet.width);
    const wideBar = await box(parent, "parent_bar");
    expect(wideBar.x).toBeLessThanOrEqual(meter.x + 1);
    expect(wideBar.right).toBeGreaterThanOrEqual(quiet.right - 1);

    // spec: web-client/narrow-window
    await parent.setViewportSize({ width: 800, height: 800 });
    const narrowMeter = await box(parent, "parent_meter");
    const narrowQuiet = await box(parent, "alert_pause_button");
    // One column of at most 32rem: the controls stand under the strip, as wide as it.
    expect(narrowQuiet.y).toBeGreaterThanOrEqual(narrowMeter.bottom);
    expect(narrowQuiet.x).toBeCloseTo(narrowMeter.x, 0);
    expect(narrowQuiet.width).toBeCloseTo(narrowMeter.width, 0);
    expect((await box(parent, "parent_bar")).width).toBeLessThanOrEqual(512);
  });
});
