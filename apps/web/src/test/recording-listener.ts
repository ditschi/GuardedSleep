/* A signaling listener that logs what it sees. Test-only. */
import type { SignalingListener } from "../lib/platform/signaling";

export function recordingListener() {
  const log: string[] = [];
  const l: SignalingListener = {
    onOpen: () => log.push("open"),
    onMessage: (t) => log.push(`msg:${t}`),
    onClose: () => log.push("close"),
  };
  return { log, l };
}
