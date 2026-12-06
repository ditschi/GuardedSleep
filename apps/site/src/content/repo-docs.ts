// Renders four repository documents as site subpages at build time (design D3). The site keeps no
// copy: every build reads the files again, and a missing file fails the build with its path.
import { existsSync, readFileSync } from "node:fs";
import { join } from "node:path";
import type { Loader } from "astro/loaders";
import { markExternal, rewriteLinks } from "../remark/rewrite-links";
import { stripStatus } from "../remark/strip-status";

export const REPO_URL = "https://github.com/ditschi/GuardedSleep";

export const REPO_DOCS = [
  { path: "README.md", slug: "readme" },
  { path: "docs/concept/why-guardedsleep.md", slug: "why-guardedsleep" },
  { path: "docs/concept/vision.md", slug: "vision" },
  { path: "docs/concept/personas.md", slug: "personas" },
] as const;

export interface RepoDoc {
  path: string;
  slug: string;
  title: string;
  body: string;
}

/** A wide table scrolls inside its own box instead of widening the page; the box is reachable by keyboard. */
export function wrapTables(html: string): string {
  return html.replace(
    /<table[\s\S]*?<\/table>/g,
    (table) => `<div class="table-scroll" tabindex="0">${table}</div>`,
  );
}

/** The first `# heading` becomes the page title and leaves the body, as in the mockup. */
function splitTitle(markdown: string, path: string): { title: string; body: string } {
  const lines = markdown.split("\n");
  const at = lines.findIndex((l) => /^#\s+\S/.test(l));
  if (at === -1) throw new Error(`Rendered document has no first heading: ${path}`);
  const title = (lines[at] ?? "").replace(/^#\s+/, "").trim();
  return { title, body: [...lines.slice(0, at), ...lines.slice(at + 1)].join("\n").trimStart() };
}

export function loadRepoDocs(root: string, base: string): RepoDoc[] {
  const slugs = Object.fromEntries(REPO_DOCS.map((d) => [d.path, d.slug]));
  return REPO_DOCS.map(({ path, slug }) => {
    const file = join(root, path);
    if (!existsSync(file)) {
      throw new Error(`Rendered document missing in the repository: ${path} (expected at ${file})`);
    }
    const { title, body } = splitTitle(readFileSync(file, "utf8"), path);
    const clean = rewriteLinks(stripStatus(body), {
      docPath: path,
      base,
      slugs,
      repoUrl: REPO_URL,
    });
    return { path, slug, title, body: clean };
  });
}

/** Content loader for the docs collection: adds the four documents under `idea/`. */
export function repoDocsLoader(root: string, base: string): Loader {
  return {
    name: "repo-docs",
    load: async ({ store, parseData, renderMarkdown, generateDigest }) => {
      for (const doc of loadRepoDocs(root, base)) {
        const id = `idea/${doc.slug}`;
        const data = await parseData({ id, data: { title: doc.title } });
        const rendered = await renderMarkdown(doc.body);
        store.set({
          id,
          data,
          body: doc.body,
          digest: generateDigest(doc.body),
          rendered: { ...rendered, html: wrapTables(markExternal(rendered.html)) },
        });
      }
    },
  };
}
