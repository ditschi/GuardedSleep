import { fetchLanAddress, isLanAddress, onLoopbackOrigin, type LanAddress } from "./lan-address";
import { isLocalMode } from "./local-mode";

/** The part of `EventSource` this module uses, so tests inject a fake. */
export interface CandidateStream {
  onmessage: ((event: MessageEvent<unknown>) => void) | null;
  close(): void;
}

export type CandidateStreamFactory = (url: string) => CandidateStream;

/** Where the local server streams the LAN listeners that mDNS found (`add-offline-lan` 3.6). */
export const LAN_CANDIDATES_PATH = "/lan/candidates";

/** One event's data, or null when it is not `{"host":"<ip>","port":<n>}`. */
export function parseCandidate(data: unknown): LanAddress | null {
  if (typeof data !== "string") return null;
  try {
    const value: unknown = JSON.parse(data);
    return isLanAddress(value) ? { host: value.host, port: value.port } : null;
  } catch {
    return null;
  }
}

/**
 * Opens the discovery stream of the local server (local mode, PC parent; the caller decides that)
 * and calls `onCandidate` for each well-formed event. The path is relative, so it goes to the
 * loopback origin the page came from. Returns the function that closes the stream. The server
 * filters and caps what it sends, and the core decides which candidate to try.
 */
export function openLanCandidates(
  open: CandidateStreamFactory,
  onCandidate: (address: LanAddress) => void,
): () => void {
  const stream = open(LAN_CANDIDATES_PATH);
  stream.onmessage = (event) => {
    const address = parseCandidate(event.data);
    if (address) onCandidate(address);
  };
  return () => {
    stream.onmessage = null;
    stream.close();
  };
}

/**
 * The controller's LAN dependencies for this page: only on a loopback origin (local PC mode) the
 * page asks the local server for its own address and for discovered listeners.
 */
export function localLanDeps(
  location: { protocol: string; hostname: string },
  allowDevLoopback: boolean,
): {
  /** The page is the local PC binary's UI (not the dev server or the E2E build). */
  localMode: boolean;
  lanAddress?: () => Promise<LanAddress | null>;
  lanCandidates?: (onCandidate: (address: LanAddress) => void) => () => void;
} {
  const localMode = isLocalMode(location, allowDevLoopback);
  if (!onLoopbackOrigin(location)) return { localMode };
  return {
    localMode,
    lanAddress: () => fetchLanAddress(fetch),
    lanCandidates: (onCandidate) => openLanCandidates((url) => new EventSource(url), onCandidate),
  };
}
