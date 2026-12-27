import { writable } from "svelte/store";

/**
 * The monitor's "More" action while the monitor is mounted: the status bar lives in the app shell,
 * and only the monitor offers "More" at its end.
 */
export const monitorMore = writable<(() => void) | null>(null);
