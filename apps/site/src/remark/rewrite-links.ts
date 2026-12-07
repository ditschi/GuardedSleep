// Link handling for the rendered repository documents (design D3): links between the rendered
// documents go to their site subpages, other relative links go to GitHub, outbound links are marked.
import { posix } from "node:path";
import { outsideFences } from "./fences";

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

const ABSOLUTE_OR_ANCHOR = /^([a-z][a-z0-9+.-]*:|#|\/\/)/i;
const PATH_AND_ANCHOR = /^([^#]*)(#.*)?$/s;

/** A relative link as written (`path`), resolved against the document (`target`), with its `#anchor`. */
interface RelativeLink {
  path: string;
  target: string;
  anchor: string;
}

/** A link to a directory (no file extension in its last segment) goes to GitHub's tree view. */
function githubLink({ path, target, anchor }: RelativeLink, ctx: LinkContext): string {
  const directory = path.endsWith("/") || !posix.basename(path).includes(".");
  const needsSlash = directory && path.endsWith("/") && !target.endsWith("/");
  const slash = needsSlash ? "/" : "";
  return `${ctx.repoUrl}/${directory ? "tree" : "blob"}/main/${target}${slash}${anchor}`;
}

function rewriteOne(href: string, ctx: LinkContext): string {
  if (ABSOLUTE_OR_ANCHOR.test(href)) return href;
  const [, path = "", anchor = ""] = PATH_AND_ANCHOR.exec(href) ?? [];
  if (path === "") return href;
  const target = posix.normalize(posix.join(posix.dirname(ctx.docPath), path));
  const slug = ctx.slugs[target];
  return slug ? `${ctx.base}idea/${slug}/${anchor}` : githubLink({ path, target, anchor }, ctx);
}

export function rewriteLinks(markdown: string, ctx: LinkContext): string {
  const lines = markdown.split("\n");
  outsideFences(lines, (line, index) => {
    lines[index] = line.replace(
      LINK,
      (_m, open: string, href: string, close: string) => `${open}${rewriteOne(href, ctx)}${close}`,
    );
  });
  return lines.join("\n");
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
