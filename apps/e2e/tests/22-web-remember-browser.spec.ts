import { expect, test, type Page } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import type { DualContexts } from "./utils/dual-context";
import {
  findSecrets,
  readRememberDb,
  recordShapeProblems,
  REMEMBER_DB,
} from "./utils/remember-dump";
import { expectConnected, pairWeb } from "./utils/web";

/**
 * `remember-this-browser` (web-client): the switch in Settings. The other scenarios of the change
 * extend this file slice by slice.
 */

const PARENT_ROW = "connection_row_parent_web";

/** The remembered pairing is back as the parent's connection row. */
async function expectParentRow(page: Page): Promise<void> {
  await expect(page.getByTestId(PARENT_ROW)).toBeVisible({ timeout: 20_000 });
}

/**
 * The sealed pairing as it stands in the database, as text; null while none is written yet. The
 * write follows the state change asynchronously (seal, then IndexedDB), so a test that reloads
 * waits for it here instead of sleeping.
 */
async function sealedPairing(page: Page): Promise<string | null> {
  const dump = await readRememberDb(page);
  const record = dump?.stores.pairings?.[0];
  return record ? JSON.stringify(record.ct) : null;
}

/** Waits until the pairing is written, or, with `previous`, until it differs from that write. */
async function writtenSince(page: Page, previous: string | null = null): Promise<string> {
  await expect.poll(() => sealedPairing(page), { timeout: 20_000 }).not.toBe(previous);
  return (await sealedPairing(page)) as string;
}

/** The parent turns the switch on, pairs with the baby and reloads: the row is back. */
async function pairedAndReloaded(dual: DualContexts): Promise<void> {
  await turnOn(dual.parentPage);
  await pairWeb(dual);
  await writtenSince(dual.parentPage);
  await dual.parentPage.reload();
  await expectParentRow(dual.parentPage);
}

/** Renames the parent's connection and waits until the new name is sealed into the database. */
async function renameTo(page: Page, name: string): Promise<void> {
  const before = await writtenSince(page);
  await page.getByTestId("parent_overflow").click();
  await page.getByTestId("monitor_more_rename").click();
  await page.getByTestId("rename_dialog_field").fill(name);
  await page.getByTestId("rename_dialog_save").click();
  await writtenSince(page, before);
}

test("the switch is off by default, with the disclosure, and leaves no database", async ({
  page,
}) => {
  // spec: web-client/off-by-default
  await page.goto("/");
  await page.getByTestId("settings_gear").click();
  const toggle = page.getByTestId("settings_remember_browser");
  await expect(toggle).not.toBeChecked();
  await expect(page.getByTestId("settings_remember_browser_disclosure")).toBeVisible();
  // Neither the start-up check nor the probe may create the database.
  expect(await page.evaluate(() => indexedDB.databases?.() ?? [])).toEqual([]);
});

test("an IndexedDB that refuses to open gives a disabled switch with a hint", async ({ page }) => {
  // spec: web-client/storage-unavailable-failure
  await page.addInitScript(() => {
    IDBFactory.prototype.open = () => {
      throw new DOMException("blocked", "SecurityError");
    };
  });
  await page.goto("/");
  await page.getByTestId("settings_gear").click();
  await expect(page.getByTestId("settings_remember_browser")).toBeDisabled();
  await expect(page.getByTestId("settings_remember_browser_unavailable")).toBeVisible();
});

// The dump helper itself, shown red against a deliberately plaintext store (design D26): without
// this the "only ciphertext" scenario below could pass on a helper that finds nothing.
test("the database dump helper flags a plaintext record", async ({ page }) => {
  // spec: web-client/only-ciphertext-in-the-database-failure-guard
  await page.goto("/");
  await page.evaluate(
    (name) =>
      new Promise<void>((resolve, reject) => {
        const request = indexedDB.open(name, 1);
        request.onupgradeneeded = () => {
          const store = request.result.createObjectStore("pairings", { keyPath: "id" });
          const plain = JSON.stringify({ name: "Nursery", psk: "A".repeat(43) });
          store.put({
            id: "pairing",
            v: 1,
            iv: new Uint8Array(12),
            ct: new TextEncoder().encode(plain),
          });
        };
        request.onsuccess = () => {
          request.result.close();
          resolve();
        };
        request.onerror = () => reject(request.error);
      }),
    REMEMBER_DB,
  );
  const dump = await readRememberDb(page);
  expect(dump).not.toBeNull();
  expect(findSecrets(dump!, { name: "Nursery", psk: "A".repeat(43) })).toEqual(["name", "psk"]);
  expect(recordShapeProblems(dump!)).toContain("ct decodes to JSON");
});

