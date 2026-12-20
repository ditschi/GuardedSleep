import { expect, test } from "@playwright/test";
import { withPairedDual } from "./utils/dual-test";

/**
 * The parent's one Listen (`one-quiet-rule` slice 2): one tap starts it, the core's time shows as
 * "Listening, N s" with "+1 min" and "Stop". Selected by test id, never by copy.
 */
// spec: audio-monitoring/one-tap-at-3-am
test("Listen: one tap shows the line, +1 min extends it, Stop ends it", async () => {
  await withPairedDual({}, async ({ parentPage: parent }) => {
    const listen = parent.getByTestId("parent_listen");
    await expect(listen).toBeEnabled();
    await listen.click();
    const line = parent.getByTestId("listen_line");
    await expect(line).toBeVisible();
    const secondsOf = async (): Promise<number> =>
      Number(((await line.textContent()) ?? "").match(/\d+/)?.[0] ?? "-1");
    expect(await secondsOf()).toBeLessThanOrEqual(62);
    await expect(parent.getByTestId("listen_stop_button")).toBeVisible();

    // spec: audio-monitoring/extending-listen
    await parent.getByTestId("listen_extend_button").click();
    await expect.poll(secondsOf).toBeGreaterThan(70);

    await parent.getByTestId("listen_stop_button").click();
    await expect(parent.getByTestId("listen_line")).toHaveCount(0);
    await expect(parent.getByTestId("parent_listen")).toBeVisible();
  });
});
