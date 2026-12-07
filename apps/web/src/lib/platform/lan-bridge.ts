import { onLoopbackOrigin } from "./lan-address";
import type { SignalingFactory, SignalingListener, SignalingSocket } from "./signaling";

/**
 * The browser parent's way to a LAN listener (`add-offline-lan`, loopback bridge): the page may not
 * open `ws://192.168.x.y` itself, so in local mode the mailbox socket goes to the local binary's
 * `/lan-bridge` and names the target in its first frame. After that the bridge relays every frame
 * untouched, so the core still sees its own mailbox address and runs admission end to end.
 */

export interface LanBridgeTarget {
  host: string;
  port: number;
}

const IPV4 = /^(\d{1,3})\.(\d{1,3})\.(\d{1,3})\.(\d{1,3})$/;
/** First group of a unique local address (`fc00::/7`) in the URL parser's normal form. */
const ULA_GROUP = /^\[f[cd][0-9a-f]{2}:/;

function privateIpv4(host: string): boolean {
  const m = IPV4.exec(host);
  if (!m) return false;
  const a = Number(m[1]);
  const b = Number(m[2]);
  return a === 10 || (a === 172 && b >= 16 && b <= 31) || (a === 192 && b === 168);
}

/**
 * The target of a mailbox address that must go through the bridge: a plain `ws://` URL whose host
 * is an RFC 1918 or unique local IP literal. Anything else (names, public or link-local addresses,
 * IPv4-mapped forms, `wss:`) is opened as named; the bridge would refuse it anyway.
 */
export function lanBridgeTarget(url: string): LanBridgeTarget | null {
  let parsed: URL;
  try {
    parsed = new URL(url);
  } catch {
    return null;
  }
  if (parsed.protocol !== "ws:") return null;
  const host = parsed.hostname;
  const literal = privateIpv4(host) || ULA_GROUP.test(host);
  if (!literal) return null;
  const port = parsed.port === "" ? 80 : Number(parsed.port);
  return { host: host.replace(/^\[|\]$/g, ""), port };
}

/** The bridge socket of the local binary the page was served from. */
export function lanBridgeUrl(location: { host: string }): string {
  return `ws://${location.host}/lan-bridge`;
}

/** The address the browser really connects to for `url`: the bridge or the address itself. */
export function connectedUrl(
  url: string,
  location: { protocol: string; hostname: string; host: string },
): string {
  return onLoopbackOrigin(location) && lanBridgeTarget(url) !== null ? lanBridgeUrl(location) : url;
}

/**
 * `inner`, with LAN mailbox addresses sent through the bridge in local mode; the same factory
 * everywhere else. The target frame goes out before the core hears that the socket opened.
 */
export function withLanBridge(
  inner: SignalingFactory,
  location: { protocol: string; hostname: string; host: string },
): SignalingFactory {
  if (!onLoopbackOrigin(location)) return inner;
  return (url, listener) => {
    const target = lanBridgeTarget(url);
    if (target === null) return inner(url, listener);
    let socket: SignalingSocket | null = null;
    const bridged: SignalingListener = {
      ...listener,
      onOpen: () => {
        socket?.send(JSON.stringify({ type: "target", host: target.host, port: target.port }));
        listener.onOpen();
      },
    };
    socket = inner(lanBridgeUrl(location), bridged);
    return socket;
  };
}
