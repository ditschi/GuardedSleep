// Shared by the landing component and the drift guard, so both see the same translatable units.
const TEXT_NODE = />([^<>]+)</g;
// Attributes that carry visible-to-assistive-tech copy.
const ATTRIBUTE = /\b(aria-label|alt|title|data-l)="([^"]*)"/g;

export const normalise = (text: string): string => text.replace(/\s+/g, " ").trim();

/** Every text node and attribute value of a fragment, normalised and deduplicated. */
export function landingKeys(fragment: string): string[] {
  const keys = new Set<string>();
  for (const match of fragment.matchAll(TEXT_NODE)) keys.add(normalise(match[1] ?? ""));
  for (const match of fragment.matchAll(ATTRIBUTE)) keys.add(normalise(match[2] ?? ""));
  keys.delete("");
  return [...keys];
}

/** Replaces text nodes and attributes found in the table; a missing key stays English. */
export function translateFragment(fragment: string, table: Record<string, string>): string {
  return fragment
    .replace(TEXT_NODE, (whole: string, text: string) => {
      const hit = table[normalise(text)];
      if (hit === undefined) return whole;
      const lead = /^\s*/.exec(text)?.[0] ?? "";
      const tail = /\s*$/.exec(text)?.[0] ?? "";
      return `>${lead}${hit}${tail}<`;
    })
    .replace(ATTRIBUTE, (whole: string, name: string, value: string) => {
      const hit = table[normalise(value)];
      return hit === undefined ? whole : `${name}="${hit}"`;
    });
}
