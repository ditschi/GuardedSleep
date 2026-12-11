import { expect, test } from "@playwright/test";
import { assertSelfContained } from "./utils/site-requests";
import { SITE_BASE } from "./utils/site";

const PAGES = [
  SITE_BASE,
  `${SITE_BASE}docs/`,
  `${SITE_BASE}faq/`,
  `${SITE_BASE}privacy/`,
  `${SITE_BASE}idea/vision/`,
  `${SITE_BASE}de/`,
];

test.describe("no third-party requests", () => {
  for (const path of PAGES) {
    test(`visitor loads ${path}`, async ({ page }) => {
      // spec: project-website/visitor-loads-the-landing-page
      await assertSelfContained(page, path);
    });
  }

  test("visitor loads the search page", async ({ page }) => {
    // spec: project-website/visitor-loads-the-landing-page
    await assertSelfContained(page, `${SITE_BASE}docs/`, async () => {
      await page
        .getByRole("button", { name: /search/i })
        .first()
        .click();
      await page.getByRole("textbox", { name: "Search" }).fill("alpha");
      await expect(page.locator(".pagefind-ui__result").first()).toBeVisible();
    });
  });

  test("third-party embed added", async ({ page }) => {
    // spec: project-website/third-party-embed-added
    const path = `${SITE_BASE}embed-fixture/`;
    await page.route(`**${path}`, (route) =>
      route.fulfill({
        contentType: "text/html",
        body: '<!doctype html><title>x</title><img alt="" src="https://img.shields.io/badge/build-passing-green">',
      }),
    );
    const failure = assertSelfContained(page, path);
    await expect(failure).rejects.toThrow(path);
    await expect(failure).rejects.toThrow("https://img.shields.io/badge/build-passing-green");
  });
});
