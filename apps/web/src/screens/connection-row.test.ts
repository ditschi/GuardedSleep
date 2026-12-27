import { fireEvent, screen, waitFor, within } from "@testing-library/svelte";
import { get } from "svelte/store";
import { describe, expect, it, vi } from "vitest";
import type { ConnectionUi, Role } from "../lib/contract";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";
import { open, parentController, resetScreenAfterEach } from "../test/screen-fixtures";

// The same connection row in the browser (`manage-saved-connections` 8c): the ids are the ones
// of Android. spec: web-client/rename-in-the-browser, rename-while-monitoring-in-the-browser,
// forget-in-the-browser, browser-parent-without-a-name

resetScreenAfterEach();

const TODAY = 20_000;
const ID = "web";

function connection(name: string | null): ConnectionUi {
  return {
    id: ID,
    name,
    isDefault: false,
    selected: true,
    lastUsedDay: TODAY,
    connected: false,
    manager: false,
  };
}

/** A paired device of `role` that is not monitoring, with its one connection on the role screen. */
function homeController(role: Role, name: string | null = "Grandma's"): FakeController {
  const c = createFakeController();
  const list = [connection(name)];
  c.app.update((s) => ({
    ...s,
    role,
    paired: true,
    monitoring: false,
    connections: list,
    parentConnections: role === "parent" ? list : [],
    babyConnections: role === "baby" ? list : [],
    connectionCaps: { parent: 1, baby: 1 },
    todayEpochDay: TODAY,
  }));
  return c;
}

/** Opens Home of `role` with a controller whose start call turns monitoring on. */
function openHomeAndWatchStart(role: Role) {
  const c = homeController(role);
  const start = vi.spyOn(c, "startConnection").mockImplementation(() => {
    c.app.update((s) => ({ ...s, monitoring: true }));
  });
  open("/", c);
  return start;
}

const rowId = (role: Role): string => `connection_row_${role}_${ID}`;

