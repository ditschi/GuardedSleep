import { writable } from "svelte/store";

/**
 * Settings › Alerts asks the parent monitor to open the test alert sheet: the sheet and the
 * question that follows it live on the monitor, which consumes the request when it opens. Page
 * memory only, like Android's one-shot `openProbe`.
 */
export const testAlertRequested = writable(false);
