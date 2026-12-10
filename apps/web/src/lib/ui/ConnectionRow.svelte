<script lang="ts">
  import { tick } from "svelte";
  import type { ConnectionUi, Role } from "../contract";
  import { useController } from "../contract";
  import { t } from "../i18n/store";
  import ForgetDialog from "./ForgetDialog.svelte";
  import Glyph from "./Glyph.svelte";
  import RenameDialog from "./RenameDialog.svelte";

  /**
   * The same connection row as on Android (`manage-saved-connections`): the name, the last used
   * line, a pencil that renames and a trash can that forgets after a question. The web keeps one
   * in-memory pairing, so there is no menu and no start pill: a tap on the name starts it.
   */
  type Props = {
    role: Role;
    connection: ConnectionUi;
    /** Today as a local epoch day (from the app state). */
    today: number;
    /** Called after a forget, for the screen to move the focus to its heading. */
    onforgotten?: () => void;
    /** Called after a tap started the connection, for the screen to follow it to the monitor. */
    onstarted?: () => void;
  };

  let { role, connection, today, onforgotten, onstarted }: Props = $props();

  const controller = useController();

  let renameOpen = $state(false);
  let forgetOpen = $state(false);
  let pencil: HTMLButtonElement | undefined = $state();

  // The numbered default is Android's; with one connection the plain default name is enough.
  const name = $derived(
    connection.name ??
      $t(
        role === "parent"
          ? "native.ui.connections.defaultBaby"
          : "native.ui.connections.defaultParent",
      ),
  );

  const lastUsed = $derived.by(() => {
    const day = connection.lastUsedDay;
    if (day === null) return $t("native.ui.connections.neverUsed");
    const ago = Math.max(0, today - day);
    if (ago === 0) return $t("native.ui.connections.usedToday");
    if (ago === 1) return $t("native.ui.connections.usedYesterday");
    return $t("native.ui.connections.usedDaysAgo", { count: ago });
  });

  const tag = $derived(`${role}_${connection.id}`);

  // The dialog gives the focus back to nothing once it is gone, so the pencil takes it.
  function focusPencil(): void {
    void tick().then(() => pencil?.focus());
  }

  function forget(): void {
    forgetOpen = false;
    controller.forgetConnection(role, connection.id);
    onforgotten?.();
  }
</script>

<div class="gs-conn-row" data-testid={`connection_row_${tag}`}>
  <button
    type="button"
    class="gs-conn-row__text"
    data-testid={`connection_start_${tag}`}
    aria-label={$t("native.ui.home.startConnection", { name })}
    onclick={() => {
      controller.startConnection(role, connection.id);
      onstarted?.();
    }}
  >
    <span class="gs-conn-row__name">{name}</span>
    <span class="gs-conn-row__used" data-testid={`connection_last_used_${tag}`}>{lastUsed}</span>
  </button>
  <button
    type="button"
    class="gs-icon-btn"
    bind:this={pencil}
    data-testid={`connection_rename_button_${tag}`}
    aria-label={$t("native.ui.connections.rename", { name })}
    onclick={() => (renameOpen = true)}
  >
    <Glyph name="edit" />
  </button>
  <button
    type="button"
    class="gs-icon-btn"
    data-testid={`connection_forget_button_${tag}`}
    aria-label={$t("native.ui.connections.forget", { name })}
    onclick={() => (forgetOpen = true)}
  >
    <Glyph name="trash" />
  </button>
</div>

<RenameDialog
  bind:open={renameOpen}
  current={name}
  onsave={(next) => controller.renameConnection(role, connection.id, next)}
  onclosed={focusPencil}
/>
<ForgetDialog bind:open={forgetOpen} {name} {role} onconfirm={forget} />
