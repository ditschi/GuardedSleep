// Hides the repository's internal STATUS tags in the rendered documents (spec: status tags hidden).
// Works on the Markdown text, block by block, so a STATUS quote cannot swallow a neighbouring quote.
// (Astro 7's default Markdown processor has no remark API, so the transform runs before rendering.)

import { outsideFences } from "./fences";

const INLINE_STATUS = /`STATUS:\s*\**([A-Za-z][A-Za-z -]*?)\**`/g;

export function stripStatus(markdown: string): string {
  const lines = markdown.split("\n");
  const drop = new Set<number>();
  let inStatusQuote = false;
  outsideFences(lines, (line, index) => {
    const quoted = /^\s*>/.test(line);
    if (!quoted) {
      inStatusQuote = false;
      return;
    }
    // A quote starts a block when the previous line was not part of one; it is a STATUS quote when its first line says so.
    const startsBlock = index === 0 || !/^\s*>/.test(lines[index - 1] ?? "");
    if (startsBlock) inStatusQuote = /^\s*>\s*STATUS:/.test(line);
    if (inStatusQuote) drop.add(index);
  });
  const kept: string[] = [];
  let skipBlank = false;
  lines.forEach((line, index) => {
    if (drop.has(index)) {
      skipBlank = true;
      return;
    }
    // The blank line that separated the removed quote from its successor would double up.
    if (skipBlank && line.trim() === "") {
      skipBlank = false;
      return;
    }
    skipBlank = false;
    kept.push(line);
  });
  outsideFences(kept, (line, index) => {
    kept[index] = line.replace(INLINE_STATUS, (_m, word: string) => word.trim().toLowerCase());
  });
  return kept.join("\n");
}
