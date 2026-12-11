// The docs' pages, Markdown in src/content/docs/<lang>/<slug>.md (src/docs.ts lists them).
import { defineCollection } from "astro:content";
import { glob } from "astro/loaders";
import { z } from "astro/zod";

const docs = defineCollection({
  loader: glob({ pattern: "**/*.md", base: "./src/content/docs" }),
  schema: z.object({ description: z.string() }),
});

export const collections = { docs };
