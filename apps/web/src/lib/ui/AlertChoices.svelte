<script lang="ts">
  import { useController, type AlertSettingUi } from "../contract";
  import { t } from "../i18n/store";
  import { includesSetting, PRESET_ROWS, presetsFrom, sameSetting } from "./alert-setting-view";

  /**
   * One radio per preset, then Custom (`parent-alerts`): the row whose setting equals `current` is
   * on. The presets are the core's values; this list only compares them.
   */
  type Props = {
    current: AlertSettingUi;
    /** The Custom editor is open: Custom is on whatever the current setting is. */
    customOpen: boolean;
    onchoose: (setting: AlertSettingUi) => void;
    onopencustom: () => void;
  };

  let { current, customOpen, onchoose, onopencustom }: Props = $props();

  const controller = useController();
  const presets = presetsFrom((preset) => controller.alertPreset(preset));
  const group = $props.id();
  const customOn = $derived(customOpen || !includesSetting(Object.values(presets), current));
</script>

<div class="gs-stack gs-stack--tight" role="radiogroup" aria-labelledby={`${group}-label`}>
  <span class="gs-sr-only" id={`${group}-label`}>{$t("native.ui.alertSetting.title")}</span>
  {#each PRESET_ROWS as row (row.preset)}
    <label class="gs-choice">
      <input
        type="radio"
        name={group}
        checked={!customOpen && sameSetting(current, presets[row.preset])}
        data-testid={`alert_setting_option_${row.preset}`}
        onclick={() => onchoose(presets[row.preset])}
      />
      <span>{$t(row.label)}</span>
    </label>
  {/each}
  <label class="gs-choice">
    <input
      type="radio"
      name={group}
      checked={customOn}
      data-testid="alert_setting_option_custom"
      onclick={onopencustom}
    />
    <span>{$t("native.ui.alertSetting.presetCustom")}</span>
  </label>
</div>
