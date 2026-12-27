import { expect, test } from "@playwright/test";
import { withPairedDual } from "./utils/dual-test";
import { expectNoAxeViolations, pauseThenEnd, waitForBarKind } from "./utils/web";

/**
 * Monitoring screens of apps/web (task 6.1): baby status, mic level and keep-awake advice; parent
 * ambient bar, headline, sound strip, notices, Listen, pause, test alert and Stop inside More.
 */
test("monitoring screens with fake media: content, a11y, listen, stop", async () => {
  await withPairedDual({}, async ({ babyPage: baby, parentPage: parent }) => {
    // ---- baby device
    await expect(baby.getByTestId("baby_monitoring_line")).toBeVisible();
    await expect(baby.getByTestId("baby_mic_level")).toBeVisible();
    await expect(baby.getByTestId("baby_silence")).toBeVisible();
    await expect(baby.getByTestId("baby_keep_awake")).toBeVisible();
    await expect(baby.getByTestId("baby_stop")).toBeVisible();
    await expect(baby.locator("html")).toHaveAttribute("data-theme", "dim");
    await expectNoAxeViolations(baby);

    // ---- parent device
    await expect(parent.getByTestId("parent_headline")).toContainText(/All quiet|Monitoring/);
    await expect(parent.getByTestId("parent_meter")).toBeVisible();
    // The green parent bar: the state is an attribute and words, one symbol, no colour needed.
    // spec: connection-status/normal-night
    await waitForBarKind(parent, "connected");
    await expect(parent.getByTestId("parent_bar")).toContainText("Connected");
    await expect(parent.getByTestId("parent_bar").locator(".gs-glyph").first()).toBeVisible();
    // The plain note, or its warning variant when the browser gives no screen wake lock.
    await expect(parent.locator('[data-kind="browser_keep_open"]')).toBeVisible();
    await expect(parent.getByTestId("parent_overflow")).toBeVisible();
    await expect(parent.getByTestId("parent_stop")).toBeVisible();
    // The browser baby device reports its silence as unknown and cannot be silenced.
    await expect(parent.getByTestId("parent_silence_state")).toContainText(
      "turn it on at the baby device",
      { timeout: 30_000 },
    );
    await expect(parent.getByTestId("parent_banner_silence_action")).toHaveCount(0);
    // The alarm caveat holds in every state; a browser baby device reports no next alarm clock.
    // spec: audio-monitoring/caveat-in-every-state
    await expect(parent.getByTestId("parent_silence_caveat")).toContainText(
      "Alarm clocks and emergency alerts on it can still ring.",
    );
    await expect(parent.getByTestId("parent_silence_next_alarm")).toHaveCount(0);
    // The settings gear is the first tool and stays reachable.
    await expect(parent.getByTestId("settings_gear")).toBeVisible();

    // Listen is at least 72 px tall and 48 px wide targets everywhere.
    const listen = parent.getByTestId("parent_listen");
    await expect(listen).toBeEnabled();
    const box = await listen.boundingBox();
    expect(box?.height ?? 0).toBeGreaterThanOrEqual(72);
    for (const id of ["alert_pause_button", "settings_gear", "parent_overflow"]) {
      const target = await parent.getByTestId(id).boundingBox();
      expect(target?.height ?? 0, id).toBeGreaterThanOrEqual(48);
      expect(target?.width ?? 0, id).toBeGreaterThanOrEqual(48);
    }
    await expectNoAxeViolations(parent);

    // Listening (keyboard): one activation starts it, "Stop" ends it (the line is in 46-web-listen-line).
    await listen.focus();
    await parent.keyboard.press("Enter");
    await expect(parent.getByTestId("listen_line")).toBeVisible();
    await parent.getByTestId("listen_stop_button").click();
    await expect(parent.getByTestId("parent_listen")).toBeVisible();

    // One tap starts Quiet (no Undo), then the chip ends it again. The three controls keep their
    // bounds while it runs.
    // spec: ui-appearance/calm-monitor-dock
    const dock = () =>
      Promise.all(
        ["parent_listen", "parent_talk", "alert_pause_button"].map((id) =>
          parent.getByTestId(id).boundingBox(),
        ),
      );
    const calm = await dock();
    await pauseThenEnd(parent, async () => {
      expect(await dock()).toEqual(calm);
      await expect(parent.getByTestId("parent_pause_snackbar")).toHaveCount(0);
      await expectNoAxeViolations(parent);
    });

    // Stop is on the monitor and asks first.
    await parent.getByTestId("parent_stop").click();
    await parent.getByTestId("dialog_stop_confirm").click();
    await expect(parent.getByTestId("role_title")).toBeVisible();

    // The baby device learns that the parent stopped.
    await expect(baby.getByTestId("baby_status")).toHaveAttribute("data-state", "peer_stopped", {
      timeout: 30_000,
    });
    await baby.getByTestId("baby_stop").click();
    await baby.getByTestId("dialog_stop_confirm").click();
    await expect(baby.getByTestId("role_title")).toBeVisible();
    await waitForBarKind(parent, /./, 1).catch(() => undefined);
  });
});
