import { execFileSync } from "node:child_process";
import { readdirSync, readFileSync, rmSync, statSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { join } from "node:path";
import { expect, test, type Page } from "@playwright/test";
import jsQR from "jsqr";

const APK =
  "https://github.com/ditschi/GuardedSleep/releases/download/android-dev/guardedsleep-dev.apk";
const REPO = "https://ditschi.github.io/GuardedSleep/fdroid/dev/repo";
const FINGERPRINT = "B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE";
const LINK = `fdroidrepos://ditschi.github.io/GuardedSleep/fdroid/dev/repo?fingerprint=${FINGERPRINT}`;

async function openFdroid(page: Page): Promise<void> {
  await page.goto("/GuardedSleep/");
  await page.getByTestId("fdroid-section").locator("summary").click();
}

/** Decodes the QR code by screenshotting the rendered element, so the SVG as shown is what is tested. */
async function decodeQr(page: Page): Promise<string | null> {
  const png = await page.getByTestId("fdroid-qr").screenshot();
  const decoded = await page.evaluate(async (b64) => {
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

function htmlFiles(dir: string): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return htmlFiles(path);
    return path.endsWith(".html") ? [path] : [];
  });
}

test.describe("try it today", () => {
  test("tester downloads from the hero", async ({ page }) => {
    // spec: project-website/tester-downloads-from-the-hero
    await page.goto("/GuardedSleep/");
    await expect(page.getByTestId("hero-download")).toHaveAttribute("href", APK);
    await expect(page.getByTestId("try-download")).toHaveAttribute("href", APK);
  });

  test("tester reads the download caption", async ({ page }) => {
    // spec: project-website/tester-reads-the-download-caption
    await page.goto("/GuardedSleep/");
    const caption = page.getByTestId("download-caption");
    await expect(caption).toContainText(/unreviewed/i);
    await expect(caption).toContainText("main");
    await expect(caption).toContainText("arm64");
    await expect(caption).toContainText("org.guardedsleep.app.dev");
  });

  test("tester opens the F-Droid section", async ({ page }) => {
    // spec: project-website/tester-opens-the-f-droid-section
    await page.goto("/GuardedSleep/");
    const section = page.getByTestId("fdroid-section");
    await expect(section).not.toHaveAttribute("open", "");
    await section.locator("summary").click();
    await expect(page.getByTestId("fdroid-url")).toHaveText(REPO);
    await expect(page.getByTestId("fdroid-fingerprint")).toHaveText(FINGERPRINT);
    await expect(page.getByTestId("fdroid-link")).toHaveAttribute("href", LINK);
    await expect(page.getByTestId("fdroid-qr")).toBeVisible();
  });

  test("qr code matches the repository link", async ({ page }) => {
    // spec: project-website/qr-code-matches-the-repository-link
    await openFdroid(page);
    expect(await decodeQr(page)).toBe(LINK);
  });

  test("visitor reads the install steps", async ({ page }) => {
    // spec: project-website/visitor-reads-the-install-steps
    for (const path of ["/GuardedSleep/", "/GuardedSleep/docs/install/", "/GuardedSleep/faq/"]) {
      await page.goto(path);
      const text = await page.locator("main").innerText();
      expect(text, path).toMatch(/two devices/i);
      expect(text, path).toMatch(/baby device/i);
      expect(text, path).toMatch(/parent device/i);
      expect(text, path).not.toMatch(/install(ed|ing)? (it )?twice/i);
    }
  });

  test("first release published", async ({ page }) => {
    // spec: project-website/first-release-published
    // The dev build URL may only appear inside the element marked as the tester option.
    for (const path of ["/GuardedSleep/", "/GuardedSleep/docs/install/", "/GuardedSleep/faq/"]) {
      await page.goto(path);
      const links = page.locator('a[href*="releases/download/android-dev"]');
      const total = await links.count();
      const inTester = await page
        .locator('[data-testid="tester-option"] a[href*="releases/download/android-dev"]')
        .count();
      if (!path.endsWith("/faq/")) expect(total, path).toBeGreaterThan(0);
      expect(inTester, path).toBe(total);
    }
  });

  test("download url changed in one place", async () => {
    // spec: project-website/download-url-changed-in-one-place
    test.setTimeout(240_000);
    const override = "https://example.invalid/release.apk";
    // Inside apps/site: Astro renames across its cache directory, which fails across devices (/tmp).
    const out = fileURLToPath(new URL("../../site/dist-override/", import.meta.url));
    rmSync(out, { recursive: true, force: true });
    execFileSync(
      "pnpm",
      ["--filter", "@guardedsleep/site", "exec", "astro", "build", "--outDir", out],
      { env: { ...process.env, GS_SITE_APK_URL: override }, stdio: "pipe" },
    );
    const files = htmlFiles(out).map((f) => ({ f, html: readFileSync(f, "utf8") }));
    rmSync(out, { recursive: true, force: true });
    const withOverride = files.filter(({ html }) => html.includes(override));
    // landing pages (4 languages) and the docs install page carry the download button
    expect(withOverride.length).toBeGreaterThanOrEqual(2);
    const downloadTargets = files.flatMap(({ f, html }) =>
      [
        ...html.matchAll(
          /data-testid="(?:hero-download|try-download|docs-download)"[^>]*href="([^"]+)"/g,
        ),
      ].map((m) => ({ f, url: m[1] })),
    );
    expect(downloadTargets.length).toBeGreaterThan(0);
    for (const t of downloadTargets) expect(t.url, t.f).toBe(override);
    for (const { f, html } of files) {
      expect(html, f).not.toContain("releases/download/android-dev");
    }
  });
});