describe("the connection row on the role screen", () => {
  it("shows the name, the last used line and two labelled buttons", async () => {
    open("/", homeController("parent"));
    const row = await screen.findByTestId(rowId("parent"));
    expect(row).toHaveTextContent("Grandma's");
    expect(screen.getByTestId(`connection_last_used_parent_${ID}`)).toHaveTextContent("Used today");
    const pencil = screen.getByTestId(`connection_rename_button_parent_${ID}`);
    const trash = screen.getByTestId(`connection_forget_button_parent_${ID}`);
    expect(pencil).toHaveAccessibleName("Rename Grandma's");
    expect(trash).toHaveAccessibleName("Forget Grandma's");
    // No "Connect automatically" menu in the browser.
    expect(screen.queryByTestId(`connection_menu_button_parent_${ID}`)).toBeNull();
  });

  it("reads 'Used yesterday' once the page is open past midnight", async () => {
    const c = homeController("parent");
    c.app.update((s) => ({ ...s, todayEpochDay: TODAY + 1 }));
    open("/", c);
    expect(await screen.findByTestId(`connection_last_used_parent_${ID}`)).toHaveTextContent(
      "Used yesterday",
    );
  });

  it("names an unnamed connection after the other device, per role", async () => {
    open("/", homeController("parent", null));
    expect(await screen.findByTestId(rowId("parent"))).toHaveTextContent("Baby device");
  });

  it("names an unnamed baby-side connection 'Parent device'", async () => {
    open("/", homeController("baby", null));
    expect(await screen.findByTestId(rowId("baby"))).toHaveTextContent("Parent device");
  });

  it("is not shown while monitoring, nor without a connection", async () => {
    const monitoring = homeController("parent");
    monitoring.app.update((s) => ({ ...s, monitoring: true }));
    open("/", monitoring);
    await screen.findByTestId("role_title");
    expect(screen.queryByTestId(rowId("parent"))).toBeNull();
  });

  it("shows no row on a fresh page", async () => {
    open("/", createFakeController());
    await screen.findByTestId("role_title");
    expect(screen.queryByTestId(/^connection_row_/)).toBeNull();
  });

  it("renames through the pencil: prefilled, Save only for a changed name, focus back", async () => {
    const c = homeController("parent");
    const rename = vi.spyOn(c, "renameConnection").mockReturnValue(true);
    open("/", c);
    const pencil = await screen.findByTestId(`connection_rename_button_parent_${ID}`);
    await fireEvent.click(pencil);
    const dialog = await screen.findByTestId("rename_dialog");
    const field = within(dialog).getByTestId("rename_dialog_field") as HTMLInputElement;
    const save = within(dialog).getByTestId("rename_dialog_save");
    expect(field.value).toBe("Grandma's");
    expect(save).toBeDisabled();
    await fireEvent.input(field, { target: { value: "   " } });
    expect(save).toBeDisabled();
    await fireEvent.input(field, { target: { value: "Grandpa's" } });
    expect(save).toBeEnabled();
    await fireEvent.click(save);
    expect(rename).toHaveBeenCalledWith("parent", ID, "Grandpa's");
    await waitFor(() => expect(screen.getByTestId("rename_dialog")).not.toHaveAttribute("open"));
    await waitFor(() => expect(pencil).toHaveFocus());
  });

  it("takes at most 30 characters in the name field", async () => {
    open("/", homeController("parent"));
    await fireEvent.click(await screen.findByTestId(`connection_rename_button_parent_${ID}`));
    expect(screen.getByTestId("rename_dialog_field")).toHaveAttribute("maxlength", "30");
  });

  it("keeps the dialog open with a hint when the controller refuses the name", async () => {
    const c = homeController("parent");
    vi.spyOn(c, "renameConnection").mockReturnValue(false);
    open("/", c);
    await fireEvent.click(await screen.findByTestId(`connection_rename_button_parent_${ID}`));
    const field = await screen.findByTestId("rename_dialog_field");
    await fireEvent.input(field, { target: { value: "Leo" } });
    await fireEvent.click(screen.getByTestId("rename_dialog_save"));
    expect(screen.getByTestId("rename_dialog")).toHaveAttribute("open");
    expect(screen.getByTestId("rename_dialog")).toHaveTextContent("Use 1 to 30 characters.");
  });

  it("cancel leaves the name and gives the focus back to the pencil", async () => {
    const c = homeController("parent");
    const rename = vi.spyOn(c, "renameConnection");
    open("/", c);
    const pencil = await screen.findByTestId(`connection_rename_button_parent_${ID}`);
    await fireEvent.click(pencil);
    await fireEvent.click(await screen.findByTestId("rename_dialog_cancel"));
    expect(rename).not.toHaveBeenCalled();
    await waitFor(() => expect(pencil).toHaveFocus());
  });

  it("asks before forgetting, with Keep and Forget of equal size", async () => {
    const c = homeController("parent");
    const forget = vi.spyOn(c, "forgetConnection");
    open("/", c);
    await fireEvent.click(await screen.findByTestId(`connection_forget_button_parent_${ID}`));
    const dialog = await screen.findByTestId("dialog_forget");
    expect(forget).not.toHaveBeenCalled();
    expect(dialog).toHaveTextContent("Forget Grandma's?");
    expect(dialog).toHaveTextContent("This device stops using Grandma's.");
    const keep = within(dialog).getByTestId("dialog_forget_cancel");
    const confirm = within(dialog).getByTestId("dialog_forget_confirm");
    expect(keep).toHaveTextContent("Keep");
    expect(confirm).toHaveTextContent("Forget");
    expect(confirm.closest("[data-equal]")).not.toBeNull();
    expect(keep.parentElement).toBe(confirm.parentElement);
  });

  it("says on the baby side that the parent device is not told", async () => {
    open("/", homeController("baby"));
    await fireEvent.click(await screen.findByTestId(`connection_forget_button_baby_${ID}`));
    expect(await screen.findByTestId("dialog_forget")).toHaveTextContent("It is not told");
  });

  it("Keep closes the dialog and forgets nothing", async () => {
    const c = homeController("parent");
    const forget = vi.spyOn(c, "forgetConnection");
    open("/", c);
    await fireEvent.click(await screen.findByTestId(`connection_forget_button_parent_${ID}`));
    await fireEvent.click(await screen.findByTestId("dialog_forget_cancel"));
    expect(forget).not.toHaveBeenCalled();
    expect(screen.getByTestId("dialog_forget")).not.toHaveAttribute("open");
  });

  it("a tap on the name starts the connection and opens the monitor of that role", async () => {
    const start = openHomeAndWatchStart("parent");
    await fireEvent.click(await screen.findByTestId(`connection_start_parent_${ID}`));
    expect(start).toHaveBeenCalledWith("parent", ID);
    await waitFor(() => expect(window.location.pathname).toBe("/parent"));
  });

  it("the saved baby row carries a start button that does what a tap on the row does", async () => {
    const start = openHomeAndWatchStart("baby");
    const button = await screen.findByTestId("home_baby_start");
    expect(button).toHaveTextContent("Start as baby device");
    await fireEvent.click(button);
    expect(start).toHaveBeenCalledWith("baby", ID);
    await waitFor(() => expect(window.location.pathname).toBe("/baby"));
  });

  it("has no start button without a saved parent device", async () => {
    open("/", homeController("parent"));
    await screen.findByTestId(rowId("parent"));
    expect(screen.queryByTestId("home_baby_start")).toBeNull();
  });

  it("Forget forgets exactly this connection and moves the focus to the heading", async () => {
    const c = homeController("parent");
    const forget = vi.spyOn(c, "forgetConnection").mockImplementation(() => {
      c.app.update((s) => ({
        ...s,
        paired: false,
        connections: [],
        parentConnections: [],
      }));
    });
    open("/", c);
    await fireEvent.click(await screen.findByTestId(`connection_forget_button_parent_${ID}`));
    await fireEvent.click(await screen.findByTestId("dialog_forget_confirm"));
    expect(forget).toHaveBeenCalledWith("parent", ID);
    await waitFor(() => expect(screen.queryByTestId(rowId("parent"))).toBeNull());
    // The role screen offers a new connection again.
    expect(screen.getByTestId("role_parent")).toBeVisible();
    await waitFor(() => expect(screen.getByTestId("role_title")).toHaveFocus());
  });
});

