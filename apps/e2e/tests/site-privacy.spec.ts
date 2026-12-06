import { expect, test } from "@playwright/test";
import { assertSelfContained } from "./utils/site-requests";

const PAGES = [
  "/GuardedSleep/",
  "/GuardedSleep/docs/",
  "/GuardedSleep/faq/",
  "/GuardedSleep/idea/vision/",
  "/GuardedSleep/de/",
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
    await assertSelfContained(page, "/GuardedSleep/docs/", async () => {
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
    const path = "/GuardedSleep/embed-fixture/";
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
