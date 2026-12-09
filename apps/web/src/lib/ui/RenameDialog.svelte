<script lang="ts">
  import { untrack } from "svelte";
  import { MAX_NAME_LENGTH } from "../contract";
  import { t } from "../i18n/store";
  import Button from "./Button.svelte";
  import Dialog from "./Dialog.svelte";

  /**
   * Renames the one connection (`manage-saved-connections`): the field starts with the name shown,
   * Save needs a different, non-blank name, and a name the controller refuses keeps the dialog
   * open with the length hint. The name stays on this device, in memory.
   */
  type Props = {
    open: boolean;
    /** The name shown now; the field starts with it. */
    current: string;
    /** Saves the name; false when the controller refused it. */
    onsave: (name: string) => boolean;
    /** The parent status bar at the top of the sheet (while monitoring). */
    status?: boolean;
    /** Called after the dialog closed by any way, for the caller to place the focus. */
    onclosed?: () => void;
  };

  let { open = $bindable(), current, onsave, status = false, onclosed }: Props = $props();

  let value = $state("");
  let invalid = $state(false);
  const fieldId = $props.id();

  // A fresh field every time the dialog opens; typing is never reset while it stays open.
  $effect(() => {
    if (!open) return;
    value = untrack(() => current);
    invalid = false;
  });

  const trimmed = $derived(value.trim());
  const canSave = $derived(trimmed !== "" && trimmed !== current);

  function close(): void {
    open = false;
    onclosed?.();
  }

  function save(): void {
    if (!canSave) return;
    if (onsave(trimmed)) close();
    else invalid = true;
  }
</script>

<Dialog
  bind:open
  {status}
  title={$t("native.ui.connections.renameTitle")}
  testid="rename_dialog"
  onclose={() => onclosed?.()}
>
  <form
    class="gs-stack gs-stack--tight"
    onsubmit={(event) => {
      event.preventDefault();
      save();
    }}
  >
    <label for={fieldId} class="gs-hint">{$t("native.ui.connections.nameLabel")}</label>
    <input
      id={fieldId}
      class="gs-input"
      type="text"
      maxlength={MAX_NAME_LENGTH}
      autocomplete="off"
      data-testid="rename_dialog_field"
      bind:value
      oninput={() => (invalid = false)}
    />
    {#if invalid}
      <p class="gs-hint" role="alert" data-testid="rename_dialog_invalid">
        {$t("native.ui.connections.nameInvalid")}
      </p>
    {/if}
  </form>
  {#snippet actions()}
    <Button variant="text" testid="rename_dialog_cancel" onclick={close}>
      {$t("native.ui.connections.renameCancel")}
    </Button>
    <Button testid="rename_dialog_save" disabled={!canSave} onclick={save}>
      {$t("native.ui.connections.renameSave")}
    </Button>
  {/snippet}
</Dialog>
