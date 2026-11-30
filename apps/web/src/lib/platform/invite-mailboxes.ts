import type { InviteMailbox } from "@guardedsleep/core-wasm";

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

/** Loopback, 10.0.0.0/8, 172.16.0.0/12 and 192.168.0.0/16, from the first two octets. */
function isPrivateIpv4(a: number, b: number): boolean {
  if (a === 127 || a === 10) return true;
  if (a === 172) return b >= 16 && b <= 31;
  return a === 192 && b === 168;
}

function isPrivateOrLoopbackLiteral(host: string): boolean {
  if (host === "localhost" || host === "[::1]") return true;
  const v4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/.exec(host);
  if (v4) {
    const [a = 0, b = 0] = v4.slice(1).map(Number);
    return isPrivateIpv4(a, b);
  }
  // IPv6 unique local addresses (fc00::/7).
  return /^\[f[cd][0-9a-f]{2}:/i.test(host);
}

/**
 * The signaling URLs of a received invite or mailbox update. They feed the ICE servers and the
 * stored pairing; the core opens the mailboxes itself (every URL is one relay mailbox).
 */
export function signalingUrlsOf(mailboxes: readonly InviteMailbox[]): string[] {
  return mailboxes.map((m) => m.url);
}
