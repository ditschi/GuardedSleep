<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import { alertSettingName, presetsFrom } from "./alert-setting-view";
  import Button from "./Button.svelte";

  /**
   * Monitor: the reminder of a running setting without sound. It stands outside the banner stack
   * on purpose, so it is never folded into "+N more"; one tap switches the session to the default
   * setting, or to sound and vibration when the default itself has no sound. The chip is neutral:
   * it reminds, the banner colours are for alarms.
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

<div class="gs-notice" data-level="neutral" data-testid="alert_risky_chip">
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
    </div>
  </div>
</div>
