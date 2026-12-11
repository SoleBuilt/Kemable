// /llms-full.txt: /llms.txt's summary with the text of every page in it, for an AI assistant that
// reads one file instead of following links: the answers, each engine, each comparison and the
// English docs (src/content/docs/en).
import type { APIRoute } from "astro";
import { getCollection } from "astro:content";
import { COMPARISONS } from "../compare";
import { DOC_PAGES, docPath } from "../docs";
import { ENGINE_PAGES } from "../engine-pages";
import { DOWNLOAD, REPOSITORY } from "../links";
import { ENGINES, FAQ, NAME, PLATFORM, SUMMARY } from "../seo";

export const GET: APIRoute = async ({ site }) => {
  const page = (path: string) => new URL(path, site).href;
  const docs = await getCollection("docs");
  const sections = [
    `# ${NAME}\n\n> ${SUMMARY}\n\n- Platform: ${PLATFORM}. macOS and Linux later.\n- Works with: ${ENGINES.join(", ")}.\n- License: open source under AGPL-3.0, free.\n- Download: ${DOWNLOAD}\n- Source: ${REPOSITORY}`,
    `## Questions and answers\n\n${FAQ.map(({ question, answer }) => `### ${question}\n\n${answer}`).join("\n\n")}`,
    `## Databases\n\n${ENGINE_PAGES.map(
      (engine) => `### ${engine.page.title}\n\n${engine.page.description}\n\n${engine.page.points.map((point) => `- ${point}`).join("\n")}\n\nPage: ${page(`/databases/${engine.slug}`)}`,
    ).join("\n\n")}`,
    `## Comparisons\n\n${COMPARISONS.map(
      (comparison) =>
        `### ${comparison.title}\n\n${comparison.about}\n\nChoose Kemable when:\n${comparison.kemable.map((line) => `- ${line}`).join("\n")}\n\nChoose ${comparison.name} when:\n${comparison.them.map((line) => `- ${line}`).join("\n")}\n\nPage: ${page(`/compare/${comparison.slug}`)}`,
    ).join("\n\n")}`,
    `## Docs\n\n${DOC_PAGES.map((doc) => {
      const entry = docs.find((item) => item.id === `en/${doc.slug}`);
      // A docs page's own headings are one level down here, under its title.
      const body = (entry?.body ?? "").trim().replace(/^(#{2,5}) /gm, "#$1 ");
      return `### ${doc.title.en}\n\n${entry?.data.description ?? ""}\n\nPage: ${page(docPath("en", doc.slug))}\n\n${body}`;
    }).join("\n\n")}`,
  ];
  return new Response(`${sections.join("\n\n")}\n`, { headers: { "Content-Type": "text/plain; charset=utf-8" } });
};
