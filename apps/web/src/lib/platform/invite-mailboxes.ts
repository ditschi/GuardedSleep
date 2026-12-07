import type { InviteMailbox } from "@guardedsleep/core-wasm";

import { isPrivateLanHost } from "./lan-address";

/**
 * The configured signaling URLs as invite mailboxes. Every configured address speaks the relay
 * protocol: `wss://` is an own relay (`r:`), `ws://` can only be a LAN address (`l:`, the core
 * accepts RFC 1918 and ULA literals and, in dev builds, loopback). Other schemes are skipped, so
 * the core reports an empty invite as not valid.
 */
export function mailboxesForUrls(urls: readonly string[]): InviteMailbox[] {
  const out: InviteMailbox[] = [];
  for (const url of urls) {
    if (url.startsWith("wss://")) out.push({ kind: "relay", url });
    else {
      const lan = lanMailboxOf(url);
      if (lan !== null) out.push(lan);
    }
  }
  return out;
}

/**
 * A `ws://` URL with a private or loopback literal host as an `l:host:port` mailbox: the path is
 * dropped (a LAN mailbox is `ip:port`; the server accepts the upgrade on any path) and a missing
 * port is 80. Any other `ws://` URL is not a LAN address and is skipped.
 */
function lanMailboxOf(url: string): InviteMailbox | null {
  if (!url.startsWith("ws://")) return null;
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return null;
  }
  if (!isPrivateOrLoopbackLiteral(parsed.hostname)) return null;
  const port = parsed.port === "" ? "80" : parsed.port;
  return { kind: "lan", url: `ws://${parsed.hostname}:${port}` };
}

/** The shared LAN rule, plus loopback for dev builds (the core accepts it there only). */
function isPrivateOrLoopbackLiteral(host: string): boolean {
  return (
    isPrivateLanHost(host) ||
    host === "localhost" ||
    host === "[::1]" ||
    /^127\.\d+\.\d+\.\d+$/.test(host)
  );
}

/**
 * The signaling URLs of a received invite or mailbox update. They feed the ICE servers and the
 * stored pairing; the core opens the mailboxes itself (every URL is one relay mailbox).
 */
export function signalingUrlsOf(mailboxes: readonly InviteMailbox[]): string[] {
  return mailboxes.map((m) => m.url);
}