describe("rename while monitoring", () => {
  function monitoring(name: string | null = "Baby device") {
    const c = parentController();
    const list = [connection(name)];
    c.app.update((s) => ({
      ...s,
      peerName: name,
      connections: list,
      parentConnections: list,
      todayEpochDay: TODAY,
    }));
    return c;
  }

  it("offers 'Rename this connection' in the More sheet and renames without stopping", async () => {
    const c = monitoring();
    const rename = vi.spyOn(c, "renameConnection").mockReturnValue(true);
    open("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    const more = await screen.findByTestId("monitor_more_rename");
    expect(more).toHaveTextContent("Rename this connection");
    await fireEvent.click(more);
    const field = (await screen.findByTestId("rename_dialog_field")) as HTMLInputElement;
    expect(field.value).toBe("Baby device");
    await fireEvent.input(field, { target: { value: "Leo's room" } });
    await fireEvent.click(screen.getByTestId("rename_dialog_save"));
    expect(rename).toHaveBeenCalledWith("parent", ID, "Leo's room");
    expect(get(c.app).monitoring).toBe(true);
    expect(c.calls).not.toContainEqual(["stopMonitoring"]);
    expect(screen.queryByTestId("monitor_more_forget")).toBeNull();
  });
});

describe("Name of this device in Settings", () => {
  it.each<Role>(["parent", "baby"])("is empty by default for the %s", async (role) => {
    const c = createFakeController();
    c.app.update((s) => ({ ...s, role, lastRole: role }));
    open("/settings", c);
    const field = (await screen.findByTestId("settings_device_name")) as HTMLInputElement;
    expect(field.value).toBe("");
    expect(field).toHaveAttribute("maxlength", "30");
    expect(screen.getByTestId("settings_device_name_help")).toHaveTextContent(
      "Shown on the other device when you set up a new connection.",
    );
  });

  it("keeps what the user types in the settings", async () => {
    const c = createFakeController();
    open("/settings", c);
    const field = await screen.findByTestId("settings_device_name");
    await fireEvent.input(field, { target: { value: "Nursery" } });
    expect(get(c.settings).deviceName).toBe("Nursery");
  });
});
