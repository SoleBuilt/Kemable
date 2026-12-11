// The site's pages for search engines. The pages are listed here by hand, the docs from their table of
// contents (src/docs.ts): a sitemap package would be a dependency for one file.
import type { APIRoute } from "astro";
import { DOC_PAGES, docPath, LANGS } from "../docs";

const PAGES = [
  "/",
  "/databases",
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
