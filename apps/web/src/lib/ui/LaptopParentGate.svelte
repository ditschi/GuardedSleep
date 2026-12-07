<script lang="ts">
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import Card from "./Card.svelte";
  import { REACH_HINT_AFTER_MS, type LaptopGateStage } from "./laptop-gate";

  type Props = {
    stage: Exclude<LaptopGateStage, "ready">;
    /** The tone played since the last answer: only then can the user confirm it. */
    played: boolean;
    /** The user said they did not hear the last tone. */
    notHeard: boolean;
    onplay: () => void;
    onheard: () => void;
    onnotheard: () => void;
  };

  let { stage, played, notHeard, onplay, onheard, onnotheard }: Props = $props();

  // Neutral first: the hint only appears when the wait is long, and goes away with the stage.
  let hint = $state(false);
  $effect(() => {
    hint = false;
    if (stage !== "reach") return;
    const id = setTimeout(() => (hint = true), REACH_HINT_AFTER_MS);
    return () => clearTimeout(id);
  });
</script>

<!-- A laptop parent in local mode: the start checks before "monitoring started". The alert screens
     of the monitor still come first, so an alarm is never hidden behind this card. -->
<div class="gs-stack" data-testid="laptop_gate" data-stage={stage}>
  <h1 tabindex="-1" data-route-heading class="gs-headline" data-testid="laptop_title">
    {$t("webScreens.laptop.title")}
  </h1>
  <p data-testid="laptop_power_gate">{$t("webScreens.laptop.powerNote")}</p>

  {#if stage === "tone"}
    <Card tone="variant" testid="laptop_tone">
      <p>{$t("webScreens.laptop.toneBody")}</p>
      {#if notHeard}
        <p data-testid="laptop_tone_fix">{$t("webScreens.laptop.toneFix")}</p>
      {/if}
      <Button variant="tonal" testid="laptop_tone_play" onclick={onplay}>
        {$t("webScreens.laptop.tonePlay")}
      </Button>
      {#if played}
        <Button variant="primary" testid="laptop_tone_heard" onclick={onheard}>
          {$t("webScreens.laptop.toneHeard")}
        </Button>
        <Button variant="outline" testid="laptop_tone_not_heard" onclick={onnotheard}>
          {$t("webScreens.laptop.toneNotHeard")}
        </Button>
      {/if}
    </Card>
  {:else}
    <Card tone="variant" testid="laptop_reach">
      <p role="status">{$t("webScreens.laptop.reachWaiting")}</p>
      {#if hint}
        <p data-testid="laptop_reach_hint">{$t("webScreens.laptop.reachHint")}</p>
      {/if}
    </Card>
  {/if}
</div>
