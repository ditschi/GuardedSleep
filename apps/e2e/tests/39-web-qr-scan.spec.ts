import { expect, test } from "@playwright/test";
import jsQR from "jsqr";
import { join } from "node:path";
import { fixturesDir, launchDualContexts } from "./utils/dual-context";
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
    const png = await qr.screenshot();
    const decoded = await dual.babyPage.evaluate(async (b64) => {
      const img = new Image();
      img.src = `data:image/png;base64,${b64}`;
      await img.decode();
      const canvas = document.createElement("canvas");
      canvas.width = img.width;
      canvas.height = img.height;
      const ctx = canvas.getContext("2d");
      if (!ctx) return null;
      ctx.drawImage(img, 0, 0);
      const data = ctx.getImageData(0, 0, img.width, img.height);
      return { width: img.width, height: img.height, pixels: Array.from(data.data) };
    }, png.toString("base64"));
    expect(decoded).not.toBeNull();
    if (!decoded) return;
    const text = jsQR(new Uint8ClampedArray(decoded.pixels), decoded.width, decoded.height)?.data;
    expect(text).toBe(code);
  } finally {
    await dual.dispose();
  }
});
