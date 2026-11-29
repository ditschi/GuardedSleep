import { fireEvent, render, screen, within } from "@testing-library/svelte";
import { afterEach, expect } from "vitest";
import App from "../App.svelte";
import { defaultLinkUi, type LinkUi } from "../lib/contract";
import { createFakeController, type FakeController } from "../lib/contract/fake-controller";
import { locale } from "../lib/i18n/store";
import { keepOpenDismissed } from "../lib/ui/browser-notes";

/** Shared fixtures of the monitor screen tests: open a route, build a baby or parent controller. */

export function open(path: string, controller: FakeController) {
  window.history.replaceState(null, "", path);
  return render(App, { controller });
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
    link: link({ phase: "connected", lastAliveElapsedMs: Date.now() }),
    quietSinceWallMs: Date.now() - 5 * 60_000,
  }));
  return c;
}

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
    link: link({ phase: "reconnecting", level, downSinceElapsedMs: Date.now() - downForMs }),
  }));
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
