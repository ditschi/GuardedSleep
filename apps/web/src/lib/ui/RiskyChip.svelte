<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import { alertSettingName, presetsFrom } from "./alert-setting-view";
  import Button from "./Button.svelte";

  /**
   * Monitor: the reminder of a running setting without sound. It stands outside the banner stack
   * on purpose, so it is never folded into "+N more"; one tap switches the session to the default
   * setting, or to sound and vibration when the default itself has no sound. It takes the warning
   * colours (`--safety-*`, never the theme) and can be dismissed for this run.
   */
  const controller = useController();
  const settings = controller.settings;
  const target = $derived(
    controller.alertSettingRisky($settings.defaultAlertSetting)
      ? controller.alertPreset("sound_and_vibration")
      : $settings.defaultAlertSetting,
  );
  const presets = presetsFrom((preset) => controller.alertPreset(preset));
</script>

<div class="gs-notice" data-level="warn" data-testid="alert_risky_chip">
  <div class="gs-notice__text">
    <p class="gs-notice__title">{$t("native.ui.alertSetting.riskyTitle")}</p>
    <div class="gs-notice__actions">
      <Button
        variant="outline"
        testid="alert_risky_switch_button"
        onclick={() => controller.switchSessionAlertSetting(target)}
      >
        {$t("native.ui.alertSetting.chipSwitch", {
          setting: alertSettingName(target, presets, $t),
        })}
      </Button>
      <Button
        variant="outline"
        testid="alert_risky_dismiss_button"
        onclick={() => controller.dismissRiskyChip()}
      >
        {$t("native.ui.alertSetting.chipDismiss")}
      </Button>
    </div>
  </div>
</div>
