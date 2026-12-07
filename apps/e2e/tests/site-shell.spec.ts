import { expect, test, type Page } from "@playwright/test";
import { SITE_BASE } from "./utils/site";

const GITHUB = "https://github.com/ditschi/GuardedSleep";
const PAGES = [SITE_BASE, `${SITE_BASE}docs/`, `${SITE_BASE}faq/`, `${SITE_BASE}idea/vision/`];

async function expectGithubLast(page: Page): Promise<void> {
  const links = page.locator('[data-testid="site-nav"] a');
  const last = links.last();
  await expect(last).toHaveAttribute("href", GITHUB);
  await expect(last).toBeVisible();
  await expect(last).toHaveAccessibleName(/GitHub/);
}

test.describe("site shell", () => {
  test("visitor opens the project address", async ({ page }) => {
    // spec: project-website/visitor-opens-the-project-address
    const response = await page.goto(SITE_BASE);
    expect(response?.status()).toBe(200);
    await expect(page.locator("html")).toHaveAttribute("lang", "en");
    await expect(page.locator("h1")).toHaveCount(1);
    await expect(page.getByTestId("alpha-notice")).toBeVisible();
  });

  test("visitor lands on a rendered document", async ({ page }) => {
    // spec: project-website/visitor-lands-on-a-rendered-document
    for (const path of PAGES) {
      await page.goto(path);
      const notice = page.getByTestId("alpha-notice");
      await expect(notice, path).toBeVisible();
      await expect(notice, path).toContainText("Early alpha");
      // At the top of the page: nothing is above it in the viewport.
      const box = await notice.boundingBox();
      expect(box?.y ?? 99, path).toBeLessThanOrEqual(1);
    }
  });

  test("visitor on a narrow screen", async ({ page }) => {
    // spec: project-website/visitor-on-a-narrow-screen
    for (const size of [
      { width: 1440, height: 900 },
      { width: 390, height: 844 },
    ]) {
      await page.setViewportSize(size);
      for (const path of PAGES) {
        await page.goto(path);
        await expectGithubLast(page);
      }
    }
  });
});
