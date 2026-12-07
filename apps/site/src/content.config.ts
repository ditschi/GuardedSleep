import { fileURLToPath } from "node:url";
import { docsLoader, i18nLoader } from "@astrojs/starlight/loaders";
import { docsSchema, i18nSchema } from "@astrojs/starlight/schema";
import { defineCollection } from "astro:content";
import type { Loader } from "astro/loaders";
import { repoDocsLoader } from "./content/repo-docs";

const REPO_ROOT = fileURLToPath(new URL("../../../", import.meta.url));
const BASE = "/GuardedSleep/";

// Starlight's own loader first (it drops entries it did not touch), then the repository documents.
const docs: Loader = {
  name: "site-docs",
  load: async (context) => {
    await docsLoader().load(context);
    await repoDocsLoader(REPO_ROOT, BASE).load(context);
  },
};

export const collections = {
  docs: defineCollection({ loader: docs, schema: docsSchema() }),
  i18n: defineCollection({ loader: i18nLoader(), schema: i18nSchema() }),
};
