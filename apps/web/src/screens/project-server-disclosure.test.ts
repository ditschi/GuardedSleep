import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, beforeEach, describe, expect, it } from "vitest";
import App from "../App.svelte";
import { makePairingState, type ConnectionPath } from "../lib/contract";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";
import { locale } from "../lib/i18n/store";
import { elapsedAt } from "../lib/time";
import { babyController, parentController } from "../test/screen-fixtures";

// Task 6.2 of `alpha-connection-model` (web part): the project server is disclosed where it is
// used, switched off in Advanced only, and the diagnostics name the last connection path. The
// platform hands the screens `SettingsState.projectServer` (null when the build does not use the
// project server), `AppState.onlyLocalPeerHint` and `ParentMonitorState.connectionPath`.

const INFO = {
  operator: "GuardedSleep project",
  country: "DE",
  privacyPolicy: "https://guardedsleep.mydata.rocks/datenschutz",
  imprint: "https://guardedsleep.mydata.rocks/impressum",
};
const INVITE = JSON.stringify({ v: 4, k: "AAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAAA" });

type SettingsPatch = Record<string, unknown>;

function withSettings(c: FakeController, patch: SettingsPatch): void {
  c.settings.update((s) => ({ ...s, ...patch }));
}

function openAt(path: string, c: FakeController) {
  window.history.replaceState(null, "", path);
  return render(App, { controller: c });
}

/** The project server is in use by this build; `onlyLocal` is the user's switch. */
function projectBuild(c: FakeController, onlyLocal = false): void {
  withSettings(c, { projectServer: INFO, onlyLocal });
}

afterEach(() => {
  window.history.replaceState(null, "", "/");
  locale.set("en");
});

describe("settings: the project server disclosure", () => {
  let c: FakeController;
  beforeEach(() => {
    c = createFakeController();
  });

  // spec: device-setup/settings-in-basic-and-advanced
  it("Basic shows the one-sentence disclosure and a collapsed 'Who runs it?'", async () => {
    projectBuild(c);
    openAt("/settings", c);
    expect(await screen.findByTestId("settings_project_disclosure")).toHaveTextContent(
      /GuardedSleep server in Germany/,
    );
    expect(screen.getByTestId("settings_project_who")).toBeInTheDocument();
    expect(screen.queryByTestId("settings_project_operator")).toBeNull();
    expect(screen.queryByTestId("settings_project_privacy")).toBeNull();
    expect(screen.queryByTestId("settings_project_imprint")).toBeNull();
  });

  it("'Who runs it?' expands to operator, country, privacy policy and imprint", async () => {
    projectBuild(c);
    openAt("/settings", c);
    await fireEvent.click(await screen.findByTestId("settings_project_who"));
    const operator = await screen.findByTestId("settings_project_operator");
    expect(operator).toHaveTextContent("GuardedSleep project");
    expect(operator).toHaveTextContent("DE");
    expect(screen.getByTestId("settings_project_privacy")).toHaveAttribute(
      "href",
      INFO.privacyPolicy,
    );
    expect(screen.getByTestId("settings_project_imprint")).toHaveAttribute("href", INFO.imprint);
  });

  it("is not shown when the build does not use the project server", async () => {
    openAt("/settings", c);
    await screen.findByTestId("settings_title");
    expect(screen.queryByTestId("settings_project_disclosure")).toBeNull();
    expect(screen.queryByTestId("settings_project_who")).toBeNull();
    expect(screen.queryByTestId("settings_project_off")).toBeNull();
  });

  it("with 'Only same Wi-Fi or my own server' on it says the server is off instead", async () => {
    projectBuild(c, true);
    openAt("/settings", c);
    expect(await screen.findByTestId("settings_project_off")).toHaveTextContent(
      "The GuardedSleep server is off on this device.",
    );
    expect(screen.queryByTestId("settings_project_disclosure")).toBeNull();
    expect(screen.queryByTestId("settings_project_who")).toBeNull();
  });
});

describe("settings: the off switch lives in Advanced", () => {
  let c: FakeController;
  beforeEach(() => {
    c = createFakeController();
    projectBuild(c);
  });

  // spec: device-setup/risky-settings-only-in-advanced
  it("Basic has no 'Only same Wi-Fi or my own server' switch", async () => {
    openAt("/settings", c);
    await screen.findByTestId("settings_title");
    expect(screen.queryByTestId("settings_only_local")).toBeNull();
  });

  it("appears after the advanced confirm dialog, with label and hint, and sets onlyLocal", async () => {
    openAt("/settings", c);
    await fireEvent.click(await screen.findByTestId("settings_advanced_toggle"));
    await fireEvent.click(
      within(screen.getByTestId("dialog_advanced")).getByTestId("dialog_advanced_confirm"),
    );
    const sw = await screen.findByTestId("settings_only_local");
    expect(sw).not.toBeChecked();
    const label = sw.closest("label") ?? sw.parentElement;
    expect(label).toHaveTextContent("Only same Wi-Fi or my own server");
    expect(screen.getByTestId("settings_only_local_hint")).toHaveTextContent(
      "Monitoring then works only on the same Wi-Fi or with your own server.",
    );
    await fireEvent.click(sw);
    await waitFor(() => expect(sw).toBeChecked());
    expect(await screen.findByTestId("settings_project_off")).toBeInTheDocument();
  });
});

