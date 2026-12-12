import { expect, test, type Page } from "@playwright/test";
import { withDual } from "./utils/dual-test";
import { pairWeb } from "./utils/web";

/**
 * Task 5.3 and AGENTS.md section 7.2: the PSK and the pairing material live in page memory only.
 * After pairing, and again after a reload, localStorage, sessionStorage, IndexedDB, the Cache API
 * and the cookies hold no key, no invite and no room id, and neither does the address bar.
 */

/** Runs in the page: every IndexedDB database with the content of its object stores. */
async function readIndexedDb(): Promise<Record<string, unknown>> {
  const promisify = <T>(request: IDBRequest<T>): Promise<T> =>
    new Promise((resolve, reject) => {
      request.onsuccess = () => resolve(request.result);
      request.onerror = () => reject(request.error);
    });
  const readDatabase = async (name: string): Promise<Record<string, unknown>> => {
    const db = await promisify(indexedDB.open(name));
    const stores: Record<string, unknown> = {};
    for (const store of Array.from(db.objectStoreNames)) {
      stores[store] = await promisify(db.transaction(store).objectStore(store).getAll());
    }
    db.close();
    return stores;
  };
  const databases: Record<string, unknown> = {};
  for (const info of (await indexedDB.databases?.()) ?? []) {
    if (info.name) databases[info.name] = await readDatabase(info.name);
  }
  return databases;
}

/** Runs in the page: every Cache API entry, with the body of the text ones. */
async function readCaches(): Promise<Record<string, unknown>> {
  const isText = /text|json|javascript|html|xml/;
  const readEntry = async (cache: Cache, request: Request) => {
    const response = await cache.match(request);
    const type = response?.headers.get("content-type") ?? "";
    return { url: request.url, text: isText.test(type) ? await response?.text() : undefined };
  };
  const dump: Record<string, unknown> = {};
  for (const name of await caches.keys()) {
    const cache = await caches.open(name);
    dump[name] = await Promise.all((await cache.keys()).map((r) => readEntry(cache, r)));
  }
  return dump;
}

/** Every readable byte of the page's storage as one string. */
async function dumpStorage(page: Page): Promise<string> {
  const web = await page.evaluate(() => ({
    localStorage: Object.fromEntries(Object.entries(localStorage)),
    sessionStorage: Object.fromEntries(Object.entries(sessionStorage)),
    url: location.href,
  }));
  const indexedDB = await page.evaluate(readIndexedDb);
  const caches = await page.evaluate(readCaches);
  return JSON.stringify({ ...web, indexedDB, caches });
}

function watchRoomIds(page: Page, roomIds: Set<string>): void {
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
}

const SEEDED_SETTINGS_KEYS = ["guardedsleep:signaling-url", "guardedsleep:app-preferences"];

test("pairing material is in memory only: pair, reload, nothing in storage", async () => {
  const roomIds = new Set<string>();
  await withDual({ timeoutMs: 150_000 }, async (dual) => {
    watchRoomIds(dual.babyPage, roomIds);
    watchRoomIds(dual.parentPage, roomIds);

    const invite = await pairWeb(dual);
    // The names of the connection and of this device are personal too (8c): memory only.
    await dual.parentPage.getByTestId("parent_overflow").click();
    await dual.parentPage.getByTestId("monitor_more_rename").click();
    await dual.parentPage.getByTestId("rename_dialog_field").fill("Zebra-connection-name");
    await dual.parentPage.getByTestId("rename_dialog_save").click();
    const key = (JSON.parse(invite) as { k: string }).k;
    expect(key).toHaveLength(43);
    expect([...roomIds].length, "the relay told us the room id").toBeGreaterThan(0);
    const secrets = {
      invite,
      key,
      name: "Zebra-connection-name",
      ...Object.fromEntries([...roomIds].map((r, i) => [`room${i}`, r])),
    };

    const expectNoSecrets = async (page: Page, when: string): Promise<void> => {
      const dump = await dumpStorage(page);
      for (const [name, secret] of Object.entries(secrets)) {
        expect(dump.includes(secret), `${name} found in storage ${when}`).toBe(false);
      }
      const cookies = JSON.stringify(await page.context().cookies());
      expect(cookies.includes(key), `key found in cookies ${when}`).toBe(false);
    };

    for (const page of [dual.babyPage, dual.parentPage])
      await expectNoSecrets(page, "while paired");

    // A reload forgets the session: the monitoring screens give way to the start screen.
    await Promise.all([dual.babyPage.reload(), dual.parentPage.reload()]);
    for (const page of [dual.babyPage, dual.parentPage]) {
      await expect(page.getByTestId("role_title")).toBeVisible({ timeout: 20_000 });
      await expectNoSecrets(page, "after the reload");
      // spec: web-client/no-pairing-storage-added
      // The role screen after a reload: no role, default or pairing key of any kind is stored.
      const stored = await page.evaluate(() => [
        ...Object.keys(localStorage),
        ...Object.keys(sessionStorage),
      ]);
      // Only the two settings keys that the test harness seeds (dual-context.ts): no role,
      // default or pairing key of any kind.
      expect(
        stored.filter((k) => !SEEDED_SETTINGS_KEYS.includes(k)),
        "browser storage after the reload",
      ).toEqual([]);
      // spec: web-client/off-by-default
      // spec: web-client/page-reload
      // "Remember this browser" is off: not even an empty IndexedDB database exists.
      expect(await page.evaluate(() => indexedDB.databases?.() ?? []), "databases").toEqual([]);
    }

    // Opening a monitoring address without a session does not resurrect one either.
    await dual.parentPage.goto("/parent");
    await expect(dual.parentPage.getByTestId("role_title")).toBeVisible();
    await expect(dual.parentPage).toHaveURL(/\/$/);
  });
});

test("the connection row starts monitoring with a tap", async () => {
  await withDual({ timeoutMs: 150_000 }, async (dual) => {
    await pairWeb(dual);
    const page = dual.parentPage;
    await page.getByTestId("parent_overflow").click();
    await page.getByTestId("parent_stop").click();
    await page.getByTestId("dialog_stop_confirm").click();
    const row = page.getByTestId("connection_row_parent_web");
    await expect(row).toBeVisible({ timeout: 20_000 });

    // spec: web-client/row-tap-starts-in-the-browser
    // A tap on the row outside its pencil and trash starts the connection again.
    await row.click();
    await expect(page.locator('[data-screen="parent_monitor"]')).toBeVisible({ timeout: 20_000 });
  });
});
