<script lang="ts">
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  /**
   * The stop confirmation of `device-setup` "Stopping monitoring on the parent": one dialog for the
   * More sheet, the quiet Stop button and "Wrong connection?" of the alert screens. Opening or
   * cancelling it does nothing else: it silences and acknowledges no alert, so a running alarm keeps
   * sounding underneath. Two equal-weight outlined buttons, "Keep monitoring" neutral and "Stop
   * monitoring" in the error colour; Escape and the backdrop keep monitoring too.
   */
  type Props = {
    open: boolean;
    /** The connection name, when it has one. */
    name?: string | null;
    /** Replaces the parent text, for the baby device. */
    body?: string;
    /** The parent status bar at the top of the sheet; the baby device has none. */
    status?: boolean;
    onconfirm: () => void;
    testid?: string;
    confirmTestid?: string;
    cancelTestid?: string;
  };

  let {
    open = $bindable(),
    name = null,
    body,
    status = true,
    onconfirm,
    testid = "dialog_stop",
    confirmTestid = "dialog_stop_confirm",
    cancelTestid = "dialog_stop_cancel",
  }: Props = $props();
</script>

<Dialog
  bind:open
  title={name ? $t("native.ui.stop.titleNamed", { name }) : $t("native.ui.stop.title")}
  {testid}
  {status}
  equalActions
>
  <p>
    {body ??
      (name ? $t("native.ui.stop.parentBody", { name }) : $t("native.ui.stop.parentBodyDefault"))}
  </p>
  {#snippet actions()}
    <Button variant="outline" testid={cancelTestid} onclick={() => (open = false)}>
      {$t("native.ui.stop.cancel")}
    </Button>
    <Button variant="outline-danger" testid={confirmTestid} onclick={onconfirm}>
      {$t("native.ui.stop.confirm")}
    </Button>
  {/snippet}
</Dialog>
