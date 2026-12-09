<script lang="ts">
  import type { Role } from "../contract";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  /**
   * Asks before one connection is forgotten (`manage-saved-connections`): two equal-weight
   * outlined buttons, "Keep" neutral and "Forget" in the error colour. The text says what the
   * other device still knows: a baby device does not tell the parent device.
   */
  type Props = {
    open: boolean;
    /** The name shown for the connection. */
    name: string;
    /** The session role of this device: the text differs by side. */
    role: Role;
    onconfirm: () => void;
  };

  let { open = $bindable(), name, role, onconfirm }: Props = $props();
</script>

<Dialog
  bind:open
  title={$t("native.ui.forget.title", { name })}
  testid="dialog_forget"
  equalActions
>
  <p>
    {role === "parent"
      ? $t("native.ui.forget.bodyParentSide", { name })
      : $t("native.ui.forget.bodyBabySide", { name })}
  </p>
  {#snippet actions()}
    <Button variant="outline" testid="dialog_forget_cancel" onclick={() => (open = false)}>
      {$t("native.ui.forget.keep")}
    </Button>
    <Button variant="outline-danger" testid="dialog_forget_confirm" onclick={onconfirm}>
      {$t("native.ui.forget.confirm")}
    </Button>
  {/snippet}
</Dialog>
