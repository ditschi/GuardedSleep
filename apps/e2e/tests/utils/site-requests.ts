import type { Page } from "@playwright/test";

/**
 * Loads `path` and returns every request that left the origin of `page`, plus `document.cookie`.
 * Requests to other origins are aborted, so a test never touches the network.
 */
export async function foreignRequests(
  page: Page,
  path: string,
  act?: () => Promise<void>,
): Promise<{ urls: string[]; cookie: string }> {
  const own = new URL(page.context().browser() ? (process.env.E2E_SITE_ORIGIN ?? "") : "").origin;
  const urls: string[] = [];
  await page.route("**/*", (route) => {
    const url = route.request().url();
    const origin = /^(data|blob|about):/.test(url) ? own : new URL(url).origin;
    if (origin !== own) {
      urls.push(url);
      return route.abort();
    }
    return route.fallback();
  });
  await page.goto(path);
  await page.waitForLoadState("networkidle");
  if (act) {
    await act();
    await page.waitForLoadState("networkidle");
  }
  const cookie = await page.evaluate(() => document.cookie);
  await page.unroute("**/*");
  return { urls, cookie };
}

/** Throws with the page and every foreign URL when the page talks to another origin or sets a cookie. */
export async function assertSelfContained(
  page: Page,
  path: string,
  act?: () => Promise<void>,
): Promise<void> {
  const { urls, cookie } = await foreignRequests(page, path, act);
  const problems = [
    ...urls.map((u) => `request to another origin: ${u}`),
    ...(cookie === "" ? [] : [`document.cookie is not empty: ${cookie}`]),
  ];
  if (problems.length > 0) throw new Error(`${path}: ${problems.join("; ")}`);
}
