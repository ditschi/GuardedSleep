<script lang="ts">
  import { useController } from "../lib/contract";
  import { t } from "../lib/i18n/store";
  import { useRouter } from "../lib/router-context";
  import Button from "../lib/ui/Button.svelte";

  /**
   * The baby device is full (`baby-hub-five-parents`): a plain notice instead of the monitor. The
   * monitoring screen never shows, so nothing looks like listening. OK ends the run and goes Home.
   */
  const controller = useController();
  const router = useRouter();
</script>

<section class="gs-screen" data-testid="parent_places_full_screen">
  <h1 tabindex="-1" data-route-heading data-testid="parent_places_full_text">
    {$t("native.ui.parent.placesFull")}
  </h1>
  <Button
    block
    testid="parent_places_full_ok"
    onclick={() => {
      controller.acknowledgePlacesFull();
      router.navigate("/");
    }}
  >
    {$t("native.ui.common.ok")}
  </Button>
</section>
