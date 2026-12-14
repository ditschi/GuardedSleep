<script lang="ts">
  import {
    NoiseChoices,
    effectiveWindowSeconds,
    useController,
    windowChoicesFor,
    type GateWarningUi,
  } from "../contract";
  import type { MessageKey } from "../i18n/keys";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import HoldChoices from "./HoldChoices.svelte";
  import WindowChoices from "./WindowChoices.svelte";
  import SensitivitySlider from "./SensitivitySlider.svelte";
  import { dbfsOf, sensitivityOf, thresholdOf } from "./sensitivity";

  // The parent's "Sensitivity" control (`parent-adjusts-sensitivity`). Every decision (the rate
  // limit, the 11 s window, the warning lines, the relation) is the core's and reaches this through
  // the parent model; this only draws it and hands the chosen values to the controller.
  const controller = useController();
  const { parent } = controller;

  const s = $derived($parent.sensitivity);

  let open = $state(false);
  // The slider position and hold being chosen; they start at the baby device's values.
  let position = $state(50);
  let hold = $state<number>(NoiseChoices.holdSeconds[2]);
  // Primitives, so a peer_status that repeats the same values does not overwrite what the parent
  // is choosing: a $derived of a primitive notifies only when the value changes.
  const knownThreshold = $derived(s.values?.threshold ?? null);
  const knownHold = $derived(s.values?.holdSeconds ?? null);
  // Null for an older baby device: then there is no window row and no window is sent.
  const knownWindow = $derived(s.values?.windowSeconds ?? null);
  let windowChosen = $state<number>(NoiseChoices.defaultWindowSeconds);
  $effect(() => {
    if (knownThreshold === null || knownHold === null) return;
    position = sensitivityOf(knownThreshold);
    hold = knownHold;
  });
  $effect(() => {
    if (knownWindow !== null) windowChosen = knownWindow;
  });
  const windowShown = $derived(
    knownWindow === null
      ? null
      : effectiveWindowSeconds({ windowSeconds: windowChosen, holdSeconds: hold }),
  );

  const chosenThreshold = $derived(thresholdOf(position));
  const chosenWarning = $derived(
    controller.gateWarning({ threshold: chosenThreshold, holdMs: hold * 1000 }),
  );

  const WARNING_KEY: Record<Exclude<GateWarningUi, "none">, MessageKey> = {
    alerts_late: "native.ui.gate.warnAlertsLate",
    may_not_hear_quiet_crying: "native.ui.gate.warnQuiet",
  };
  const REQUEST_KEY = {
    pending: "native.ui.sensitivity.pending",
    applied: "native.ui.sensitivity.applied",
    failed: "native.ui.sensitivity.failed",
  } as const satisfies Record<string, MessageKey>;
  const RELATION_KEY = {
    more_sensitive: "native.ui.sensitivity.relationMore",
    same: "native.ui.sensitivity.relationSame",
    less_sensitive: "native.ui.sensitivity.relationLess",
  } as const satisfies Record<string, MessageKey>;

  function apply(): void {
    controller.requestNoiseGate({
      threshold: chosenThreshold,
      holdMs: hold * 1000,
      ...(windowShown === null ? {} : { windowMs: windowShown * 1000 }),
    });
  }
</script>

{#if s.warning !== "none"}
  <!-- Stays while the value is risky, with the control closed too; colours are safety tokens. -->
  <p class="gs-sensitivity-chip" data-testid="parent_sensitivity_warning_chip">
    {$t(WARNING_KEY[s.warning])}
  </p>
{/if}

{#if s.button !== "hidden"}
  <div class="gs-stack gs-stack--tight" data-testid="parent_sensitivity">
    <Button
      variant="outline"
      block
      testid="parent_sensitivity_button"
      disabled={s.button === "disabled_needs_reconnect"}
      expanded={s.button === "enabled" ? open : undefined}
      onclick={() => (open = !open)}
    >
      {$t("native.ui.sensitivity.button")}
    </Button>

    {#if s.button === "disabled_needs_reconnect"}
      <p class="gs-hint" data-testid="parent_sensitivity_needs_reconnect">
        {$t("native.ui.sensitivity.needsReconnect")}
      </p>
    {:else}
      {#if open}
        <p data-testid="parent_sensitivity_values">
          {$t("native.ui.gateBoard.values", {
            dbfs: Math.round(dbfsOf(position)),
            seconds: hold,
          })}
        </p>
        <SensitivitySlider
          id="parent-sensitivity-slider"
          testid="parent_sensitivity_slider"
          {position}
          onchoose={(p) => (position = p)}
        />
        <HoldChoices
          id="parent-sensitivity-hold"
          testidPrefix="parent_sensitivity_hold"
          choices={NoiseChoices.holdSeconds}
          selected={hold}
          onchoose={(seconds) => (hold = seconds)}
        />
        {#if windowShown !== null}
          <WindowChoices
            id="parent-sensitivity-window"
            label="native.ui.sensitivity.windowLabel"
            choices={windowChoicesFor({ holdSeconds: hold })}
            selected={windowShown}
            onchoose={(seconds) => (windowChosen = seconds)}
          />
        {/if}
        {#if chosenWarning !== "none"}
          <p class="gs-sensitivity-choice-warning" data-testid="parent_sensitivity_choice_warning">
            {$t(WARNING_KEY[chosenWarning])}
          </p>
        {/if}
        <Button testid="parent_sensitivity_apply" block onclick={apply}>
          {$t("native.ui.sensitivity.apply")}
        </Button>
      {/if}
      {#if s.request !== null}
        <p role="status" data-testid="parent_sensitivity_request">{$t(REQUEST_KEY[s.request])}</p>
      {/if}
      {#if s.tooSoon}
        <p role="status" data-testid="parent_sensitivity_too_soon">
          {$t("native.ui.sensitivity.tooSoon")}
        </p>
      {/if}
      {#if s.ownSettingStatement}
        <p class="gs-hint" data-testid="parent_sensitivity_own">
          {$t("native.ui.sensitivity.ownSetting")}
        </p>
      {/if}
      {#if s.relation !== null}
        <p class="gs-hint" data-testid="parent_sensitivity_relation">
          {$t(RELATION_KEY[s.relation])}
        </p>
      {/if}
      {#if s.undoAvailable}
        <Button
          variant="outline"
          testid="parent_sensitivity_undo"
          onclick={() => controller.undoNoiseGate()}
        >
          {$t("native.ui.sensitivity.undo")}
        </Button>
      {/if}
    {/if}
  </div>
{/if}
