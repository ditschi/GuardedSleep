import type { IceServer } from "@guardedsleep/core-wasm";
import type { TurnEntry } from "../contract/turn";

/** The core's entry as the browser takes it: the three fields, nothing added or dropped. */
export function toRtcIceServer(server: IceServer): RTCIceServer {
  const entry: RTCIceServer = { urls: [...server.urls] };
  if (server.username !== undefined) entry.username = server.username;
  if (server.credential !== undefined) entry.credential = server.credential;
  return entry;
}

/** The user-entered TURN entry as the browser takes it; the credentials stay in this array. */
export function userTurnServers(turn: TurnEntry | null): RTCIceServer[] {
  if (turn === null) return [];
  const entry: IceServer = { urls: [turn.url] };
  if (turn.username !== "") entry.username = turn.username;
  if (turn.password !== "") entry.credential = turn.password;
  return [toRtcIceServer(entry)];
}
