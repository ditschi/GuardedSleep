import { expect, test, type Page } from "@playwright/test";
import { PULSES, withPairedDual, type DualSetup } from "./utils/dual-test";
import { bytesPerPacket, inboundAudio, rtcTrackerStub, sentAudioEnergy } from "./utils/rtc";

/**
 * Audio path with a fake microphone: the baby device sends digital silence (a closed gate) until
 * the parent listens or a noise alert opens it, and the parent receives audible packets only then.
 * The probes read the browser's own WebRTC statistics; nothing in the page is instrumented beyond
 * recording the peer connections (`rtcTrackerStub`).
 *
 * Two observations make up "audible": the baby's microphone source after the gate adds energy only
 * while the gate is open, and the Opus frames the parent receives are much bigger than for silence.
 */

/** A baby device that sends the pulses, with every peer connection recorded for the probes. */
const PULSING: DualSetup = { baby: PULSES, stubs: [rtcTrackerStub] };

/** Source energy added per second below which the gate counts as closed. */
const GATE_CLOSED_ENERGY_PER_S = 0.02;
/** Loud frames must be at least this many times the size of silent ones. */
const LOUD_FRAME_FACTOR = 1.5;

/** Energy the baby's source adds during the next `windowMs`, per second. */
async function energyRate(page: Page, windowMs: number) {
  const before = await sentAudioEnergy(page);
  await page.waitForTimeout(windowMs);
  return ((await sentAudioEnergy(page)) - before) / (windowMs / 1000);
}

/** The parent receives packets from the baby device. */
async function expectPacketsFlow(parent: Page): Promise<void> {
  await expect
    .poll(async () => (await inboundAudio(parent)).packets, { timeout: 30_000 })
    .toBeGreaterThan(0);
}

/** The baby device's gate is open: its source adds energy to the outgoing stream. */
async function expectGateOpen(baby: Page): Promise<void> {
  await expect
    .poll(() => energyRate(baby, 1_000), { timeout: 20_000 })
    .toBeGreaterThan(GATE_CLOSED_ENERGY_PER_S);
}

/** The baby device's gate is closed: its stream carries digital silence. */
async function expectGateClosed(baby: Page): Promise<void> {
  await expect
    .poll(() => energyRate(baby, 1_000), { timeout: 20_000 })
    .toBeLessThan(GATE_CLOSED_ENERGY_PER_S);
}

test("listen: audio reaches the parent only while Listen is on", async () => {
  await withPairedDual(PULSING, async ({ babyPage: baby, parentPage: parent }) => {
    // The pulses (-17 dBFS) are loud enough for the default threshold. This test is about Listen, so
    // make the baby device least sensitive (-15 dBFS, above the pulse level): no alert takes the screen.
    await baby.getByTestId("baby_settings").click();
    await baby.getByTestId("settings_sensitivity").fill("0");
    await baby.getByTestId("settings_back").click();

    // Nobody listens: packets flow (the link is alive) but they carry no sound.
    await expectPacketsFlow(parent);
    // Sensitivity can only be set once paired, so an alert may already have been raised before
    // it took effect (seen in CI); pause it, and wait until the gate is closed for good.
    const alertStop = parent.getByTestId("parent_noise_alert").getByTestId("alert_pause_button");
    await expect
      .poll(
        async () => {
          if (await alertStop.isVisible()) await alertStop.click();
          return energyRate(baby, 2_000);
        },
        { timeout: 30_000 },
      )
      .toBeLessThan(GATE_CLOSED_ENERGY_PER_S);
    await expect(parent.getByTestId("alert_title")).toHaveCount(0);
    const quietFrames = await bytesPerPacket(parent, 2_000);

    const listen = parent.getByTestId("parent_listen");
    await expect(listen).toBeEnabled();
    await listen.focus();
    await parent.keyboard.press("Enter");
    await expect(listen).toHaveAttribute("data-listen", "on");
    await expectGateOpen(baby);
    await parent.waitForTimeout(1_000);
    expect(await bytesPerPacket(parent, 3_000)).toBeGreaterThan(quietFrames * LOUD_FRAME_FACTOR);

    // Listen off: the gate closes again.
    await parent.keyboard.press("Enter");
    await expect(listen).toHaveAttribute("data-listen", "off");
    await expectGateClosed(baby);
    await parent.waitForTimeout(1_000);
    expect(await bytesPerPacket(parent, 3_000)).toBeLessThan(quietFrames * LOUD_FRAME_FACTOR);
  });
});

test("noise alert: the gate opens by itself and the parent hears the sound", async () => {
  await withPairedDual(PULSING, async ({ babyPage: baby, parentPage: parent }) => {
    await expectPacketsFlow(parent);

    await expect(parent.getByTestId("alert_title")).toBeVisible({ timeout: 90_000 });
    await expectGateOpen(baby);
    await parent.waitForTimeout(1_000);
    // Pulses and silence differ by far more than the factor; the alert screen has no quiet frames
    // to compare with, so the absolute size is checked: silence is about 35 bytes per frame.
    expect(await bytesPerPacket(parent, 3_000)).toBeGreaterThan(50);
  });
});
