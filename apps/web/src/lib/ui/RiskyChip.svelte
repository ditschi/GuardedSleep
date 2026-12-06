<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";

  /**
   * Monitor: the reminder of a running setting without sound. It stands outside the banner stack
   * on purpose, so it is never folded into "+N more"; one tap switches the session to sound and
   * vibration.
   */
  const controller = useController();
</script>

<div class="gs-notice" data-level="warn" data-testid="alert_risky_chip">
  <div class="gs-notice__text">
    <p class="gs-notice__title">{$t("native.ui.alertSetting.riskyTitle")}</p>
    <div class="gs-notice__actions">
      <Button
        variant="outline"
        testid="alert_risky_switch_button"
        onclick={() =>
          controller.switchSessionAlertSetting(controller.alertPreset("sound_and_vibration"))}
      >
        {$t("native.ui.alertSetting.chipSwitch")}
      </Button>
    </div>
  </div>
</div>
