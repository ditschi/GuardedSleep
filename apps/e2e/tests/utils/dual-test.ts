import { expect, test, type BrowserContext, type Page } from "@playwright/test";
import { join } from "node:path";
import { fixturesDir, launchDualContexts, type DualContexts } from "./dual-context";
import { CLIPBOARD_PERMISSIONS, pairWeb } from "./web";

/*
 * The frame of a two-device test: start a baby and a parent browser with fake microphones, run the
 * body, and always close both again. Fixtures are named by file; select by test id, never by copy.
 */

export const SILENCE = "silence-30s.wav";
export const PULSES = "pulses-30s.wav";

/** A script the browser runs before each page of a context (a stub of a browser API). */
type InitScript = Parameters<BrowserContext["addInitScript"]>[0];

export interface DualSetup {
  /** Fake microphone of the baby device (default: digital silence). */
  baby?: string;
  /** Fake microphone of the parent device (default: digital silence). */
  parent?: string;
  /** Browser language of both devices: "de", "ar", ... */
  locale?: string;
  /** Browser permissions of both devices (default: microphone and clipboard). */
  permissions?: string[];
  /** The page both devices open (default: the dev server of the e2e run). */
  baseUrl?: string;
  /** The test's own time limit in ms (default: 3 minutes). */
  timeoutMs?: number;
  /** Stubs added to both devices before they load a page. */
  stubs?: InitScript[];
}

export const fixture = (name: string): string => join(fixturesDir, name);

/** Starts both devices for `setup`, runs `body` with them and closes them at the end. */
export async function withDual(
  setup: DualSetup,
  body: (dual: DualContexts) => Promise<void>,
): Promise<void> {
  test.setTimeout(setup.timeoutMs ?? 180_000);
  const dual = await launchDualContexts({
    babyFakeWav: fixture(setup.baby ?? SILENCE),
    parentFakeWav: fixture(setup.parent ?? SILENCE),
    permissions: setup.permissions ?? CLIPBOARD_PERMISSIONS,
    ...(setup.locale ? { locale: setup.locale } : {}),
    ...(setup.baseUrl ? { baseUrl: setup.baseUrl } : {}),
  });
  try {
    await addStubs(dual, setup.stubs ?? []);
    await body(dual);
  } finally {
    await dual.dispose();
  }
}

/** Like `withDual`, with both devices paired and connected before `body` runs. */
export async function withPairedDual(
  setup: DualSetup,
  body: (dual: DualContexts) => Promise<void>,
): Promise<void> {
  await withDual(setup, async (dual) => {
    await pairWeb(dual);
    await body(dual);
  });
}

/** Adds each stub to both devices. */
export async function addStubs(dual: DualContexts, stubs: readonly InitScript[]): Promise<void> {
  for (const stub of stubs) {
    await dual.baby.addInitScript(stub);
    await dual.parent.addInitScript(stub);
  }
}

/** Parent: Stop inside More, confirmed in the dialog. */
export async function stopParent(page: Page): Promise<void> {
  await page.getByTestId("parent_overflow").click();
  await page.getByTestId("parent_stop").click();
  await page.getByTestId("dialog_stop_confirm").click();
}

/** Baby: Stop, confirmed in the dialog. */
export async function stopBaby(page: Page): Promise<void> {
  await page.getByTestId("baby_stop").click();
  await page.getByTestId("dialog_stop_confirm").click();
}

/** The baby screen shows a connected link. */
export async function expectBabyConnected(page: Page, timeout = 60_000): Promise<void> {
  await expect(page.getByTestId("baby_status")).toHaveAttribute("data-state", "connected", {
    timeout,
  });
}
