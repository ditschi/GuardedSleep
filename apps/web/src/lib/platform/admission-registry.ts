import { LEASE_RENEW_MS, startLease } from "./admission-lease";
import type { Cancel, Timers } from "./clock";
import { encodeBase64Url } from "./encoding";

/**
 * Local PC mode: hands the admission key of the pairing the baby runs to the local binary
 * (`PUT /admission/<handle>`, offline-lan "Local PC mode"). The binary opens its LAN port on the
 * first key and drops a key 30 s after the last renewal, so a page that dies takes its key with it.
 * Only the derived key goes over loopback, never the PSK; the handle is a random label, not
 * derived from anything secret. Keys and handles are kept in memory only and are never logged.
 */
export interface AdmissionRegistry {
  /** Registers the key of this pairing and keeps it alive; the same pairing again changes nothing. */
  use(pskB64Url: string): void;
  /** Withdraws the key (`DELETE`) and stops renewing; a no-op without a key. */
  release(): void;
}

export interface AdmissionRegistryDeps {
  /** The page's own `fetch`: same-origin, so the per-run page token cookie travels with it. */
  fetchFn: typeof fetch;
  /** The core's derivation (`deriveAdmissionKey`): the page holds no key schedule of its own. */
  deriveKey: (pskB64Url: string) => string;
  randomBytes: (length: number) => Uint8Array;
  timers: Timers;
}

/** 16 random bytes: 22 base64url characters, the form the server accepts as a handle. */
const HANDLE_BYTES = 16;

interface Entry {
  handle: string;
  key: string;
  cancelLease: Cancel;
}

export function createAdmissionRegistry(deps: AdmissionRegistryDeps): AdmissionRegistry {
  let current: Entry | null = null;
  // Requests go out one after the other, so a DELETE can never overtake its PUT.
  let queue: Promise<unknown> = Promise.resolve();
  const send = (handle: string, init: RequestInit): Promise<void> => {
    const next = queue.then(() => deps.fetchFn(`/admission/${handle}`, init));
    queue = next.catch(() => undefined);
    return next.then(() => undefined);
  };
  const put = (handle: string, key: string): Promise<void> =>
    send(handle, { method: "PUT", body: key });

  const release = (): void => {
    const entry = current;
    if (!entry) return;
    current = null;
    entry.cancelLease();
    // `keepalive` lets the request finish while the page unloads; a failure is the server's lease
    // timeout to deal with.
    send(entry.handle, { method: "DELETE", keepalive: true }).catch(() => undefined);
  };

  return {
    use(pskB64Url) {
      let key: string;
      try {
        key = deps.deriveKey(pskB64Url);
      } catch {
        return;
      }
      if (current?.key === key) return;
      release();
      const handle = encodeBase64Url(deps.randomBytes(HANDLE_BYTES));
      const cancelLease = startLease(() => put(handle, key), LEASE_RENEW_MS, deps.timers);
      current = { handle, key, cancelLease };
      put(handle, key).catch(() => undefined);
    },
    release,
  };
}
