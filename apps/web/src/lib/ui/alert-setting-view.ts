import type { AlertPresetUi, AlertSettingUi, PauseUi } from "../contract";
import type { Translate } from "../i18n/translate";

/*
 * What the alert setting shows (`rework-noise-alerting` 4.x and 5.x, mirroring
 * `AlertSettingViews.kt`): pure functions of the setting and the core's presets, so each case is a
 * table test. The browser names no output route. GREEN (task 6.2) implements these.
 */

/** The effect sentence, "Alerts: screen, vibration, sound after 1 min" (display is always on). */
export function alertStateLine(_setting: AlertSettingUi, _t: Translate): string {
  throw new Error("not implemented: rework-noise-alerting 6.2");
}

/**
 * The preset whose setting equals `setting`, or "custom". The UI compares, it never rebuilds the
 * presets: `presets` is what the core returned for each of them.
 */
export function presetOf(
  _setting: AlertSettingUi,
  _presets: Readonly<Record<AlertPresetUi, AlertSettingUi>>,
): AlertPresetUi | "custom" {
  throw new Error("not implemented: rework-noise-alerting 6.2");
}

/** "Paused until {time}, or after {minutes} min of quiet" (the time is formatted by the caller). */
export function pauseBannerLine(_pause: PauseUi, _time: string, _t: Translate): string {
  throw new Error("not implemented: rework-noise-alerting 6.2");
}

/** The Undo of the pause banner: shown while the core's window runs, never after it. */
export function undoOffered(_pause: PauseUi | null, _nowWallMs: number): boolean {
  throw new Error("not implemented: rework-noise-alerting 6.2");
}
