import type { Locator } from "@playwright/test";
import jsQR from "jsqr";

/** Decodes the QR code by screenshotting the rendered element, so the code as shown is what is tested. */
export async function decodeQr(qr: Locator): Promise<string | null> {
  const png = await qr.screenshot();
  const decoded = await qr.page().evaluate(async (b64) => {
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
  if (!decoded) return null;
  return jsQR(new Uint8ClampedArray(decoded.pixels), decoded.width, decoded.height)?.data ?? null;
}
