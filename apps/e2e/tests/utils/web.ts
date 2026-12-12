import AxeBuilder from "@axe-core/playwright";
import { expect, type Locator, type Page } from "@playwright/test";
import type { DualContexts } from "./dual-context";

/*
 * Helpers for the apps/web screens. They select by test id (alpha-ux-flows.md section 4), never
 * by copy, and move through the pages client-side: the pairing key lives in page memory only, so
 * a full navigation would forget it.
 */

export const CLIPBOARD_PERMISSIONS = ["microphone", "clipboard-read", "clipboard-write"];

const SIGNALING = process.env.E2E_SIGNALING_URL ?? "wss://localhost:18788";

/**
 * Points the page at the e2e signaling server through the settings screen (advanced addresses).
 * The dev default is 8787, which a developer's own stack may be using. The addresses live in
 * page memory, so the baby device does this once per page load; the parent device takes the
 * addresses from the code.
 */
export async function useE2eSignaling(page: Page, url: string = SIGNALING): Promise<void> {
  await page.goto("/");
  // Own, shorter timeout: a broken first load should fail here with a clear message, not hang.
  await expect(
    page.getByTestId("settings_gear"),
    "the app did not render its start screen within 30 s (failed first load?)",
  ).toBeVisible({ timeout: 30_000 });
  await page.getByTestId("settings_gear").click();
  await page.getByTestId("settings_row_advanced").click();
  await page.getByTestId("advanced_warning_continue").click();
  await page.getByTestId("settings_url_input").fill(url);
  await page.getByTestId("settings_url_add").click();
  // Back leaves Advanced for the list, back again leaves Settings.
  await page.getByTestId("settings_back").click();
  await page.getByTestId("settings_back").click();
}

/** Baby device, role chosen: waits for the code, copies it and returns it from the clipboard. */
export async function copyPairingCode(page: Page): Promise<string> {
  await expect(page.getByTestId("baby_pair_qr")).toBeVisible({ timeout: 20_000 });
  await page.getByTestId("baby_pair_copy").click();
  await expect(page.getByTestId("baby_pair_copy")).toContainText(/\S/);
  return page.evaluate(() => navigator.clipboard.readText());
}

/** Baby device: opens the pairing screen and returns the code from the clipboard. */
export async function showCode(page: Page, signalingUrl?: string): Promise<string> {
  await useE2eSignaling(page, signalingUrl);
  await page.getByTestId("role_baby").click();
  return copyPairingCode(page);
}

/** Parent device, pairing screen open: pastes the code and connects. */
export async function submitPastedCode(page: Page, code: string): Promise<void> {
  await page.getByTestId("parent_pair_paste_field").fill(code);
  await page.getByTestId("parent_pair_paste_submit").click();
}

/** Parent device: pastes the code on the pairing screen and connects. */
export async function pasteCode(page: Page, code: string): Promise<void> {
  await page.goto("/");
  await page.getByTestId("role_parent").click();
  await submitPastedCode(page, code);
}

/** Both pages show a connected link. */
export async function expectConnected(dual: DualContexts): Promise<void> {
  await waitForBarKind(dual.parentPage, "connected");
  await expect(dual.babyPage.getByTestId("baby_status")).toHaveAttribute(
    "data-state",
    "connected",
    {
      timeout: 60_000,
    },
  );
}

/** Pairs the two pages and waits until both show a connected link. */
export async function pairWeb(dual: DualContexts, signalingUrl?: string): Promise<string> {
  const code = await showCode(dual.babyPage, signalingUrl);
  await pasteCode(dual.parentPage, code);
  await expectConnected(dual);
  return code;
}

/** The parent's ambient bar kind: connected, reconnecting, cant_reach, lost_for, baby_stopped, ... */
export async function waitForBarKind(
  page: Page,
  kind: string | RegExp,
  timeout = 60_000,
): Promise<void> {
  await expect(page.getByTestId("parent_bar")).toHaveAttribute("data-state", kind, {
    timeout,
  });
}

/** Fails with the violations (rule id and target) when axe finds any on the current screen. */
export async function expectNoAxeViolations(page: Page): Promise<void> {
  const { violations } = await new AxeBuilder({ page }).analyze();
  expect(
    violations.map((v) => `${v.id}: ${v.nodes.map((n) => n.target.join(" ")).join(" | ")}`),
  ).toEqual([]);
}

/**
 * Runs `check` on the card of a monitor banner. The stack shows two cards and folds the rest into
 * "+N more" (which notices exist depends on the host: its battery, its microphone), so when the
 * card is folded this opens the list, checks inside it and closes it again.
 */
export async function withBanner(
  page: Page,
  id: string,
  check: (card: Locator) => Promise<void>,
  timeout = 30_000,
): Promise<void> {
  // The pause banner has its own id (it holds the duration and end controls, as on Android).
  const card = page.getByTestId(id === "paused" ? "pause_banner" : `parent_banner_${id}`).first();
  const more = page.getByTestId("parent_banner_more");
  await expect(async () => {
    if (await card.isVisible()) {
      await check(card);
      return;
    }
    if (await more.isVisible()) {
      await more.click();
      await expect(card).toBeVisible({ timeout: 1_000 });
      await check(card);
      await page.keyboard.press("Escape");
      await expect(page.getByTestId("sheet_banners")).toBeHidden();
      return;
    }
    throw new Error(`banner ${id} is not shown`);
  }).toPass({ timeout });
}

/**
 * Pauses from the monitor and ends the pause again from its banner. The pause banner ranks last, so
 * it may sit behind "+N more"; `whilePaused` runs while the pause is on.
 */
export async function pauseThenEnd(
  page: Page,
  whilePaused: () => Promise<void> = async () => {},
): Promise<void> {
  await page.getByTestId("alert_pause_button").click();
  await withBanner(page, "paused", (card) => expect(card).toBeVisible());
  await whilePaused();
  await withBanner(page, "paused", (card) => card.getByTestId("pause_end_button").click());
  await expect(page.getByTestId("pause_banner")).toHaveCount(0);
}
