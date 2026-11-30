/** A fake WebSocket for the platform tests. Test-only. */
import type { WebSocketLike } from "../lib/platform/signaling";

/** The three events the server side of the fake raises. */
type SocketEvent = "open" | "message" | "close";

export class FakeWebSocket implements WebSocketLike {
  static instances: FakeWebSocket[] = [];
  readyState = 0;
  onopen: ((ev: unknown) => void) | null = null;
  onmessage: ((ev: { data: unknown }) => void) | null = null;
  onerror: ((ev: unknown) => void) | null = null;
  onclose: ((ev: unknown) => void) | null = null;
  readonly sent: string[] = [];
  closed = false;

  constructor(readonly url: string) {
    FakeWebSocket.instances.push(this);
  }

  send(data: string): void {
    this.sent.push(data);
  }

  close(): void {
    this.closed = true;
    this.readyState = 3;
  }

  /** Hands an event to the page's handler, as the browser would. */
  private raise(event: SocketEvent, payload: unknown): void {
    if (event === "open") this.onopen?.(payload);
    else if (event === "message") this.onmessage?.(payload as { data: unknown });
    else this.onclose?.(payload);
  }

  // Server side of the fake.
  open(): void {
    this.readyState = 1;
    this.raise("open", {});
  }

  receive(text: string): void {
    this.raise("message", { data: text });
  }

  drop(): void {
    this.readyState = 3;
    this.raise("close", {});
  }
}
