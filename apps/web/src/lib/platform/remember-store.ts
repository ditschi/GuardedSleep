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
  /** Gives the lock up now (the page is going away), so the next page does not see "other tab". */
  release(): void;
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
  const lacksSupport = !env.hasSubtle || !env.hasLocks;
  const notAllowedHere = !env.isSecureContext || env.localMode;
  if (lacksSupport || notAllowedHere) return "unavailable";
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
    // Another tab's open connection blocks the delete; settle instead of waiting for it. The
    // delete still runs once that connection closes, and the next start finds the store gone.
    request.onblocked = () => reject(new Error("indexeddb"));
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

/** Whether a remembered database exists on this device; creates nothing. */
async function databaseExists(factory: IDBFactory | undefined): Promise<boolean> {
  if (factory === undefined) return false;
  // `databases()` creates nothing (Chromium 71+, Safari 14+, Firefox 126+); the aborted
  // upgrade is the fallback where it is missing.
  if (typeof factory.databases === "function") {
    return (await factory.databases()).some((info) => info.name === REMEMBER_DB_NAME);
  }
  const db = await openExisting(factory);
  db?.close();
  return db !== null;
}

/** The page's lock request: what it came to, and a way to let go of it. */
interface LockHold {
  outcome: Promise<"held" | "other_tab">;
  release: () => void;
}

/**
 * Takes the lock until `release`: the callback holds it open. A timeout aborts the request, which
 * means another page holds it.
 */
function takeLock(locks: LockManager | undefined): LockHold {
  if (!locks) return { outcome: Promise.resolve("other_tab"), release: () => undefined };
  let release = (): void => undefined;
  let released = false;
  const outcome = new Promise<"held" | "other_tab">((resolve) => {
    locks
      .request(
        REMEMBER_LOCK,
        { mode: "exclusive", signal: AbortSignal.timeout(LOCK_WAIT_MS) },
        () => {
          resolve("held");
          return new Promise<void>((done) => {
            release = done;
            if (released) done();
          });
        },
      )
      .catch(() => resolve("other_tab"));
  });
  return {
    outcome,
    release: () => {
      released = true;
      release();
    },
  };
}

type KeyedUse<T> = (db: IDBDatabase, key: CryptoKey, subtle: SubtleCrypto) => Promise<T>;

/** Opens the database (creating it when asked), hands over its key, and always closes it again. */
function keyedAccess(env: BrowserEnv) {
  const requireAll = (): { factory: IDBFactory; subtle: SubtleCrypto } => {
    if (!env.indexedDB || !env.subtle) throw new Error("indexeddb");
    return { factory: env.indexedDB, subtle: env.subtle };
  };
  const withKey = async <T>(create: boolean, use: KeyedUse<T>, missing: T): Promise<T> => {
    const { factory, subtle } = requireAll();
    const db = create ? await openOrCreate(factory) : await openExisting(factory);
    if (!db) return missing;
    try {
      return await use(db, await ensureKey(db, subtle), subtle);
    } finally {
      db.close();
    }
  };
  return { requireAll, withKey };
}

const readSealed = (db: IDBDatabase): Promise<unknown> =>
  promisify(db.transaction(PAIRING_STORE).objectStore(PAIRING_STORE).get(PAIRING_ID));

async function writeSealed(db: IDBDatabase, sealed: unknown): Promise<void> {
  const tx = db.transaction(PAIRING_STORE, "readwrite");
  tx.objectStore(PAIRING_STORE).put(sealed);
  await finished(tx);
}

export function createRememberStore(env: BrowserEnv): RememberStore {
  const queue = serial();
  const { requireAll, withKey } = keyedAccess(env);
  let lock: LockHold | null = null;
  // Probe and existence check run in the same queue as create/load/save/remove: a probe open on a
  // missing database creates it for a moment, which must not overlap create() or `databases()`.
  const openDatabase = (): Promise<void> =>
    queue(async () => {
      if (env.indexedDB === undefined) throw new Error("indexeddb");
      (await openExisting(env.indexedDB))?.close();
    });
  /** The record, or null when none; opening runs inside the key's scope. */
  const loadRecord = (): Promise<RememberedRecord | null> =>
    withKey<RememberedRecord | null>(
      false,
      async (db, key, subtle) => {
        const sealed = await readSealed(db);
        return sealed === undefined ? null : await openRecord(subtle, key, sealed);
      },
      null,
    );
  return {
    probe: () =>
      probeRememberStore({
        isSecureContext: env.isSecureContext,
        localMode: env.localMode,
        hasSubtle: env.subtle !== undefined,
        hasLocks: env.locks !== undefined,
        openDatabase,
      }),
    exists: () => queue(() => databaseExists(env.indexedDB)),
    acquire: () => (lock ??= takeLock(env.locks)).outcome,
    release() {
      lock?.release();
      lock = null;
    },
    create: () => queue(() => withKey(true, () => Promise.resolve(), undefined)),
    load: () =>
      queue(async () => {
        try {
          return await loadRecord();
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
          async (db, key, subtle) =>
            writeSealed(db, await sealRecord(subtle, key, PAIRING_ID, record)),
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
    remove: () => queue(() => deleteDatabase(requireAll().factory)),
  };
}
