/*
 * The Smart home actions of `AppController` (`alert-outputs`). They are Android-only: the web
 * client has no alert outputs, so its controllers answer them with a no-op and `SmartHomeUi.available`
 * stays false. The shapes mirror UiContract.kt.
 */
export type SmartHomeTarget = "webhook" | "mqtt";

export type SmartHomeRefusal =
  "invalid_address" | "not_reachable" | "internet_in_clear" | "loopback";

export type SmartHomeSaveResult =
  | { kind: "saved" }
  | { kind: "needs_warning"; host: string }
  | { kind: "refused"; reason: SmartHomeRefusal };

export type SmartHomeFailure =
  | "not_reachable"
  | "timeout"
  | "not_local_not_encrypted"
  | "certificate_error"
  | "certificate_untrusted"
  | "certificate_changed"
  | "rejected";

export interface SmartHomeTestOutcome {
  target: SmartHomeTarget;
  failure: SmartHomeFailure | null;
  fingerprint: string | null;
}

/** What the web answers to a save: nothing is stored, the output does not exist here. */
export const SMART_HOME_UNAVAILABLE: SmartHomeSaveResult = {
  kind: "refused",
  reason: "not_reachable",
};