/**
 * Turns the switch on from the role screen and comes back to it. The checkbox is checked at once
 * (its box is local), but the store exists only after the page created the database and its key;
 * a navigation before that aborts the creation, and the next page rightly finds the switch off.
 * So the test waits for the key, which is the last thing the creation writes.
 */
async function turnOn(page: Page): Promise<void> {
  await page.goto("/");
  await page.getByTestId("settings_gear").click();
  await page.getByTestId("settings_remember_browser").check();
  await expect(page.getByTestId("settings_remember_browser")).toBeChecked();
  await expect
    .poll(async () => (await readRememberDb(page))?.stores.key?.length ?? 0, { timeout: 20_000 })
    .toBe(1);
  await page.goto("/");
}

test("two quick navigations in a row keep the switch on, not the other-tab hint", async ({
  page,
}) => {
  // spec: web-client/second-tab
  await turnOn(page);
  await page.goto("/");
  await page.getByTestId("settings_gear").click();
  await expect(page.getByTestId("settings_remember_browser")).toBeChecked();
  await expect(page.getByTestId("settings_remember_browser_other_tab")).toHaveCount(0);
});

test("a remembered pairing survives reloads as a row, a tap connects, and only ciphertext is stored", async () => {
  // spec: web-client/parent-reload-with-the-switch-on
  // spec: web-client/baby-reload-with-the-switch-on
  // spec: web-client/no-automatic-start-after-a-reload
  // spec: web-client/only-ciphertext-in-the-database-failure-guard
  await withDual({ timeoutMs: 240_000 }, async (dual) => {
    for (const page of [dual.babyPage, dual.parentPage]) await turnOn(page);
    const invite = await pairWeb(dual);
    const key = (JSON.parse(invite) as { k: string }).k;
    await renameTo(dual.parentPage, "Nursery");
    await writtenSince(dual.babyPage);

    await Promise.all([dual.babyPage.reload(), dual.parentPage.reload()]);
    const rows = [
      [dual.parentPage, "connection_row_parent_web"],
      [dual.babyPage, "connection_row_baby_web"],
    ] as const;
    for (const [page, row] of rows) {
      await expect(page.getByTestId(row)).toBeVisible({ timeout: 20_000 });
      // No automatic start: the row waits for a tap.
      await expect(page.locator('[data-screen="parent_monitor"]')).toHaveCount(0);
    }
    await expect(dual.parentPage.getByTestId("connection_row_parent_web")).toContainText("Nursery");

    // About twenty reloads: the row is there every time (the lock is released and retaken).
    for (let i = 0; i < 20; i++) {
      await dual.parentPage.reload();
      await expectParentRow(dual.parentPage);
    }

    for (const page of [dual.babyPage, dual.parentPage]) {
      const dump = await readRememberDb(page);
      expect(dump, "the remembered database").not.toBeNull();
      expect(recordShapeProblems(dump!)).toEqual([]);
      expect(findSecrets(dump!, { key, name: "Nursery" })).toEqual([]);
    }

    // The baby row first, then the parent: a tap connects without a scan.
    await dual.babyPage.getByTestId("connection_row_baby_web").click();
    await dual.parentPage.getByTestId("connection_row_parent_web").click();
    await expectConnected(dual);
  });
});

test("a second tab shows no row and the other-tab hint; after the first closes, a reload restores it", async () => {
  // spec: web-client/second-tab
  await withDual({ timeoutMs: 240_000 }, async (dual) => {
    await pairedAndReloaded(dual);

    const second = await dual.parentPage.context().newPage();
    await second.goto("/");
    await expect(second.getByTestId("role_title")).toBeVisible();
    await expect(second.getByTestId("connection_row_parent_web")).toHaveCount(0);
    await second.getByTestId("settings_gear").click();
    await expect(second.getByTestId("settings_remember_browser")).toBeDisabled();
    await expect(second.getByTestId("settings_remember_browser_other_tab")).toBeVisible();

    await dual.parentPage.close();
    // The browser frees a closed page's lock a moment later; a reload must not race it.
    await expect
      .poll(() => second.evaluate(async () => (await navigator.locks.query()).held?.length ?? 0))
      .toBe(0);
    await second.goto("/");
    await expect(second.getByTestId("connection_row_parent_web")).toBeVisible({ timeout: 20_000 });
  });
});

