import { fireEvent, render, screen, waitFor, within } from "@testing-library/svelte";
import { afterEach, expect } from "vitest";
import App from "../App.svelte";
import { defaultLinkUi, type LinkUi, type Role } from "../lib/contract";
import type { AppController } from "../lib/contract";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";
import { locale } from "../lib/i18n/store";
import { keepOpenDismissed } from "../lib/ui/browser-notes";
import { elapsedAt } from "../lib/time";

/** Shared fixtures of the monitor screen tests: open a route, build a baby or parent controller. */

export function open(path: string, controller: AppController) {
  window.history.replaceState(null, "", path);
  return render(App, { controller });
}

/** Opens one page of the flat Settings list (`settings_row_<row>`). */
export async function openSettingsPage(row: string): Promise<void> {
  await fireEvent.click(await screen.findByTestId(`settings_row_${row}`));
}

/** Opens Advanced the way a user does: the row, then the one warning. */
export async function openAdvancedPage(): Promise<void> {
  await openSettingsPage("advanced");
  await fireEvent.click(await screen.findByTestId("advanced_warning_continue"));
}

/** The controller reports a running Listen with `leftMs` to go. */
export function reportListening(controller: FakeController, leftMs: number): void {
  const listenUntilElapsedMs = elapsedAt(Date.now() + leftMs);
  controller.parent.update((p) => ({ ...p, listen: "on", listenUntilElapsedMs }));
}

export const link = (over: Partial<LinkUi>): LinkUi => ({ ...defaultLinkUi(), ...over });

export function babyController(): FakeController {
  const c = createFakeController();
  c.app.update((s) => ({ ...s, role: "baby", paired: true, monitoring: true }));
  c.baby.update((b) => ({ ...b, link: link({ phase: "connected" }) }));
  return c;
}

export function parentController(): FakeController {
  const c = createFakeController();
  c.app.update((s) => ({ ...s, role: "parent", paired: true, monitoring: true }));
  c.soundUnlocked.set(true);
  c.parent.update((p) => ({
    ...p,
    link: link({ phase: "connected", lastAliveElapsedMs: elapsedAt(Date.now()) }),
    quietSinceWallMs: Date.now() - 5 * 60_000,
  }));
  return c;
}

/** A paired, monitoring device of `role` whose link is connected and whose sound is unlocked. */
export function connectedController(role: Role, monitoring = true): FakeController {
  const c = createFakeController();
  c.app.update((s) => ({ ...s, role, paired: true, monitoring }));
  c.soundUnlocked.set(true);
  const connected = link({ phase: "connected" });
  if (role === "baby") c.baby.update((b) => ({ ...b, link: connected }));
  else c.parent.update((p) => ({ ...p, link: connected }));
  return c;
}

/** The test id that shows the monitor of `role` is on screen. */
export const monitorReadyId = (role: Role): string =>
  role === "baby" ? "baby_status" : "parent_headline";

/** Puts the page back as the next test expects it; call once per test file. */
export function resetScreenAfterEach(): void {
  afterEach(() => {
    keepOpenDismissed.set(false);
    window.history.replaceState(null, "", "/");
    locale.set("en");
    document.title = "";
  });
}

/** Opens a confirmation dialog from its trigger, checks what it says and confirms it. */
export async function confirmDialog(
  opener: string,
  dialogName: string,
  texts: string[],
): Promise<void> {
  await fireEvent.click(await screen.findByTestId(opener));
  const dialog = screen.getByTestId(`dialog_${dialogName}`);
  for (const text of texts) expect(dialog).toHaveTextContent(text);
  await fireEvent.click(within(dialog).getByTestId(`dialog_${dialogName}_confirm`));
}

/** The baby's link failed with this key (the screen names the cause). */
export function babyFailsWith(c: FakeController, failureKey: string): void {
  c.baby.update((b) => ({ ...b, link: link({ phase: "failed_needs_user", failureKey }) }));
}

/** The parent's link is down at this level since `downForMs`. */
export function parentLinkDown(c: FakeController, level: number, downForMs: number): void {
  c.parent.update((p) => ({
    ...p,
    link: link({
      phase: "reconnecting",
      level,
      downSinceElapsedMs: elapsedAt(Date.now() - downForMs),
    }),
  }));
}

/**
 * A parent notice that replaces the monitoring screen: its text, no headline, and OK acknowledges
 * (`call`) and goes to Home. `id` is the shared test-id prefix, e.g. `parent_removed`.
 */
export async function expectNoticeThenOkGoesHome(
  c: FakeController,
  notice: { id: string; text: string; call: string },
): Promise<void> {
  open("/parent", c);
  expect(await screen.findByTestId(`${notice.id}_screen`)).toBeTruthy();
  expect(screen.getByTestId(`${notice.id}_text`).textContent).toContain(notice.text);
  expect(screen.queryByTestId("parent_headline")).toBeNull();
  await fireEvent.click(screen.getByTestId(`${notice.id}_ok`));
  expect(c.calls).toContainEqual([notice.call]);
  await waitFor(() => expect(window.location.pathname).toBe("/"));
}

/** Clicks a control and checks that the controller was asked to do the matching call. */
export async function clickExpectingCall(
  c: FakeController,
  testId: string,
  call: unknown[],
): Promise<void> {
  await fireEvent.click(screen.getByTestId(testId));
  expect(c.calls).toContainEqual(call);
}
