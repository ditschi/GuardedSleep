import type { Role } from "../contract";
import type { LinkDriver } from "./link-driver";
import type { ElapsedMs } from "../time";

/** Pairing material of this page. In memory only: never storage, URLs, logs or the DOM. */
export interface StoredPairing {
  pskB64Url: string;
  /** The pairing's mailbox set (invite, then mailbox updates): the only source for the core. */
  urls: string[];
  pairedBefore: boolean;
  /** The pinned parent secret (64 hex characters): memory only, like the PSK. */
  parentSecret: string | null;
  /** Parent: the end of the first-pairing window (Unix seconds) while the baby has not acknowledged. */
  pinUntilS: number | null;
}

export interface PendingPairing {
  pskB64Url: string;
  urls: string[];
  startedAt: number;
  expiresAtElapsedMs: ElapsedMs | null;
  unreachableShown: boolean;
  /** The parent secret of a stored pairing (a pending first pairing has none yet). */
  parentSecret: string | null;
  /**
   * What the core reported before the first verification saved the pairing (the events can come
   * before or after the `connected` status).
   */
  pinnedSecret: string | null;
  receivedUrls: string[] | null;
  /**
   * The first-pairing window (Unix seconds): the expiry of the invite, then the last
   * `window_until_s` of `parent_pinned`. Null once the baby acknowledged the secret.
   */
  pinUntilS: number | null;
  /** Joining device: the check code from the scan on; null until the core reports it. */
  checkCode: string | null;
}

/** The fields a pairing run starts with; the rest of `PendingPairing` starts empty. */
export type PendingStart = Pick<
  PendingPairing,
  "pskB64Url" | "urls" | "startedAt" | "expiresAtElapsedMs" | "parentSecret" | "pinUntilS"
>;

export function newPendingPairing(start: PendingStart): PendingPairing {
  return {
    ...start,
    unreachableShown: false,
    pinnedSecret: null,
    receivedUrls: null,
    checkCode: null,
  };
}

export interface Run {
  id: number;
  role: Role;
  pending: PendingPairing | null;
  monitoring: boolean;
  driver: LinkDriver | null;
  /** Parent: "OK, stop here too" was tapped; the run ends when the core says `stopped`. */
  ackStopPending?: boolean;
}

/** What a new run starts from. */
export interface RunStart {
  role: Role;
  pending: PendingPairing;
  pairedBefore: boolean;
  /** True when the run is a monitoring run (a stored pairing), not a pairing step. */
  monitoring: boolean;
}
