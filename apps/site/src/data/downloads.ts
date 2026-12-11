// The one place that names download targets (spec: download-url-changed-in-one-place). Every page,
// button, QR code and docs link reads from here; add-android-release task 1.8 edits this file only.

const DEV_APK_URL =
  "https://github.com/ditschi/GuardedSleep/releases/download/android-dev/guardedsleep-dev.apk";

/** The APK every download button points at. `GS_SITE_APK_URL` overrides it for a build (tests, release). */
export const APK_URL: string = process.env.GS_SITE_APK_URL || DEV_APK_URL;

/** True while the buttons still point at the dev build, which is then marked as the tester option. */
export const IS_DEV_CHANNEL: boolean = APK_URL === DEV_APK_URL;

export const REPO_URL = "https://ditschi.github.io/GuardedSleep/fdroid/dev/repo";

/** SHA-256 of the dev repository signing certificate; it is how the app store client trusts the repository. */
export const REPO_FINGERPRINT = "B923BF7A8ABEFF37A1A797BE22ECD38124FC511F1026CF869BA38D64072720AE";

/** `fdroidrepos://` deep link: the repository address without its scheme, plus the fingerprint. */
export const REPO_LINK = `fdroidrepos://${REPO_URL.replace(/^https:\/\//, "")}?fingerprint=${REPO_FINGERPRINT}`;

/**
 * The Google Group opt-in link of the Play closed test (add-android-release task 4.2 creates it). While
 * it is unset, no page shows a closed-test entry; `GS_SITE_CLOSED_TEST_URL` sets it for a build.
 */
export const CLOSED_TEST_URL: string | undefined = process.env.GS_SITE_CLOSED_TEST_URL || undefined;
