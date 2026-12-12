import type { IceServer } from "@guardedsleep/core-wasm";
import type { SettingsState } from "../contract/models";
import type { TurnEntry } from "../contract/turn";
import { toRtcIceServer } from "./ice-servers";
import type { MicrophonePermission } from "./talk-audio";

// Small pure helpers of `WebController`, kept apart so that file stays a controller.

/** The browser has not allowed the microphone; "unknown" decides at the start as before. */
export function micBlocked(state: MicrophonePermission): boolean {
  return state === "prompt" || state === "denied";
}

/** True when any of the named settings differs between two states. */
export function settingChanged(
  before: SettingsState,
  after: SettingsState,
  ...keys: (keyof SettingsState)[]
): boolean {
  return keys.some((key) => before[key] !== after[key]);
}

/** The failure key of a microphone that could not be opened: refused by the user, or missing. */
export function micFailureKey(error: DOMException | null): string {
  const refused = error?.name === "NotAllowedError" || error?.name === "SecurityError";
  return refused ? "mic_denied" : "mic_unavailable";
}

/** Today as a local epoch day (days since 1970-01-01 on the wall clock, as Android's LocalDate). */
export function localEpochDay(): number {
  const now = new Date();
  return Math.floor(Date.UTC(now.getFullYear(), now.getMonth(), now.getDate()) / 86_400_000);
}

/** The user-entered TURN entry as the browser takes it; the credentials stay in this array. */
export function userTurnServers(turn: TurnEntry | null): RTCIceServer[] {
  if (turn === null) return [];
  const entry: IceServer = { urls: [turn.url] };
  if (turn.username !== "") entry.username = turn.username;
  if (turn.password !== "") entry.credential = turn.password;
  return [toRtcIceServer(entry)];
}
