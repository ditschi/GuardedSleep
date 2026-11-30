import { fireEvent, screen } from "@testing-library/svelte";
import { describe, expect, it } from "vitest";
import type { Role, WakeLockState } from "../lib/contract";
import {
  connectedController,
  monitorReadyId,
  open,
  resetScreenAfterEach,
} from "../test/screen-fixtures";

resetScreenAfterEach();

/** The baby screen has its own notice; the parent's is the banner `browser_keep_open` of the stack. */
const warningId = (role: Role, state: "lost" | "unsupported"): string =>
  role === "baby" ? "wake_lock_warning" : `parent_banner_browser_keep_open_${state}`;
const retryId = (role: Role): string =>
  role === "baby" ? "wake_lock_retry" : "parent_banner_browser_keep_open_lost_action";

/** Opens the monitor of `role` while the wake lock is in `wakeLock`. */
function openWith(role: Role, wakeLock: WakeLockState) {
  const c = connectedController(role);
  c.pageGuard.update((g) => ({ ...g, wakeLock }));
  open(`/${role}`, c);
  return c;
}

describe.each(["baby", "parent"] as const)("keep-awake notice on the %s monitor", (role) => {
  it("is absent while the wake lock is held", async () => {
    openWith(role, "held");
    await screen.findByTestId(monitorReadyId(role));
    expect(screen.queryByTestId("wake_lock_warning")).toBeNull();
    expect(screen.queryByTestId("parent_banner_browser_keep_open_lost")).toBeNull();
  });

  it("warns when the lock is lost and takes it again on request", async () => {
    const c = openWith(role, "lost");
    const warning = await screen.findByTestId(warningId(role, "lost"));
    expect(warning).toHaveTextContent("no longer kept on");
    await fireEvent.click(screen.getByTestId(retryId(role)));
    expect(c.calls).toContainEqual(["retryKeepAwake"]);
  });

  it("says plainly when the browser cannot keep the screen on", async () => {
    openWith(role, "unsupported");
    const warning = await screen.findByTestId(warningId(role, "unsupported"));
    expect(warning).toHaveTextContent("can't keep the screen on");
    expect(screen.queryByTestId(retryId(role))).toBeNull();
  });
});

describe("baby monitor", () => {
  it("shows that the screen is kept on", async () => {
    openWith("baby", "held");
    expect(await screen.findByTestId("baby_wake_lock")).toHaveTextContent("Screen is kept on");
  });
});
