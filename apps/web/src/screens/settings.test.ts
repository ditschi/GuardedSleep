import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { readdirSync } from "node:fs";
import { resolve } from "node:path";
import { get } from "svelte/store";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { SOURCE_URL } from "../lib/build-info";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";
import { ENDONYMS, LOCALES } from "../lib/i18n/bundles";
import { locale } from "../lib/i18n/store";
import { THEME_STORAGE_KEY } from "../lib/theme";
import { sensitivityOf } from "../lib/ui/sensitivity";
import { openAdvancedPage, openSettingsPage } from "../test/screen-fixtures";

function open(controller: FakeController) {
  window.history.replaceState(null, "", "/settings");
  return render(App, { controller });
}

/** Types an address into the signaling field and presses Add; returns the field. */
async function addUrl(value: string): Promise<HTMLElement> {
  const input = await screen.findByTestId("settings_url_input");
  await fireEvent.input(input, { target: { value } });
  await fireEvent.click(screen.getByTestId("settings_url_add"));
  return input;
}

/** The error shown under a form field says `text`. */
async function expectError(testId: string, text: string): Promise<void> {
  expect(await screen.findByTestId(testId)).toHaveTextContent(text);
}

describe("S12 settings", () => {
  let c: FakeController;
  beforeEach(() => {
    c = createFakeController();
    localStorage.clear();
  });
  afterEach(() => {
    window.history.replaceState(null, "", "/");
    locale.set("en");
    delete document.documentElement.dataset.theme;
    delete document.documentElement.dataset.scheme;
  });

  it("has a heading, a back button and the theme choices", async () => {
    open(c);
    await openSettingsPage("display");
    expect(await screen.findByTestId("settings_title")).toHaveTextContent("Settings");
    expect(screen.getByTestId("settings_theme_dark")).toBeChecked();
    expect(screen.getByLabelText("Light")).toBeInTheDocument();
    expect(screen.getByLabelText("Match system")).toBeInTheDocument();
  });

  it("switches the theme, applies it and remembers it for the next first paint", async () => {
    open(c);
    await openSettingsPage("display");
    await fireEvent.click(await screen.findByTestId("settings_theme_light"));
    expect(get(c.settings).theme).toBe("light");
    await waitFor(() => expect(document.documentElement.dataset.theme).toBe("light"));
    // The light setting selects the Day scheme.
    expect(document.documentElement.dataset.scheme).toBe("day");
    // The theme is no secret; this key is the only one the boot script reads.
    expect(localStorage.getItem(THEME_STORAGE_KEY)).toBe("light");
  });

  it("credits the bundled typefaces in the About group", async () => {
    open(c);
    await openSettingsPage("about");
    expect(await screen.findByTestId("settings_font_credit")).toHaveTextContent(
      "Bricolage Grotesque and Atkinson Hyperlegible Next, SIL Open Font License 1.1",
    );
  });

  it("offers the source code in the About group (AGPL-3.0 §13)", async () => {
    open(c);
    await openSettingsPage("about");
    const link = await screen.findByTestId("settings_source_link");
    expect(link).toHaveTextContent("Source code (AGPL-3.0-or-later)");
    expect(link).toHaveAttribute("href", SOURCE_URL);
    expect(link).toHaveAttribute("target", "_blank");
    expect(link).toHaveAttribute("rel", "noopener noreferrer");
  });

  it("shows the build version in the About group", async () => {
    open(c);
    await openSettingsPage("about");
    expect(await screen.findByTestId("settings_version")).toHaveTextContent(
      /^Version \S+ \(\S+, \S+\)$/,
    );
  });

  it("lists the system default first, then every shipped locale by endonym", async () => {
    open(c);
    await openSettingsPage("language");
    const select = await screen.findByTestId("settings_language");
    const options = within(select).getAllByRole("option");
    expect(options.map((o) => (o as HTMLOptionElement).value)).toEqual(["", ...LOCALES]);
    expect(options[0]).toHaveTextContent("Match system");
    expect(options.slice(1).map((o) => o.textContent)).toEqual(LOCALES.map((l) => ENDONYMS[l]));
    expect(within(select).getByRole("option", { name: "Deutsch" })).toBeInTheDocument();
    expect(within(select).getByRole("option", { name: "日本語" })).toBeInTheDocument();
    // Each name carries its own language and direction, so Arabic renders right to left.
    const arabic = within(select).getByRole("option", { name: "العربية" });
    expect(arabic).toHaveAttribute("lang", "ar");
    expect(arabic).toHaveAttribute("dir", "auto");
  });

  it("lists exactly the locales under locales/", () => {
    const shipped = readdirSync(resolve(process.cwd(), "../../locales"))
      .filter((n) => n.endsWith(".json") && n !== "critical.json" && n !== "endonyms.json")
      .map((n) => n.replace(/\.json$/, ""))
      .sort();
    expect([...LOCALES].sort()).toEqual(shipped);
  });

  it("switches the page to right-to-left for Arabic and back", async () => {
    open(c);
    await openSettingsPage("language");
    await fireEvent.change(await screen.findByTestId("settings_language"), {
      target: { value: "ar" },
    });
    await waitFor(() => expect(document.documentElement.dir).toBe("rtl"));
    await fireEvent.change(screen.getByTestId("settings_language"), { target: { value: "en" } });
    await waitFor(() => expect(document.documentElement.dir).toBe("ltr"));
  });

  it("changes the language", async () => {
    open(c);
    await openSettingsPage("language");
    await fireEvent.change(await screen.findByTestId("settings_language"), {
      target: { value: "de" },
    });
    expect(get(c.settings).language).toBe("de");
    await waitFor(() => expect(document.documentElement.lang).toBe("de"));
    await fireEvent.change(screen.getByTestId("settings_language"), { target: { value: "" } });
    expect(get(c.settings).language).toBeNull();
  });

  it("sets the sensitivity on the baby device only", async () => {
    c.app.update((s) => ({ ...s, role: "baby" }));
    open(c);
    await openSettingsPage("detection");
    const slider = await screen.findByTestId("settings_sensitivity");
    expect(slider).toHaveValue(String(sensitivityOf(get(c.settings).threshold)));
    await fireEvent.change(slider, { target: { value: "100" } });
    expect(get(c.settings).threshold).toBeLessThan(0.05);
  });

  it("points the parent device to the baby device for sensitivity", async () => {
    c.app.update((s) => ({ ...s, role: "parent" }));
    open(c);
    await openSettingsPage("alerts");
    expect(await screen.findByTestId("settings_sensitivity_note")).toHaveTextContent(
      "set on the baby device",
    );
    expect(screen.queryByTestId("settings_sensitivity")).toBeNull();
  });

  it("hides the signaling addresses behind one warning", async () => {
    open(c);
    await screen.findByTestId("settings_title");
    expect(screen.queryByTestId("settings_url_input")).toBeNull();
    await openSettingsPage("advanced");
    const dialog = screen.getByTestId("dialog_advanced");
    expect(dialog).toHaveTextContent("Wrong values here can stop the devices from connecting");
    await fireEvent.click(within(dialog).getByTestId("advanced_warning_continue"));
    expect(await screen.findByTestId("settings_url_input")).toBeInTheDocument();
  });

  describe("signaling addresses", () => {
    it("adds a valid address and lists it", async () => {
      open(c);
      await openAdvancedPage();
      const input = await addUrl(" ws://192.168.1.5:8787 ");
      expect(get(c.settings).signalingUrls).toEqual(["ws://192.168.1.5:8787"]);
      expect(await screen.findByTestId("settings_url_list")).toHaveTextContent("192.168.1.5:8787");
      expect(input).toHaveValue("");
    });

    it("rejects an address that is not ws:// or wss://", async () => {
      open(c);
      await openAdvancedPage();
      const input = await addUrl("http://relay.example.test");
      await expectError("settings_url_error", "must start with wss:// or ws://");
      expect(get(c.settings).signalingUrls).toEqual([]);
      await fireEvent.input(input, { target: { value: "wss://relay.example.test" } });
      await waitFor(() => expect(screen.queryByTestId("settings_url_error")).toBeNull());
    });

    it("does not list an address twice, and removes one", async () => {
      c.settings.update((s) => ({ ...s, signalingUrls: ["wss://a.test", "wss://b.test"] }));
      open(c);
      await openAdvancedPage();
      await addUrl("wss://a.test");
      expect(get(c.settings).signalingUrls).toEqual(["wss://a.test", "wss://b.test"]);
      await fireEvent.click(screen.getByTestId("signaling_delete_0"));
      await fireEvent.click(await screen.findByTestId("dialog_signaling_remove_confirm"));
      expect(get(c.settings).signalingUrls).toEqual(["wss://b.test"]);
    });
  });

  describe("TURN server", () => {
    async function fill(url: string, user: string, pass: string): Promise<void> {
      await fireEvent.input(await screen.findByTestId("settings_turn"), { target: { value: url } });
      await fireEvent.input(screen.getByTestId("settings_turn_user"), { target: { value: user } });
      await fireEvent.input(screen.getByTestId("settings_turn_pass"), { target: { value: pass } });
      await fireEvent.click(screen.getByTestId("settings_turn_save"));
    }

    it("masks the password and offers no Remove before anything is saved", async () => {
      open(c);
      await openAdvancedPage();
      expect(await screen.findByTestId("settings_turn_pass")).toHaveAttribute("type", "password");
      // The browser password manager must not store TURN credentials.
      expect(screen.getByTestId("settings_turn_pass")).toHaveAttribute("autocomplete", "off");
      expect(screen.getByTestId("settings_turn_user")).toHaveAttribute("autocomplete", "off");
      expect(screen.queryByTestId("settings_turn_remove")).toBeNull();
      expect(screen.queryByTestId("settings_turn_pass_saved")).toBeNull();
    });

    it.each([
      ["an address that is not turn: or turns:", "stun:x", "", "must start with turn: or turns:"],
      [
        "a user name without a password",
        "turn:turn.example.org",
        "test-only",
        "both user name and password",
      ],
    ])("rejects %s", async (_what, url, user, message) => {
      open(c);
      await openAdvancedPage();
      await fill(url, user, "");
      await expectError("settings_turn_error", message);
      expect(get(c.settings).turnUrl).toBeNull();
    });

    it("saves, clears the password field and says a password is saved", async () => {
      open(c);
      await openAdvancedPage();
      await fill(" turn:turn.example.org ", "test-only", "pw");
      expect(await screen.findByTestId("settings_turn_pass_saved")).toHaveTextContent(
        "Password saved",
      );
      expect(get(c.settings)).toMatchObject({
        turnUrl: "turn:turn.example.org",
        turnUsername: "test-only",
        turnPasswordSaved: true,
      });
      expect(screen.getByTestId("settings_turn_pass")).toHaveValue("");
      expect(screen.queryByTestId("settings_turn_error")).toBeNull();
      expect(screen.getByTestId("settings_turn_remove")).toBeInTheDocument();
    });

    it("keeps the saved password when saved again with an empty field", async () => {
      open(c);
      await openAdvancedPage();
      await fill("turn:turn.example.org", "test-only", "pw");
      await fireEvent.click(await screen.findByTestId("settings_turn_save"));
      expect(screen.queryByTestId("settings_turn_error")).toBeNull();
      expect(get(c.settings).turnPasswordSaved).toBe(true);
    });

    it("removes the entry and empties the fields", async () => {
      open(c);
      await openAdvancedPage();
      await fill("turn:turn.example.org", "test-only", "pw");
      await fireEvent.click(await screen.findByTestId("settings_turn_remove"));
      expect(c.calls).toContainEqual(["clearTurnServer"]);
      expect(get(c.settings).turnUrl).toBeNull();
      expect(screen.getByTestId("settings_turn")).toHaveValue("");
      expect(screen.getByTestId("settings_turn_user")).toHaveValue("");
      expect(screen.queryByTestId("settings_turn_remove")).toBeNull();
    });

    it("never writes the entry to browser storage", async () => {
      open(c);
      await openAdvancedPage();
      await fill("turn:turn.example.org", "turn-user-test-only", "turn-pw-test-only");
      await screen.findByTestId("settings_turn_pass_saved");
      const stored = [...Object.values(localStorage), ...Object.values(sessionStorage)].join("\n");
      expect(stored).not.toContain("turn-pw-test-only");
      expect(stored).not.toContain("turn-user-test-only");
      expect(stored).not.toContain("turn.example.org");
    });
  });

  it("goes back to the monitoring screen while monitoring, otherwise to the start", async () => {
    c.app.update((s) => ({ ...s, role: "parent", monitoring: true }));
    open(c);
    await fireEvent.click(await screen.findByTestId("settings_back"));
    await waitFor(() => expect(window.location.pathname).toBe("/parent"));
  });

  it("goes back to the start screen without a session", async () => {
    open(c);
    await fireEvent.click(await screen.findByTestId("settings_back"));
    await waitFor(() => expect(window.location.pathname).toBe("/"));
  });

  describe("connection alarm tone", () => {
    async function openAlerts(controller: FakeController, role: "parent" | "baby" = "parent") {
      controller.app.update((a) => ({ ...a, role }));
      window.history.replaceState(null, "", "/settings");
      render(App, { controller });
      if (role === "parent") await openSettingsPage("alerts");
    }

    it("has no Alerts row on the baby device", async () => {
      await openAlerts(c, "baby");
      await screen.findByTestId("settings_title");
      expect(screen.queryByTestId("settings_row_alerts")).toBeNull();
      expect(screen.queryByTestId("alarm_tone_list")).toBeNull();
    });

    it("lists the five tones inline in order, Low tagged, none silent", async () => {
      await openAlerts(c);
      await screen.findByTestId("alarm_tone_list");
      const ids = screen
        .getAllByRole("radio")
        .map((r) => r.getAttribute("data-testid"))
        .filter((id) => id?.startsWith("alarm_tone_"))
        .map((id) => id?.replace("alarm_tone_", ""));
      expect(ids).toEqual(["classic", "low", "beacon", "rising", "chime"]);
      expect(screen.getByTestId("alarm_tone_classic")).toBeChecked();
      expect(screen.getByTestId("alarm_tone_tag_low")).toHaveTextContent("Hard of hearing");
      expect(screen.getByTestId("alarm_tone_hint")).toHaveTextContent("Choose Low");
      expect(screen.getByTestId("alarm_tone_explanation")).toHaveTextContent("child's own sound");
      expect(screen.getByTestId("alarm_tone_test_warning")).toHaveTextContent("full alarm volume");
    });

    it("stores a choice next to the theme and previews, tests and stops", async () => {
      await openAlerts(c);
      await fireEvent.click(await screen.findByTestId("alarm_tone_rising"));
      expect(get(c.settings).connectionAlarmTone).toBe("rising");
      expect(localStorage.getItem("guardedsleep.alarmTone")).toBe("rising");

      await fireEvent.click(screen.getByTestId("alarm_tone_preview_low"));
      expect(c.calls).toContainEqual(["previewAlarmTone", "low"]);
      expect(screen.getByTestId("alarm_tone_preview_low")).toHaveAttribute("aria-pressed", "true");
      await fireEvent.click(screen.getByTestId("alarm_tone_preview_low"));
      expect(c.calls).toContainEqual(["stopAlarmTone"]);

      await fireEvent.click(screen.getByTestId("alarm_tone_test"));
      expect(c.calls).toContainEqual(["testAlarmTone", "rising"]);
      await fireEvent.click(await screen.findByTestId("alarm_tone_test_stop"));
      expect(await screen.findByTestId("alarm_tone_test")).toBeInTheDocument();
    });
  });
});
