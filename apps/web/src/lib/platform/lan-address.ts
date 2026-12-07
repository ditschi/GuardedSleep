/** The PC baby's own LAN listener address, as the local server reports it (`GET /lan`). */
export interface LanAddress {
  host: string;
  port: number;
}

const IPV4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/;
/** First group of a unique local address (`fc00::/7`) in the URL parser's normal form. */
const ULA_GROUP = /^\[f[cd][0-9a-f]{2}:/i;

/**
 * Whether a URL hostname is an RFC 1918 IPv4 or a unique local IPv6 literal, the only hosts a
 * LAN mailbox may name. Loopback, link-local, CGNAT, public addresses, IPv4-mapped forms and
 * names are not (the server's `lan_address::is_private` is the same rule).
 */
export function isPrivateLanHost(host: string): boolean {
  const m = IPV4.exec(host);
  if (m) {
    const a = Number(m[1]);
    const b = Number(m[2]);
    return a === 10 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168);
  }
  return ULA_GROUP.test(host);
}

/** `host:port` for a human; an IPv6 literal gets its brackets. */
export function formatLanAddress(address: LanAddress): string {
  const host = address.host.includes(":") ? `[${address.host}]` : address.host;
  return `${host}:${address.port}`;
}

export function isLanAddress(value: unknown): value is LanAddress {
  if (typeof value !== "object" || value === null) return false;
  const { host, port } = value as Record<string, unknown>;
  return (
    typeof host === "string" &&
    host !== "" &&
    typeof port === "number" &&
    Number.isInteger(port) &&
    port > 0 &&
    port <= 65_535
  );
}

/**
 * Asks the local server for the one private address of this PC (local mode only; the caller
 * decides that). The path is relative, so the request goes to the loopback origin the page was
 * served from and never to another host. Null when there is none (404), the server is not a local
 * binary (any other answer) or the request fails: the invite then simply has no LAN address.
 */
export async function fetchLanAddress(fetchFn: typeof fetch): Promise<LanAddress | null> {
  try {
    const res = await fetchFn("/lan", { cache: "no-store" });
    if (!res.ok) return null;
    const body: unknown = await res.json();
    return isLanAddress(body) ? { host: body.host, port: body.port } : null;
  } catch {
    return null;
  }
}

/**
 * Whether the page was served by a local binary on loopback, the only place `GET /lan` exists.
 * The loopback origin is the signal (the server sends no other); a plain dev server that answers
 * `/lan` with its index page is read as "no address".
 */
export function onLoopbackOrigin(location: { protocol: string; hostname: string }): boolean {
  return (
    location.protocol === "http:" &&
    ["localhost", "127.0.0.1", "[::1]"].includes(location.hostname.toLowerCase())
  );
}
