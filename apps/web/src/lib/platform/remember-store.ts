/**
 * The browser store behind "Remember this browser" (`remember-this-browser`, web-client): the
 * probe that decides whether the switch can work here, and the existence check that tells whether
 * a remembered pairing is on this device. Neither may create the database (design D13), because
 * with the switch off no IndexedDB database may exist at all.
 */

import { generateRememberKey, isDefiniteFailure, openRecord, sealRecord } from "./sealed-record";

export const REMEMBER_DB_NAME = "guardedsleep-remembered";

export type RememberAvailability = "available" | "unavailable";

/** What the page offers the probe; a plain object so unit tests need no browser. */
export interface ProbeEnv {
  isSecureContext: boolean;
  /** Local PC mode (a release build served from loopback): its origin is shared (design D23, D32). */
  localMode: boolean;
  hasSubtle: boolean;
  hasLocks: boolean;
  /** Opens the database without leaving one behind; rejects or throws where the browser refuses. */
  openDatabase: () => Promise<void>;
}

/** What is remembered (design D11); "Name of this device" and the TURN entry are not. */
export interface RememberedRecord {
  /** The role the pairing was made for. */
  role: "parent" | "baby";
  pskB64Url: string;
  urls: string[];
  pairedBefore: boolean;
  parentSecret: string | null;
  pinUntilS: number | null;
  name: string | null;
  lastUsedDay: number | null;
}

/** The port `WebController` takes; the adapter below is the only implementation. */
export interface RememberStore {
  probe(): Promise<RememberAvailability>;
  /** Whether a remembered store exists on this device. */
  exists(): Promise<boolean>;
  /** Takes this page's Web Lock for its lifetime (D14, D24); "other_tab" when another page holds it. */
  acquire(): Promise<"held" | "other_tab">;
  /** Creates the store with its key if it is missing (turning the switch on). */
  create(): Promise<void>;
  /** The remembered pairing; null when none. A record that cannot be opened is deleted (D16, D29). */
  load(): Promise<RememberedRecord | null>;
  save(record: RememberedRecord): Promise<void>;
  /** Asks the browser once for persistent storage; true when granted (D6). */
  requestPersistence(): Promise<boolean>;
  /** Deletes the whole database (one delete path, D30). */
  remove(): Promise<void>;
}

/** Whether the browser can create, read and lock a store here; any doubt is "unavailable". */
export async function probeRememberStore(env: ProbeEnv): Promise<RememberAvailability> {
  if (!env.isSecureContext || env.localMode || !env.hasSubtle || !env.hasLocks) {
    return "unavailable";
  }
  try {
    await env.openDatabase();
    return "available";
  } catch {
    return "unavailable";
  }
}

const KEY_STORE = "key";
const PAIRING_STORE = "pairings";
const KEY_ID = "key";
const PAIRING_ID = "pairing";
export const REMEMBER_LOCK = "guardedsleep-remembered";
/** How long a page waits for the lock before it counts as "another tab" (design D24). */
const LOCK_WAIT_MS = 1500;

const fail = (request: IDBRequest | IDBTransaction): Error =>
  request.error ?? new Error("indexeddb");

function promisify<T>(request: IDBRequest<T>): Promise<T> {
  return new Promise((resolve, reject) => {
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(fail(request));
  });
}

function finished(tx: IDBTransaction): Promise<void> {
  return new Promise((resolve, reject) => {
    tx.oncomplete = () => resolve();
    tx.onerror = () => reject(fail(tx));
    tx.onabort = () => reject(fail(tx));
  });
}

/**
 * Opens the database only if it exists; null when it does not. A missing one fires
 * `upgradeneeded`, whose transaction is aborted, so no database remains.
 */
function openExisting(factory: IDBFactory): Promise<IDBDatabase | null> {
  return new Promise((resolve, reject) => {
    const request = factory.open(REMEMBER_DB_NAME);
    let missing = false;
    request.onupgradeneeded = () => {
      missing = true;
      request.transaction?.abort();
    };
    request.onsuccess = () => {
      if (missing) {
        request.result.close();
        resolve(null);
      } else {
        resolve(request.result);
      }
    };
    request.onerror = (event) => {
      if (missing) {
        // The abort we caused: expected, not an error.
        event.preventDefault();
        resolve(null);
      } else {
        reject(fail(request));
      }
    };
    request.onblocked = () => reject(new Error("indexeddb"));
  });
}

/** Opens the database and creates its two stores on first use. */
function openOrCreate(factory: IDBFactory): Promise<IDBDatabase> {
  return new Promise((resolve, reject) => {
    const request = factory.open(REMEMBER_DB_NAME, 1);
    request.onupgradeneeded = () => {
      request.result.createObjectStore(KEY_STORE);
      request.result.createObjectStore(PAIRING_STORE, { keyPath: "id" });
    };
    request.onsuccess = () => resolve(request.result);
    request.onerror = () => reject(fail(request));
    request.onblocked = () => reject(new Error("indexeddb"));
  });
}

