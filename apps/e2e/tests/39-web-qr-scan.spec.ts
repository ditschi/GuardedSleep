import { expect, test } from "@playwright/test";
import { join } from "node:path";
import { fixturesDir, launchDualContexts } from "./utils/dual-context";
import { decodeQr } from "./utils/qr";
import { CLIPBOARD_PERMISSIONS, showCode } from "./utils/web";

/**
 * Guard test for task 6.2 of `alpha-connection-model`: the QR code on the baby pair screen, as
 * rendered at the default (inverted, at most 50 % brightness), decodes to exactly the code that
 * "Copy code" puts on the clipboard. It screenshots the element, so what a parent's camera sees
 * is what is tested. The QR exists today, so this is expected to pass from the start.
 */
const silence = join(fixturesDir, "silence-30s.wav");

test("the default QR code decodes to the copied code", async () => {
  test.setTimeout(90_000);
  const dual = await launchDualContexts({
    babyFakeWav: silence,
    permissions: CLIPBOARD_PERMISSIONS,
  });
  try {
    const code = await showCode(dual.babyPage);
    const qr = dual.babyPage.getByTestId("baby_pair_qr");
    await expect(qr).not.toHaveAttribute("data-bright", /.*/);
    const text = await decodeQr(qr);
    expect(text).toBe(code);
  } finally {
    await dual.dispose();
  }
});
