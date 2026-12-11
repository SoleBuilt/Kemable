// The site's pages for search engines. The pages are listed here by hand; the docs, the engines and
// the comparisons from their lists (src/docs.ts, src/engines.ts, src/compare.ts): a sitemap package
// would be a dependency for one file.
import type { APIRoute } from "astro";
import { COMPARISONS } from "../compare";
import { DOC_PAGES, docPath, LANGS } from "../docs";
import { ENGINES } from "../engines";

const PAGES = [
  "/",
  "/databases",
  ...ENGINES.map((engine) => `/databases/${engine.slug}`),
  "/compare",
  ...COMPARISONS.map((comparison) => `/compare/${comparison.slug}`),
  "/changelog",
  "/vi/phan-mem-quan-ly-database",
  "/security",
  "/privacy",
  "/terms",
  ...LANGS.flatMap((lang) => DOC_PAGES.map((doc) => docPath(lang, doc.slug))),
];

export const GET: APIRoute = ({ site }) => {
  const urls = PAGES.map((path) => `  <url><loc>${new URL(path, site).href}</loc></url>`).join("\n");
  return new Response(
    `<?xml version="1.0" encoding="UTF-8"?>\n<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">\n${urls}\n</urlset>\n`,
    { headers: { "Content-Type": "application/xml; charset=utf-8" } },
  );
};
