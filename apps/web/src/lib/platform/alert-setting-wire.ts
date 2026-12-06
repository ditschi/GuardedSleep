import type { AlertSetting, ChannelPlan } from "@guardedsleep/core-wasm";
import type { AlertSettingUi, ChannelPlanUi } from "../contract";

/** The alert setting between the UI's camelCase type and the core's snake_case wire type. */

const planToCore = (p: ChannelPlanUi): ChannelPlan => ({ on: p.on, delay_ms: p.delayMs });
const planFromCore = (p: ChannelPlan): ChannelPlanUi => ({ on: p.on, delayMs: p.delay_ms });

/** The UI setting as the core's wire type (snake_case). */
export function settingToCore(s: AlertSettingUi): AlertSetting {
  return { vibration: planToCore(s.vibration), sound: planToCore(s.sound) };
}

/** The core's setting as the UI type. */
export function settingFromCore(s: AlertSetting): AlertSettingUi {
  return { vibration: planFromCore(s.vibration), sound: planFromCore(s.sound) };
}
