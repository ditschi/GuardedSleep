/**
 * Which mailbox addresses this page may use. The pairing record is the only source of the set
 * (invite and mailbox updates); this module only decides what the page lets through:
 *
 * addresses outside the deployment CSP `connect-src` are ignored (version skew, design section 5:
 * the browser would block them anyway, so the client does not even try and does not tell the host).
 * The off switch ("Only same Wi-Fi or my own server") is the core's, not this module's.
 */

/** The `connect-src` source list of a policy text; empty when it has none. */
export function connectSources(csp: string): string[] {
  for (const directive of csp.split(";")) {
    const [name, ...sources] = directive.trim().split(/\s+/);
    if (name === "connect-src") return sources;
  }
  return [];
}

/** The page's own origin, as far as `'self'` and the dev wildcards need it. */
export interface PageOrigin {
  protocol: string;
  hostname: string;
  port: string;
}

const WS_SOURCE = /^(wss?:)\/\/([A-Za-z0-9.-]+|\[[0-9A-Fa-f:.]+\])(?::(\d{1,5}|\*))?$/;

/** The address to check: a parsed `ws(s)` URL, or null for anything else. */
function parseWebSocketUrl(url: string): URL | null {
  try {
    const target = new URL(url);
    return target.protocol === "ws:" || target.protocol === "wss:" ? target : null;
  } catch {
    return null;
  }
}

/** The explicit port of an origin, or the default one of its scheme. */
function portOf(origin: { port: string; protocol: string }): string {
  if (origin.port !== "") return origin.port;
  return origin.protocol === "wss:" || origin.protocol === "https:" ? "443" : "80";
}

/** `'self'`: the page's own host and port, with `ws(s)` standing for `http(s)`. */
function matchesSelf(page: PageOrigin, target: URL): boolean {
  const sameScheme =
    (page.protocol === "https:" && target.protocol === "wss:") ||
    (page.protocol === "http:" && target.protocol === "ws:");
  return sameScheme && target.hostname === page.hostname && portOf(target) === portOf(page);
}

/** A `ws(s)://host[:port|:*]` source; anything else never matches. */
function matchesHostSource(source: string, target: URL): boolean {
  const m = WS_SOURCE.exec(source);
  if (!m) return false;
  const [, scheme, host, port] = m;
  if (scheme !== target.protocol || host !== target.hostname) return false;
  return port === "*" || portOf({ port: port ?? "", protocol: scheme }) === portOf(target);
}

/**
 * Whether `url` matches one of the `connect-src` sources: `'self'` (the page's host and port, with
 * `ws(s)` standing for `http(s)`), `ws(s)://host[:port|:*]` entries. A scheme-less or wildcard-host
 * source is not used by this project and never matches here.
 */
export function cspAllows(sources: readonly string[], page: PageOrigin, url: string): boolean {
  const target = parseWebSocketUrl(url);
  if (target === null) return false;
  return sources.some((source) =>
    source === "'self'" ? matchesSelf(page, target) : matchesHostSource(source, target),
  );
}

/** The `connect-src` of the policy the page was served with (its `<meta>` fallback), or null. */
export function deploymentConnectSources(doc: {
  querySelector(selector: string): { getAttribute(name: string): string | null } | null;
}): string[] | null {
  const meta = doc.querySelector('meta[http-equiv="Content-Security-Policy"]');
  const content = meta?.getAttribute("content");
  return content ? connectSources(content) : null;
}

/**
 * Where a new pairing's invite points (baby only) when the project server is not offered:
 * `/signaling` on the server that serves the page (`--serve-web`, the web image, a reverse proxy),
 * or the dev server's companion on 8787. Never a third party.
 */
export function defaultMailboxUrls(
  location: { protocol: string; hostname: string; host: string },
  dev: boolean,
): string[] {
  if (dev) return [`ws://${location.hostname}:8787`];
  // `/signaling` matches the one-domain reverse-proxy layout (docker/public-server/README.md);
  // the server and the bundled nginx image accept the upgrade on any path.
  return [`${location.protocol === "https:" ? "wss" : "ws"}://${location.host}/signaling`];
}
