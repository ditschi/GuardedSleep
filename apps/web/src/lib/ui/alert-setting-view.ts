import type { AlertPresetUi, AlertSettingUi, ChannelPlanUi, PauseUi } from "../contract";
import type { MessageKey } from "../i18n/keys";
import type { Translate } from "../i18n/translate";

/*
 * What the alert setting shows (`rework-noise-alerting` 4.x and 5.x, mirroring
 * `AlertSettingViews.kt`): pure functions of the setting and the core's presets, so each case is a
 * table test. The browser names no output route.
 */

const SECOND_MS = 1000;

/** "30 s", "1 min" or "{n} s": the delays the core offers, spelled as Android does. */
export function delayText(delayMs: number, t: Translate): string {
  if (delayMs === 30_000) return t("native.ui.alertSetting.delay30");
  if (delayMs === 60_000) return t("native.ui.alertSetting.delay60");
  return t("native.ui.alertSetting.delaySecondsOther", {
    seconds: Math.round(delayMs / SECOND_MS),
  });
}

function channelText(channel: string, plan: ChannelPlanUi, t: Translate): string {
  if (plan.delayMs <= 0) return channel;
  return t("native.ui.alertSetting.stateLineDelayed", {
    channel,
    delay: delayText(plan.delayMs, t),
  });
}

/** The effect sentence, "Alerts: screen, vibration, sound after 1 min" (display is always on). */
export function alertStateLine(setting: AlertSettingUi, t: Translate): string {
  const effects = [t("native.ui.alertSetting.channelScreen")];
  if (setting.vibration.on) {
    effects.push(channelText(t("native.ui.alertSetting.channelVibration"), setting.vibration, t));
  }
  if (setting.sound.on) {
    effects.push(channelText(t("native.ui.alertSetting.channelSound"), setting.sound, t));
  }
  return t("native.ui.alertSetting.stateLine", {
    effects: effects.join(t("native.ui.alertSetting.stateLineSeparator")),
  });
}

function samePlan(a: ChannelPlanUi, b: ChannelPlanUi): boolean {
  return a.on === b.on && a.delayMs === b.delayMs;
}

/** Whether two settings are the same pair of plans. */
export function sameSetting(a: AlertSettingUi, b: AlertSettingUi): boolean {
  return samePlan(a.vibration, b.vibration) && samePlan(a.sound, b.sound);
}

/**
 * The preset whose setting equals `setting`, or "custom". The UI compares, it never rebuilds the
 * presets: `presets` is what the core returned for each of them.
 */
export function presetOf(
  setting: AlertSettingUi,
  presets: Readonly<Record<AlertPresetUi, AlertSettingUi>>,
): AlertPresetUi | "custom" {
  for (const [name, value] of Object.entries(presets) as [AlertPresetUi, AlertSettingUi][]) {
    if (sameSetting(setting, value)) return name;
  }
  return "custom";
}

/** "Paused until {time}, or after {minutes} min of quiet" (the time is formatted by the caller). */
export function pauseBannerLine(pause: PauseUi, time: string, t: Translate): string {
  return t("native.ui.snooze.bannerUntil", { time, minutes: Math.round(pause.quietMs / 60_000) });
}

/** The Undo of the pause banner: shown while the core's window runs, never after it. */
export function undoOffered(pause: PauseUi | null, nowWallMs: number): boolean {
  return pause !== null && pause.undoUntilWallMs !== null && nowWallMs < pause.undoUntilWallMs;
}

/** A preset as the picker lists it: the value, its label and the slug of the stable test id. */
export const PRESET_ROWS: readonly { preset: AlertPresetUi; label: MessageKey }[] = [
  { preset: "sound_and_vibration", label: "native.ui.alertSetting.presetSoundVibration" },
  { preset: "vibrate_first", label: "native.ui.alertSetting.presetVibrateFirst" },
  { preset: "screen_and_sound", label: "native.ui.alertSetting.presetScreenSound" },
  { preset: "vibrate_only", label: "native.ui.alertSetting.presetVibrateOnly" },
  { preset: "screen_only", label: "native.ui.alertSetting.presetScreenOnly" },
];

/** The name the user knows: the preset label, or the effect sentence for a Custom pair. */
export function alertSettingName(
  setting: AlertSettingUi,
  presets: Readonly<Record<AlertPresetUi, AlertSettingUi>>,
  t: Translate,
): string {
  const preset = presetOf(setting, presets);
  const row = PRESET_ROWS.find((r) => r.preset === preset);
  return row ? t(row.label) : alertStateLine(setting, t);
}

/** Off, then each delay the core offers (it lists Now as the delay 0), in the core's order. */
export function customChoices(delaysMs: readonly number[]): ChannelPlanUi[] {
  return [{ on: false, delayMs: 0 }, ...delaysMs.map((delayMs) => ({ on: true, delayMs }))];
}

/** The label of a Custom choice: Off, Now, or "After <delay>". */
export function choiceText(plan: ChannelPlanUi, t: Translate): string {
  if (!plan.on) return t("native.ui.alertSetting.delayOff");
  if (plan.delayMs === 0) return t("native.ui.alertSetting.delayNow");
  if (plan.delayMs === 30_000) return t("native.ui.alertSetting.delayAfter30");
  if (plan.delayMs === 60_000) return t("native.ui.alertSetting.delayAfter60");
  return t("native.ui.alertSetting.delayAfterOther", {
    seconds: Math.round(plan.delayMs / SECOND_MS),
  });
}

/** The id slug of a Custom choice: `off`, `now`, `after_<seconds>`. */
export function choiceSlug(plan: ChannelPlanUi): string {
  if (!plan.on) return "off";
  return plan.delayMs === 0 ? "now" : `after_${Math.round(plan.delayMs / SECOND_MS)}`;
}

/** Whether `list` already holds `setting` (the acknowledged risky warnings are such a list). */
export function includesSetting(list: readonly AlertSettingUi[], setting: AlertSettingUi): boolean {
  return list.some((x) => sameSetting(x, setting));
}

/** Every preset as the core defines it; the UI compares, it never rebuilds them. */
export function presetsFrom(
  presetOf: (preset: AlertPresetUi) => AlertSettingUi,
): Record<AlertPresetUi, AlertSettingUi> {
  return Object.fromEntries(PRESET_ROWS.map((r) => [r.preset, presetOf(r.preset)])) as Record<
    AlertPresetUi,
    AlertSettingUi
  >;
}
