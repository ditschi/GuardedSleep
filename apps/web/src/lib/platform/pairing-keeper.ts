import type { InviteMailbox, LinkStatus } from "@guardedsleep/core-wasm";
import type { Writable } from "svelte/store";
import { makePairingState, type AppState, type PairingError, type PairingState } from "../contract";
import { signalingUrlsOf } from "./invite-mailboxes";
import { PAIRING_UNREACHABLE_AFTER_MS } from "./policy";
import type { PendingPairing, Run, StoredPairing } from "./run-state";
import type { ElapsedMs } from "../time";

/** What the keeper needs from the controller that owns it. */
export interface PairingKeeperHost {
  readonly pairingStore: Writable<PairingState | null>;
  setApp(patch: Partial<AppState>): void;
  /** Ends a run that never left the pairing step. */
  endPendingRun(run: Run): void;
}

/** The invite is dead: the baby's code has expired. */
function inviteExpired(r: Run, pending: PendingPairing, now: ElapsedMs): boolean {
  const expiry = pending.expiresAtElapsedMs;
  return r.role === "baby" && expiry !== null && now >= expiry;
}

/** The parent has waited long enough without a verified link to say "server not reachable". */
function unreachableDue(r: Run, pending: PendingPairing, now: ElapsedMs): boolean {
  return (
    r.role === "parent" &&
    !pending.unreachableShown &&
    now - pending.startedAt >= PAIRING_UNREACHABLE_AFTER_MS
  );
}

/**
 * The pairing of this page, in memory only: what a run reports while it pairs (pinned secret,
 * mailbox updates, status, timers) and the record that results. Decisions stay in the core; this
 * keeps what the core reported and tells the screens how the pairing went.
 */
export class PairingKeeper {
  /** The kept pairing; null before the first verification and after "forget". */
  stored: StoredPairing | null = null;

  constructor(private readonly host: PairingKeeperHost) {}

  forget(): void {
    this.stored = null;
  }

  onStatus(r: Run, status: LinkStatus): void {
    const pending = r.pending;
    if (!pending) return;
    // The baby counts the pairing as complete only when it pinned the parent (`parent_pinned`),
    // not when the link connects: an unpinned baby has no parent.
    if (status.state === "connected") {
      if (r.role === "parent") this.complete(r, pending);
    } else if (status.state === "failed_needs_user") {
      const error: PairingError =
        status.key === "pairing_key_mismatch" ? "key_mismatch" : "unreachable";
      this.host.pairingStore.set(makePairingState("failed", { error }));
      this.host.endPendingRun(r);
    }
  }

  /**
   * `parent_pinned`: the secret (and the first-pairing window) next to the PSK, in memory. Before
   * the first verification saved the pairing they wait in the run; the baby completes its pairing
   * here, at the pin.
   */
  keepParentSecret(r: Run, secret: string, untilS: number | null): void {
    if (r.pending) {
      r.pending.pinnedSecret = secret;
      r.pending.pinUntilS = untilS;
      if (r.role === "baby") this.complete(r, r.pending);
    } else if (this.stored) {
      this.stored = { ...this.stored, parentSecret: secret, pinUntilS: untilS };
    }
  }

  /** The baby's current mailbox set replaces the stored one. */
  keepMailboxes(r: Run, mailboxes: InviteMailbox[]): void {
    const urls = signalingUrlsOf(mailboxes);
    if (urls.length === 0) return;
    if (r.pending) {
      r.pending.receivedUrls = urls;
    } else if (this.stored) {
      this.stored = { ...this.stored, urls };
    }
  }

  /** Joining device: the check code the core derived, shown while waiting for the inviter. */
  showCheckCode(r: Run, code: string): void {
    const pending = r.pending;
    if (!pending || r.role !== "parent") return;
    pending.checkCode = code;
    this.publishConnecting(pending);
  }

  /** Joining device: the baby unit did not accept; nothing of this pairing is kept. */
  inviteDeclined(r: Run): void {
    if (!r.pending || r.role !== "parent") return;
    this.host.pairingStore.set(makePairingState("failed", { error: "not_accepted" }));
    this.host.endPendingRun(r);
  }

  private publishConnecting(pending: PendingPairing): void {
    const error = pending.unreachableShown ? "unreachable" : null;
    this.host.pairingStore.set(
      makePairingState("connecting", { error, checkCode: pending.checkCode }),
    );
  }

  checkTimers(r: Run, now: ElapsedMs): void {
    const pending = r.pending;
    if (!pending) return;
    if (inviteExpired(r, pending, now)) {
      // The code is dead: close the room so nobody can still use it.
      this.host.pairingStore.set(makePairingState("expired"));
      this.host.endPendingRun(r);
    } else if (unreachableDue(r, pending, now)) {
      pending.unreachableShown = true;
      this.publishConnecting(pending);
    }
  }

  /** The pairing is kept (in memory) and the pairing link becomes the monitoring run. */
  private complete(r: Run, pending: PendingPairing): void {
    this.stored = {
      pskB64Url: pending.pskB64Url,
      urls: pending.receivedUrls ?? pending.urls,
      pairedBefore: true,
      parentSecret: pending.pinnedSecret,
      pinUntilS: pending.pinUntilS,
    };
    r.pending = null;
    r.monitoring = true;
    // The pairing link becomes the monitoring run; the other device never sees a gap.
    this.host.setApp({ paired: true, monitoring: true });
    // Last, so a UI that reacts to "paired" already sees a consistent monitoring state.
    this.host.pairingStore.set(makePairingState("paired"));
  }
}
