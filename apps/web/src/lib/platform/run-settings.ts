import type { CoreApi } from "@guardedsleep/core-wasm";
import {
  effectiveWindowSeconds,
  NoiseChoices,
  snapTalkVolume,
  type SettingsState,
} from "../contract";
import { settingChanged } from "./controller-helpers";
import type { LinkDriver } from "./link-driver";
import { audioTailMs, type NoiseGate } from "./link-config";
import type { Run } from "./run-state";

export interface RunSettingsHost {
  core: Pick<CoreApi, "minNoiseThreshold">;
  run: () => Run | null;
  settings: () => SettingsState;
  /** The parent's soft-alert window closes when the setting is switched off. */
  closeSoftWindow: () => void;
}

/** What a running link is told about the settings: the page hands over, the core decides. */
export class RunSettings {
  constructor(private readonly host: RunSettingsHost) {}

  /**
   * The noise gate of the settings; a threshold below the core's lowest is raised to it (the
   * core's own constant, no copy).
   */
  noiseGateOf(s: SettingsState): NoiseGate {
    const threshold = Math.min(1, Math.max(this.host.core.minNoiseThreshold(), s.threshold));
    return {
      threshold,
      hold_ms: s.holdSeconds * 1000,
      window_ms: effectiveWindowSeconds(s) * 1000,
    };
  }

  sendTalkSettings(): void {
    const run = this.host.run();
    const driver = run?.driver;
    if (!driver || run?.role !== "baby") return;
    const { talkBackEnabled: enabled, talkVolumePct, talkChime: chime } = this.host.settings();
    driver.input({ type: "set_talk_back", enabled, level: snapTalkVolume(talkVolumePct), chime });
  }

  /** A window chosen before the start: the run config carries no window, so the core gets it here. */
  sendBabyWindow(driver: LinkDriver): void {
    const s = this.host.settings();
    if (s.windowSeconds === NoiseChoices.defaultWindowSeconds) return;
    driver.input({ type: "set_noise_gate", ...this.noiseGateOf(s) });
  }

  /** The soft alert setting of this device; the core decides what the window does. */
  sendSoftAlert(driver: LinkDriver): void {
    const { softAlertEnabled, softAlertWindowMin } = this.host.settings();
    driver.input({
      type: "set_soft_alert",
      enabled: softAlertEnabled,
      window_ms: softAlertWindowMin * 60_000,
    });
  }

  /** The baby's gate and audio tail; the core ignores out-of-range values. */
  private applyBabyNoise(driver: LinkDriver, before: SettingsState, after: SettingsState): void {
    if (settingChanged(before, after, "threshold", "holdSeconds", "windowSeconds")) {
      driver.input({ type: "set_noise_gate", ...this.noiseGateOf(after) });
    }
    if (settingChanged(before, after, "audioTailSeconds")) {
      driver.input({ type: "set_audio_tail", tail_ms: audioTailMs(after) });
    }
  }

  /** What a running link is told when a setting it depends on changed. */
  apply(r: Run, before: SettingsState, after: SettingsState): void {
    const driver = r.driver;
    if (!driver) return;
    if (r.role === "baby") this.applyBabyNoise(driver, before, after);
    if (settingChanged(before, after, "alertGainPct")) {
      driver.media((m) => m.setPlaybackGainPct(after.alertGainPct));
    }
    if (
      r.role === "parent" &&
      settingChanged(before, after, "softAlertEnabled", "softAlertWindowMin")
    ) {
      this.sendSoftAlert(driver);
      if (!after.softAlertEnabled) this.host.closeSoftWindow();
    }
    if (settingChanged(before, after, "talkBackEnabled", "talkVolumePct", "talkChime")) {
      this.sendTalkSettings();
    }
  }
}
