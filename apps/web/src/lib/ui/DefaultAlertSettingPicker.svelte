<script lang="ts">
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import { acknowledgeRisk } from "./alert-setting-actions";
  import { alertSettingName, presetsFrom } from "./alert-setting-view";
  import AlertChoices from "./AlertChoices.svelte";
  import Button from "./Button.svelte";
  import CustomAlertEditor from "./CustomAlertEditor.svelte";
  import Dialog from "./Dialog.svelte";
  import RiskyWarning from "./RiskyWarning.svelte";
  import type { AlertSettingUi } from "../contract";

  /**
   * Settings: the default for every start. A risky choice is stored only after the parent
   * confirms; until then the old default stays. Custom has its own editor whose save stores the
   * pair after the warning was shown (`parent-alerts`).
   */
  const controller = useController();
  const settings = controller.settings;
  const presets = presetsFrom((preset) => controller.alertPreset(preset));

  let open = $state(false);
  let pending = $state<AlertSettingUi | null>(null);
  let editingCustom = $state(false);

  const stored = $derived($settings.defaultAlertSetting);

  function store(setting: AlertSettingUi): void {
    controller.updateSettings((s) => ({ ...s, defaultAlertSetting: setting }));
  }

  function choose(choice: AlertSettingUi): void {
    editingCustom = false;
    if (controller.alertSettingRisky(choice)) {
      pending = choice;
    } else {
      pending = null;
      store(choice);
    }
  }

  function confirm(choice: AlertSettingUi): void {
    acknowledgeRisk(controller, choice);
    store(choice);
    pending = null;
  }

  function reset(): void {
    pending = null;
    editingCustom = false;
  }
</script>

<div class="gs-stack gs-stack--tight">
  <span class="gs-label">{$t("native.ui.alertSetting.defaultLabel")}</span>
  <Button variant="outline" testid="alert_setting_default_picker" onclick={() => (open = true)}>
    {alertSettingName(stored, presets, $t)}
  </Button>
</div>

<Dialog bind:open title={$t("native.ui.alertSetting.defaultLabel")} onclose={reset}>
  <div class="gs-stack">
    <AlertChoices
      current={pending ?? stored}
      customOpen={editingCustom}
      onchoose={choose}
      onopencustom={() => {
        pending = null;
        editingCustom = true;
      }}
    />
    {#if editingCustom}
      <CustomAlertEditor
        initial={stored}
        onsave={(setting) => {
          acknowledgeRisk(controller, setting);
          store(setting);
          editingCustom = false;
        }}
      />
    {/if}
    {#if pending}
      {@const choice = pending}
      <RiskyWarning />
      <Button testid="alert_setting_default_confirm" onclick={() => confirm(choice)}>
        {$t("native.ui.alertSetting.defaultConfirm")}
      </Button>
      <Button variant="text" testid="alert_setting_default_keep" onclick={() => (pending = null)}>
        {$t("native.ui.alertSetting.defaultKeep")}
      </Button>
    {/if}
  </div>
</Dialog>
