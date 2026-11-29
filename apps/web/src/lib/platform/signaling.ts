/** One WebSocket to the relay. Text frames only; the core decides what the messages mean. */
export interface SignalingSocket {
  send(text: string): void;
  close(): void;
}

export interface SignalingListener {
  onOpen(): void;
  onMessage(text: string): void;
  onClose(): void;
}

/** Opens a connection to exactly `url`: the core names the address of every mailbox. */
export type SignalingFactory = (url: string, listener: SignalingListener) => SignalingSocket;

/** The subset of `WebSocket` the transport uses (a fake in tests). */
export interface WebSocketLike {
  readonly readyState: number;
  onopen: ((ev: unknown) => void) | null;
  onmessage: ((ev: { data: unknown }) => void) | null;
  onerror: ((ev: unknown) => void) | null;
  onclose: ((ev: unknown) => void) | null;
  send(data: string): void;
  close(): void;
}

export type WebSocketCtor = new (url: string) => WebSocketLike;

const OPEN = 1;

/**
 * One WebSocket to the address the core named in `open_mailbox`. When it cannot be opened the
 * listener gets `onClose` and the core schedules the next `open_mailbox` itself (backoff, failover
 * to another relay mailbox); the transport never retries or tries another address.
 */
class WebSocketSignaling implements SignalingSocket {
  private socket: WebSocketLike | null = null;
  private opened = false;
  private done = false;

  constructor(
    ctor: WebSocketCtor,
    url: string,
    private readonly listener: SignalingListener,
  ) {
    try {
      this.attach(new ctor(url));
    } catch {
      // A malformed or blocked URL (for example ws: from an https page) counts as unreachable.
      this.finish();
    }
  }

  send(text: string): void {
    if (!this.done && this.socket?.readyState === OPEN) this.socket.send(text);
  }

  close(): void {
    if (this.done) return;
    this.done = true;
    const ws = this.socket;
    this.socket = null;
    if (!ws) return;
    ws.onopen = ws.onmessage = ws.onerror = ws.onclose = null;
    ws.close();
  }

  private finish(): void {
    if (this.done) return;
    this.done = true;
    this.listener.onClose();
  }

  /** Whether `ws` is still the live socket of this transport. */
  private live(ws: WebSocketLike): boolean {
    return !this.done && this.socket === ws;
  }

  /** A text frame on the live socket after it opened. */
  private canDeliver(ws: WebSocketLike, data: unknown): data is string {
    return this.live(ws) && this.opened && typeof data === "string";
  }

  private attach(ws: WebSocketLike): void {
    this.socket = ws;
    ws.onopen = () => {
      if (!this.live(ws)) return;
      this.opened = true;
      this.listener.onOpen();
    };
    ws.onmessage = (ev) => {
      if (this.canDeliver(ws, ev.data)) this.listener.onMessage(ev.data);
    };
    ws.onerror = () => {
      // The close event follows; the failure is handled there.
    };
    ws.onclose = () => {
      if (this.live(ws)) this.finish();
    };
  }
}

export function createWebSocketSignaling(ctor: WebSocketCtor): SignalingFactory {
  return (url, listener) => new WebSocketSignaling(ctor, url, listener);
}
