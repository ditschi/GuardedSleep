/**
 * The browser store behind "Remember this browser" (`remember-this-browser`, web-client): the
 * probe that decides whether the switch can work here, and the existence check that tells whether
 * a remembered pairing is on this device. Neither may create the database (design D13), because
 * with the switch off no IndexedDB database may exist at all.
 */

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

/** The port `WebController` takes; the adapter below is the only implementation. */
export interface RememberStore {
  probe(): Promise<RememberAvailability>;
  /** Whether a remembered pairing exists on this device. */
  exists(): Promise<boolean>;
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

/**
 * Opens the database only if it exists. A missing one fires `upgradeneeded`, whose transaction is
 * aborted, so no database remains. Resolves to whether it existed.
 */
function openIfExists(factory: IDBFactory): Promise<boolean> {
  return new Promise((resolve, reject) => {
    const request = factory.open(REMEMBER_DB_NAME);
    let missing = false;
    request.onupgradeneeded = () => {
      missing = true;
      request.transaction?.abort();
    };
    request.onsuccess = () => {
      request.result.close();
      resolve(!missing);
    };
    request.onerror = (event) => {
      if (missing) {
        // The abort we caused: expected, not an error.
        event.preventDefault();
        resolve(false);
      } else {
        reject(request.error ?? new Error("indexeddb"));
      }
    };
    request.onblocked = () => reject(new Error("indexeddb"));
  });
}

/** The page's facts the real adapter needs. */
export interface BrowserEnv {
  indexedDB: IDBFactory | undefined;
  isSecureContext: boolean;
  localMode: boolean;
  subtle: SubtleCrypto | undefined;
  locks: LockManager | undefined;
}

export function createRememberStore(env: BrowserEnv): RememberStore {
  const factory = env.indexedDB;
  const openDatabase = async (): Promise<void> => {
    if (factory === undefined) throw new Error("indexeddb");
    await openIfExists(factory);
  };
  return {
    probe: () =>
      probeRememberStore({
        isSecureContext: env.isSecureContext,
        localMode: env.localMode,
        hasSubtle: env.subtle !== undefined,
        hasLocks: env.locks !== undefined,
        openDatabase,
      }),
    async exists() {
      if (factory === undefined) return false;
      // `databases()` creates nothing (Chromium 71+, Safari 14+, Firefox 126+); the aborted
      // upgrade is the fallback where it is missing.
      if (typeof factory.databases === "function") {
        return (await factory.databases()).some((info) => info.name === REMEMBER_DB_NAME);
      }
      return openIfExists(factory);
    },
  };
}
