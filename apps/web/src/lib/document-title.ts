/** `document.title` for a screen: "<screen> · <app>". */
export function formatDocumentTitle(screenTitle: string, appTitle: string): string {
  return `${screenTitle} · ${appTitle}`;
}
