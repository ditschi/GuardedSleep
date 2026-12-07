import { createTimers, type Cancel, type Timers } from "./clock";

/** The server drops a key after 30 s without renewal (offline-lan, "Page lease"); renew well inside it. */
export const LEASE_RENEW_MS = 10_000;

/**
 * Keeps the admission keys of this page alive on the loopback API: `renew` is the idempotent
 * `PUT /admission/<handle>` of each registered key. A failed renewal is not retried early: the
 * next tick tries again, and if the page is gone the server drops the keys by itself. The returned
 * function stops the lease, for example before an explicit `DELETE`.
 */
export function startLease(
  renew: () => Promise<void>,
  intervalMs: number = LEASE_RENEW_MS,
  timers: Timers = createTimers(),
): Cancel {
  return timers.every(() => {
    renew().catch(() => {
      // The loopback server may be restarting; the next tick renews again.
    });
  }, intervalMs);
}
