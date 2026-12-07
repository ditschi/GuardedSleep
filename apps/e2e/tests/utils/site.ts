// Shared by the site specs: the Pages base path and the download targets, read from the site's
// own data module so a changed URL cannot leave a spec behind (the override test keeps its literal).
export { APK_URL, REPO_FINGERPRINT, REPO_LINK, REPO_URL } from "../../../site/src/data/downloads";

/** Base path of the project site on GitHub Pages, with both slashes. */
export const SITE_BASE = "/GuardedSleep/";
