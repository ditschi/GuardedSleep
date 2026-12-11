/** How long the pairing code stays on the clipboard (it holds the PSK). */
export const CLIPBOARD_CLEAR_MS = 60_000;

/** The slice of the browser the helper needs; injectable for tests. */
export interface ClipboardEnv {
  writeText(text: string): Promise<void>;
  visible(): boolean;
}

/**
 * Copies a secret and, after {@link CLIPBOARD_CLEAR_MS}, overwrites it with an empty string. Best
 * effort: a page that is hidden by then cannot write (focus is required), and every error is
 * swallowed. The copy itself may reject; the caller decides what to show.
 */
export async function copySecret(
  text: string,
  env: ClipboardEnv = {
    writeText: (v) => navigator.clipboard.writeText(v),
    visible: () => document.visibilityState === "visible",
  },
): Promise<void> {
  await env.writeText(text);
  setTimeout(() => {
    if (!env.visible()) return;
    env.writeText("").catch(() => {});
  }, CLIPBOARD_CLEAR_MS);
}