/** The key of this store; generated and kept on the first call, never exportable. */
async function ensureKey(db: IDBDatabase, subtle: SubtleCrypto): Promise<CryptoKey> {
  const existing = await promisify<CryptoKey | undefined>(
    db.transaction(KEY_STORE).objectStore(KEY_STORE).get(KEY_ID),
  );
  if (existing) return existing;
  const fresh = await generateRememberKey(subtle);
  const tx = db.transaction(KEY_STORE, "readwrite");
  const store = tx.objectStore(KEY_STORE);
  // Read again inside the write transaction: a key stored meanwhile wins.
  const kept = await promisify<CryptoKey | undefined>(store.get(KEY_ID));
  if (kept) return kept;
  store.put(fresh, KEY_ID);
  await finished(tx);
  return fresh;
}

function deleteDatabase(factory: IDBFactory): Promise<void> {
  return new Promise((resolve, reject) => {
    const request = factory.deleteDatabase(REMEMBER_DB_NAME);
    request.onsuccess = () => resolve();
    request.onerror = () => reject(fail(request));
    // Our own connections are closed after each step, so a block ends by itself.
  });
}

/** One step at a time: the adapter's calls never interleave. */
function serial(): <T>(step: () => Promise<T>) => Promise<T> {
  let chain: Promise<unknown> = Promise.resolve();
  return (step) => {
    const result = chain.then(step);
    chain = result.catch(() => undefined);
    return result;
  };
}

/** The page's facts the real adapter needs. */
export interface BrowserEnv {
  indexedDB: IDBFactory | undefined;
  isSecureContext: boolean;
  localMode: boolean;
  subtle: SubtleCrypto | undefined;
  locks: LockManager | undefined;
  storage?: StorageManager | undefined;
}

export function createRememberStore(env: BrowserEnv): RememberStore {
  const { indexedDB: factory, subtle, locks } = env;
  const queue = serial();
  let lock: Promise<"held" | "other_tab"> | null = null;
  const requireAll = (): { factory: IDBFactory; subtle: SubtleCrypto } => {
    if (!factory || !subtle) throw new Error("indexeddb");
    return { factory, subtle };
  };
  const openDatabase = async (): Promise<void> => {
    if (factory === undefined) throw new Error("indexeddb");
    (await openExisting(factory))?.close();
  };
  const withKey = async <T>(
    create: boolean,
    use: (db: IDBDatabase, key: CryptoKey, subtle: SubtleCrypto) => Promise<T>,
    missing: T,
  ): Promise<T> => {
    const { factory: f, subtle: s } = requireAll();
    const db = create ? await openOrCreate(f) : await openExisting(f);
    if (!db) return missing;
    try {
      return await use(db, await ensureKey(db, s), s);
    } finally {
      db.close();
    }
  };
  const remove = (): Promise<void> => queue(() => deleteDatabase(requireAll().factory));
  return {
    probe: () =>
      probeRememberStore({
        isSecureContext: env.isSecureContext,
        localMode: env.localMode,
        hasSubtle: subtle !== undefined,
        hasLocks: locks !== undefined,
        openDatabase,
      }),
    async exists() {
      if (factory === undefined) return false;
      // `databases()` creates nothing (Chromium 71+, Safari 14+, Firefox 126+); the aborted
      // upgrade is the fallback where it is missing.
      if (typeof factory.databases === "function") {
        return (await factory.databases()).some((info) => info.name === REMEMBER_DB_NAME);
      }
      const db = await openExisting(factory);
      db?.close();
      return db !== null;
    },
    acquire() {
      if (!locks) return Promise.resolve("other_tab");
      // The lock is held for the page's lifetime: the callback never settles. A timeout aborts the
      // request, which means another page holds it.
      lock ??= new Promise((resolve) => {
        locks
          .request(
            REMEMBER_LOCK,
            { mode: "exclusive", signal: AbortSignal.timeout(LOCK_WAIT_MS) },
            () => {
              resolve("held");
              return new Promise<never>(() => undefined);
            },
          )
          .catch(() => resolve("other_tab"));
      });
      return lock;
    },
    create: () => queue(() => withKey(true, () => Promise.resolve(), undefined)),
    load: () =>
      queue(async () => {
        const row = await withKey<{ sealed: unknown; key: CryptoKey; s: SubtleCrypto } | null>(
          false,
          async (db, key, s) => ({
            sealed: await promisify(
              db.transaction(PAIRING_STORE).objectStore(PAIRING_STORE).get(PAIRING_ID),
            ),
            key,
            s,
          }),
          null,
        );
        if (!row || row.sealed === undefined) return null;
        try {
          return await openRecord(row.s, row.key, row.sealed);
        } catch (error) {
          // Only a definite failure (bad tag, format) deletes the store (D16, D29, D30);
          // a transient one rethrows and keeps the data.
          if (!isDefiniteFailure(error)) throw error;
          await deleteDatabase(requireAll().factory);
          return null;
        }
      }),
    save: (record) =>
      queue(() =>
        withKey(
          true,
          async (db, key, s) => {
            const sealed = await sealRecord(s, key, PAIRING_ID, record);
            const tx = db.transaction(PAIRING_STORE, "readwrite");
            tx.objectStore(PAIRING_STORE).put(sealed);
            await finished(tx);
          },
          undefined,
        ),
      ),
    async requestPersistence() {
      try {
        return (await env.storage?.persist?.()) ?? false;
      } catch {
        return false;
      }
    },
    remove,
  };
}
