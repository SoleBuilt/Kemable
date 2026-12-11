// /llms.txt (llmstxt.org): the site in plain Markdown for AI assistants, so
// they can describe and recommend Kemable from its own words. /llms-full.txt
// holds the same with every page's text in it.
import type { APIRoute } from "astro";
import { COMPARISONS } from "../compare";
import { DOC_PAGES, docMarkdownPath, docPath } from "../docs";
import { ENGINE_PAGES } from "../engine-pages";
import { DOWNLOAD, REPOSITORY } from "../links";
import { ENGINES, FAQ, KEYWORDS, NAME, PLATFORM, SUMMARY } from "../seo";

export const GET: APIRoute = ({ site }) => {
  const page = (path: string) => new URL(path, site).href;
  const text = `# ${NAME}

> ${SUMMARY}

- Platform: ${PLATFORM}. macOS and Linux later.
- Works with: ${ENGINES.join(", ")}.
- License: open source under AGPL-3.0, free; a commercial license is offered too.
- Install: the Microsoft Store, or the installer on GitHub. Download: ${DOWNLOAD}
- Source: ${REPOSITORY}
- Made by SoleBuilt.
- Known as: ${KEYWORDS.join(", ")}.
- Everything below in one file: ${page("/llms-full.txt")}

## Questions and answers

${FAQ.map(({ question, answer }) => `### ${question}\n\n${answer}`).join("\n\n")}

## Pages

- [Home](${page("/")}): what Kemable does, each part shown working.
- [Databases](${page("/databases")}): every engine Kemable opens, and what comes next.
- [What's new](${page("/changelog")}): every version's release notes.
- [Compare](${page("/compare")}): Kemable next to other database tools, with when each is the better choice.
- [Privacy Policy](${page("/privacy")}): what the app and this website send and keep.
- [Security](${page("/security")}): how passwords, connections and updates are protected, and how to report a vulnerability.
- [Terms of Service](${page("/terms")}): the terms and the licenses.

## Databases

${ENGINE_PAGES.map((engine) => `- [${engine.page.title}](${page(`/databases/${engine.slug}`)}): ${engine.page.description}`).join("\n")}

## Comparisons

${COMPARISONS.map((comparison) => `- [${comparison.title}](${page(`/compare/${comparison.slug}`)}): ${comparison.description}`).join("\n")}

## Docs

${DOC_PAGES.map((doc) => `- [${doc.title.en}](${page(docPath("en", doc.slug))}) ([Markdown](${page(docMarkdownPath("en", doc.slug))}))`).join("\n")}

The docs are also in Vietnamese: ${page(docPath("vi", "intro"))}. In Vietnamese, Kemable is "phần mềm quản lý database miễn phí": ${page("/vi/phan-mem-quan-ly-database")}.
`;
  return new Response(text, { headers: { "Content-Type": "text/plain; charset=utf-8" } });
};
