// The site's Markdown: the docs, in src/content/docs/<lang>/<slug>.md (src/docs.ts lists them), and
// each version's notes, read from the repository's docs/releases, where the release workflow and the
// app's update notice read them too (docs/releases/README.md).
import { defineCollection } from "astro:content";
import { glob } from "astro/loaders";
import { z } from "astro/zod";

const docs = defineCollection({
  loader: glob({ pattern: "**/*.md", base: "./src/content/docs" }),
  schema: z.object({ description: z.string() }),
});

const releases = defineCollection({
  // The id is the version as written (0.1.0), not a slug of it, which would drop the dots.
  loader: glob({ pattern: "[0-9]*.md", base: "../docs/releases", generateId: ({ entry }) => entry.replace(/\.md$/, "") }),
  schema: z.object({ critical: z.boolean().optional() }),
});

export const collections = { docs, releases };
