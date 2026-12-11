// Each docs page as Markdown, /docs/<lang>/<slug>.md (the introduction is intro.md): what AI
// assistants read best. The page's own HTML names it in a <link rel="alternate">, and /llms.txt lists
// the English ones.
import type { APIRoute } from "astro";
import { getCollection, type CollectionEntry } from "astro:content";
import { DOC_PAGES, LANGS } from "../../../docs";

export async function getStaticPaths() {
  const entries = await getCollection("docs");
  return LANGS.flatMap((lang) =>
    DOC_PAGES.map((page) => ({
      params: { lang, slug: page.slug },
      props: { title: page.title[lang], entry: entries.find((item) => item.id === `${lang}/${page.slug}`) },
    })),
  );
}

export const GET: APIRoute = ({ props }) => {
  const { title, entry } = props as { title: string; entry?: CollectionEntry<"docs"> };
  const text = `# ${title}\n\n> ${entry?.data.description ?? ""}\n\n${entry?.body?.trim() ?? ""}\n`;
  return new Response(text, { headers: { "Content-Type": "text/markdown; charset=utf-8" } });
};
