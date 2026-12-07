/**
 * Applies `fn` to every line outside fenced code blocks, passing the line index. A fence closes
 * only on a marker of the same character that is at least as long as the opening one, so a
 * four-backtick fence can hold three backticks.
 */
export function outsideFences(lines: string[], fn: (line: string, index: number) => void): void {
  let fence: string | null = null;
  lines.forEach((line, index) => {
    const marker = /^\s*(`{3,}|~{3,})/.exec(line)?.[1];
    if (marker) {
      if (fence === null) fence = marker;
      else if (marker[0] === fence[0] && marker.length >= fence.length) fence = null;
      return;
    }
    if (fence === null) fn(line, index);
  });
}