test("with the switch on, no other storage holds the key, the name or a room id", async () => {
  // spec: web-client/never-another-storage-failure-guard
  // spec: web-client/rename-is-remembered
  const roomIds = new Set<string>();
  await withDual({ timeoutMs: 180_000 }, async (dual) => {
    for (const page of [dual.babyPage, dual.parentPage]) {
      page.on("websocket", (socket) => {
        const read = (frame: { payload: string | Buffer }): void => {
          try {
            const message = JSON.parse(String(frame.payload)) as { roomId?: string };
            if (message.roomId) roomIds.add(message.roomId);
          } catch {
            // Not a JSON text frame.
          }
        };
        socket.on("framereceived", read);
        socket.on("framesent", read);
      });
      await turnOn(page);
    }
    const invite = await pairWeb(dual);
    const key = (JSON.parse(invite) as { k: string }).k;
    await renameTo(dual.parentPage, "Nursery");
    await dual.parentPage.reload();
    await expect(dual.parentPage.getByTestId("connection_row_parent_web")).toContainText(
      "Nursery",
      {
        timeout: 20_000,
      },
    );

    // Everything except the remembered database itself, which the ciphertext test covers.
    const others = await dual.parentPage.evaluate(async () => {
      const cacheDump: Record<string, string[]> = {};
      for (const name of await caches.keys()) {
        const cache = await caches.open(name);
        cacheDump[name] = (await cache.keys()).map((r) => r.url);
      }
      return JSON.stringify({
        local: Object.fromEntries(Object.entries(localStorage)),
        session: Object.fromEntries(Object.entries(sessionStorage)),
        cookie: document.cookie,
        url: location.href,
        cacheDump,
      });
    });
    expect(roomIds.size).toBeGreaterThan(0);
    for (const secret of [key, "Nursery", ...roomIds]) {
      expect(others.includes(secret), `storage holds ${secret.slice(0, 4)}…`).toBe(false);
    }
  });
});

test("turning the switch off removes the database and a reload shows no row", async () => {
  // spec: web-client/turned-off
  // spec: web-client/forget-in-the-browser
  await withDual({ timeoutMs: 180_000 }, async (dual) => {
    await pairedAndReloaded(dual);
    await dual.parentPage.getByTestId("settings_gear").click();
    await dual.parentPage.getByTestId("settings_remember_browser").uncheck();
    await expect(dual.parentPage.getByTestId("settings_remember_browser")).not.toBeChecked();
    await expect
      .poll(() => readRememberDb(dual.parentPage), { message: "the database is gone" })
      .toBeNull();

    await dual.parentPage.goto("/");
    await expect(dual.parentPage.getByTestId("role_title")).toBeVisible();
    await expect(dual.parentPage.getByTestId("connection_row_parent_web")).toHaveCount(0);
  });
});

test("a tampered record gives no row and no database after the reload", async () => {
  // spec: web-client/unreadable-store-failure
  await withDual({ timeoutMs: 180_000 }, async (dual) => {
    const page = dual.parentPage;
    await pairedAndReloaded(dual);
    await page.evaluate(async (name) => {
      const wait = <T>(request: IDBRequest<T>): Promise<T> =>
        new Promise((resolve, reject) => {
          request.onsuccess = () => resolve(request.result);
          request.onerror = () => reject(request.error);
        });
      const db = await wait(indexedDB.open(name));
      const tx = db.transaction("pairings", "readwrite");
      const store = tx.objectStore("pairings");
      const row = (await wait(store.getAll()))[0] as { ct: ArrayBuffer };
      const bytes = new Uint8Array(row.ct);
      bytes[0] = (bytes[0] ?? 0) ^ 1;
      store.put(row);
      await new Promise<void>((resolve) => (tx.oncomplete = () => resolve()));
      db.close();
    }, REMEMBER_DB);

    await page.goto("/");
    await expect(page.getByTestId("role_title")).toBeVisible();
    await expect(page.getByTestId("connection_row_parent_web")).toHaveCount(0);
    expect(await readRememberDb(page)).toBeNull();
  });
});
