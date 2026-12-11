// The docs' table of contents, one source for both languages: the left menu, Previous and Next, the sitemap
// and llms.txt. Each page is src/content/docs/<lang>/<slug>.md; `intro` is served at /docs/<lang>, the rest
// at /docs/<lang>/<slug>. A new page is added here and written in both languages: the build fails without one.

export type Lang = "en" | "vi";
export const LANGS: Lang[] = ["en", "vi"];

export interface DocPage {
  slug: string;
  title: Record<Lang, string>;
}

export interface DocGroup {
  title: Record<Lang, string>;
  pages: DocPage[];
}

export const DOCS: DocGroup[] = [
  {
    title: { en: "Getting started", vi: "Bắt đầu" },
    pages: [
      { slug: "intro", title: { en: "Introduction", vi: "Giới thiệu" } },
      { slug: "install", title: { en: "Install and update", vi: "Cài đặt và cập nhật" } },
      { slug: "connect", title: { en: "Connect to a database", vi: "Kết nối tới database" } },
    ],
  },
  {
    title: { en: "Working with data", vi: "Làm việc với dữ liệu" },
    pages: [
      { slug: "queries", title: { en: "Run queries", vi: "Chạy truy vấn" } },
      { slug: "results", title: { en: "Results, sort and filter", vi: "Kết quả, sắp xếp và lọc" } },
      { slug: "editing", title: { en: "Edit rows", vi: "Sửa dữ liệu" } },
      { slug: "objects", title: { en: "The object tree", vi: "Cây đối tượng" } },
      { slug: "live", title: { en: "Live tabs", vi: "Tab Live" } },
    ],
  },
  {
    title: { en: "Engines and network", vi: "Engine và mạng" },
    pages: [
      { slug: "engines", title: { en: "Notes for each engine", vi: "Ghi chú theo engine" } },
      { slug: "network", title: { en: "SSH tunnels and proxies", vi: "SSH tunnel và proxy" } },
    ],
  },
  {
    title: { en: "Reference", vi: "Tra cứu" },
    pages: [
      { slug: "shortcuts", title: { en: "Keyboard shortcuts", vi: "Phím tắt" } },
      { slug: "settings", title: { en: "Settings and data", vi: "Cài đặt và dữ liệu" } },
      { slug: "troubleshooting", title: { en: "Troubleshooting", vi: "Xử lý sự cố" } },
    ],
  },
];

export const DOC_PAGES: DocPage[] = DOCS.flatMap((group) => group.pages);

export const docPath = (lang: Lang, slug: string): string => (slug === "intro" ? `/docs/${lang}` : `/docs/${lang}/${slug}`);

/** The page as Markdown, for AI assistants (pages/docs/[lang]/[slug].md.ts); the introduction is intro.md. */
export const docMarkdownPath = (lang: Lang, slug: string): string => `/docs/${lang}/${slug}.md`;
