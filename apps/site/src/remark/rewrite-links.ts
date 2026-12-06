// Link handling for the rendered repository documents (design D3): links between the rendered
// documents go to their site subpages, other relative links go to GitHub, outbound links are marked.
import { posix } from "node:path";

export interface LinkContext {
  /** Repository path of the document being rendered, such as `docs/concept/vision.md`. */
  docPath: string;
  /** Site base path with both slashes, such as `/GuardedSleep/`. */
  base: string;
  /** Repository path of each rendered document to its slug under `idea/`. */
  slugs: Record<string, string>;
  repoUrl: string;
}

const LINK = /(\]\()([^)\s]+)(\))/g;

function rewriteOne(href: string, ctx: LinkContext): string {
  if (/^([a-z][a-z0-9+.-]*:|#|\/\/)/i.test(href)) return href;
  const hashAt = href.indexOf("#");
  const path = hashAt === -1 ? href : href.slice(0, hashAt);
  const anchor = hashAt === -1 ? "" : href.slice(hashAt);
  if (path === "") return href;
  const target = posix.normalize(posix.join(posix.dirname(ctx.docPath), path));
  const slug = ctx.slugs[target];
  if (slug) return `${ctx.base}idea/${slug}/${anchor}`;
  const isDirectory = path.endsWith("/") || !posix.basename(path).includes(".");
  const kind = isDirectory ? "tree" : "blob";
  const suffix = isDirectory && path.endsWith("/") && !target.endsWith("/") ? "/" : "";
  return `${ctx.repoUrl}/${kind}/main/${target}${suffix}${anchor}`;
}

export function rewriteLinks(markdown: string, ctx: LinkContext): string {
  let fenced = false;
  return markdown
    .split("\n")
    .map((line) => {
      if (/^\s*(```|~~~)/.test(line)) {
        fenced = !fenced;
        return line;
      }
      return fenced
        ? line
        : line.replace(
            LINK,
            (_m, open: string, href: string, close: string) =>
              `${open}${rewriteOne(href, ctx)}${close}`,
          );
    })
    .join("\n");
}

const EXTERNAL_ICON =
  '<svg class="ext" viewBox="0 0 16 16" aria-hidden="true" focusable="false"><path d="M9 2h5v5M14 2 7.5 8.5M12 9.5V13a1 1 0 0 1-1 1H3a1 1 0 0 1-1-1V5a1 1 0 0 1 1-1h3.5" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round"/></svg><span class="sr"> (external link)</span>';

/** Adds the external-link icon and the screen-reader hint to every link that leaves the site. */
export function markExternal(html: string): string {
  return html.replace(
    /(<a\s[^>]*href="https?:\/\/[^"]*"[^>]*>)([\s\S]*?)(<\/a>)/g,
    (_m, open: string, text: string, close: string) => `${open}${text}${EXTERNAL_ICON}${close}`,
  );
}