describe("pairing screens: the disclosure before the first code", () => {
  let c: FakeController;
  beforeEach(() => {
    c = createFakeController();
  });

  it.each([["/baby/pair"], ["/parent/pair"]])(
    "%s shows the sentence when it applies",
    async (path) => {
      projectBuild(c);
      openAt(path, c);
      expect(await screen.findByTestId("pair_project_disclosure")).toHaveTextContent(
        /GuardedSleep server in Germany/,
      );
    },
  );

  it.each([["/baby/pair"], ["/parent/pair"]])(
    "%s shows nothing when only local is on",
    async (path) => {
      projectBuild(c, true);
      openAt(path, c);
      await screen.findByRole("heading", { level: 1 });
      expect(screen.queryByTestId("pair_project_disclosure")).toBeNull();
    },
  );

  it.each([["/baby/pair"], ["/parent/pair"]])(
    "%s shows nothing in a build without it",
    async (path) => {
      openAt(path, c);
      await screen.findByRole("heading", { level: 1 });
      expect(screen.queryByTestId("pair_project_disclosure")).toBeNull();
    },
  );

  // spec: signaling-relay/own-server-only-nothing-configured
  it("the baby with only local on and no own server explains what pairing needs", async () => {
    projectBuild(c, true);
    openAt("/baby/pair", c);
    c.pairing.set(
      makePairingState("showing_code", {
        codePayload: INVITE,
        expiresAtElapsedMs: elapsedAt(Date.now() + 272_000),
      }),
    );
    expect(await screen.findByTestId("baby_pair_only_local_hint")).toHaveTextContent(
      /same Wi-Fi or an own server/i,
    );
  });

  it("the baby with an own relay URL gets no such hint", async () => {
    projectBuild(c, true);
    withSettings(c, { advancedEnabled: true, signalingUrls: ["wss://relay.example.test"] });
    openAt("/baby/pair", c);
    await screen.findByRole("heading", { level: 1 });
    expect(screen.queryByTestId("baby_pair_only_local_hint")).toBeNull();
  });
});

describe("the peer still announces the project server", () => {
  it("the parent pair screen shows the hint when the platform raised the flag", async () => {
    const c = createFakeController();
    projectBuild(c, true);
    c.app.update((s) => ({ ...s, onlyLocalPeerHint: true }));
    openAt("/parent/pair", c);
    expect(await screen.findByTestId("only_local_peer_hint")).toHaveTextContent(
      /Turn the setting off there too/,
    );
  });

  it("the settings show it too, and nothing without the flag", async () => {
    const c = createFakeController();
    projectBuild(c, true);
    openAt("/settings", c);
    await screen.findByTestId("settings_title");
    expect(screen.queryByTestId("only_local_peer_hint")).toBeNull();
    c.app.update((s) => ({ ...s, onlyLocalPeerHint: true }));
    expect(await screen.findByTestId("only_local_peer_hint")).toBeInTheDocument();
  });
});

describe("baby monitor: who is connected", () => {
  it("names the connected parent device", async () => {
    const c = babyController();
    c.baby.update((b) => ({ ...b, parentName: "Anna's phone" }));
    openAt("/baby", c);
    expect(await screen.findByTestId("baby_connected_to")).toHaveTextContent(
      "Connected to Anna's phone",
    );
  });

  it("falls back to the plain line when the parent sent no name", async () => {
    const c = babyController();
    c.baby.update((b) => ({ ...b, parentName: "" }));
    openAt("/baby", c);
    expect(await screen.findByTestId("baby_connected_to")).toHaveTextContent(
      "Connected to the parent device",
    );
  });

  it("'Not my device' asks, and forgets the pairing on confirm", async () => {
    const c = babyController();
    c.baby.update((b) => ({ ...b, parentName: "Anna's phone" }));
    openAt("/baby", c);
    await fireEvent.click(await screen.findByTestId("baby_not_my_device"));
    const dialog = await screen.findByTestId("dialog_forget");
    expect(c.calls.some(([name]) => name === "forgetPairing")).toBe(false);
    await fireEvent.click(within(dialog).getByTestId("dialog_forget_confirm"));
    expect(c.calls.some(([name]) => name === "forgetPairing")).toBe(true);
  });

  it("shows a security warning when an unknown device tried to connect", async () => {
    const c = babyController();
    c.baby.update((b) => ({ ...b, securityWarning: true }));
    openAt("/baby", c);
    expect(await screen.findByTestId("baby_security_warning")).toBeInTheDocument();
  });

  it("shows neither without a connected parent or a warning", async () => {
    const c = babyController();
    openAt("/baby", c);
    await screen.findByTestId("baby_status");
    expect(screen.queryByTestId("baby_not_my_device")).toBeNull();
    expect(screen.queryByTestId("baby_security_warning")).toBeNull();
  });
});

describe("parent: connection details name the last path", () => {
  it.each<[ConnectionPath]>([["lan"], ["internet"], ["relayed"]])("shows '%s'", async (path) => {
    const c = parentController();
    c.parent.update((p) => ({ ...p, connectionPath: path }));
    openAt("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    const line = await screen.findByTestId("diag_connection_path");
    expect(line).toHaveAttribute("data-path", path);
    expect(line).toHaveTextContent(/^Last connection: /);
  });

  // spec: device-setup/diagnostics-stay-on-the-device
  it("shows no path before an attempt has connected", async () => {
    const c = parentController();
    openAt("/parent", c);
    await fireEvent.click(await screen.findByTestId("parent_overflow"));
    await screen.findByTestId("sheet_more");
    expect(screen.queryByTestId("diag_connection_path")).toBeNull();
  });
});

describe("parent: the expired-code error", () => {
  // spec: pairing/code-expires
  it("also tells the user to check the date and time of both devices", async () => {
    const c = createFakeController();
    openAt("/parent/pair", c);
    c.pairing.set(makePairingState("failed", { error: "expired" }));
    const error = await screen.findByTestId("parent_pair_error");
    expect(error).toHaveTextContent("This code has expired");
    expect(error).toHaveTextContent(/date and time/i);
    expect(error).toHaveTextContent(/both devices/i);
  });
});
