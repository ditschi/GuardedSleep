import type { AlertSettingUi, AppController } from "../contract";
import { includesSetting } from "./alert-setting-view";

/**
 * Records that the parent has seen the warning of `setting` (once per setting, on this device).
 * Mirrors Android's `AppController.acknowledgeRisk`: a setting with sound is never recorded.
 */
export function acknowledgeRisk(controller: AppController, setting: AlertSettingUi): void {
  if (!controller.alertSettingRisky(setting)) return;
  controller.updateSettings((s) =>
    includesSetting(s.acknowledgedRiskyWarnings, setting)
      ? s
      : { ...s, acknowledgedRiskyWarnings: [...s.acknowledgedRiskyWarnings, setting] },
  );
}
