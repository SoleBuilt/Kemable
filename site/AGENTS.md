# Kemable's website

Static pages built with Astro, React and Tailwind, served by a Cloudflare Worker with static assets: the home page, the databases and a page per engine, the comparisons, What's new, the docs in English and Vietnamese, Security, the Terms and the Privacy Policy. The root `AGENTS.md` holds the rules every folder shares; `docs/decisions/0030-website.md` has why this stack and how it is deployed. `README.md` here has the deploy steps.

## Principles

1. **Fast is the feature here too.** Every page is plain HTML and CSS. JavaScript ships only for a part that needs the browser, as a React island loaded `client:visible` or `client:idle`, never `client:load` above the fold; the one script on every page is `Measure.astro`'s, small and deferred (the docs and the legal pages add a few lines that mark, in On this page, the section being read), and Google's and Meta's load only after consent. Images are already sized and compressed in `public/`; each `<img>` and `<video>` has its `width` and `height`, and images below the fold load `lazy`.
2. **Nothing for a third party without consent.** Fonts are bundled (`@fontsource-variable/geist`), no embeds. Visits are counted by our own Worker with no cookie and no identifier; cookies, Google Analytics and the Meta Pixel load only after a visitor allows them in the notice (`src/components/Measure.astro`, `docs/decisions/0034-site-worker-and-measuring.md`). The Privacy Policy lists every cookie, tool and field; a change that adds one changes that page in the same change.
3. **The pages say what the app does.** The Terms and the Privacy Policy describe the app's real behaviour, from the ADRs they name in their front matter. When the app changes what it sends or keeps, the page changes with it, with its date.
4. **The app's look.** Black and white with the icon's ember, Geist, dark by default. The tokens are in `src/styles/global.css` (`--bg`, `--fg`, `--line`, `--ember` and the rest), used through Tailwind's `bg-bg`, `text-fg2`, `border-line` and so on; no colour outside them.

## Map

- `src/pages/`: `index.astro` (the home page), `databases.astro` (every engine, by kind, each with an anchor at its slug and a link to its page), `databases/[slug].astro` (an engine's page, from `src/engine-pages.ts`), `compare/` (the comparisons, from `src/compare.ts`), `changelog.astro` (What's new: `docs/releases`, through the `releases` collection in `src/content.config.ts`), `vi/phan-mem-quan-ly-database.astro` (Kemable in Vietnamese, for Vietnamese searches), `terms.astro`, `privacy.astro`, `security.astro` (what the app does to keep secrets and connections safe; it points to `SECURITY.md` for reporting). A file here is a page at its name: `terms.astro` is `/terms` (`build.format: "file"`, so it is served with no redirect).
- The docs: `src/docs.ts` is their table of contents in both languages (the menu, Previous and Next, the sitemap, llms.txt); `src/content/docs/<lang>/<slug>.md` the pages, through the collection in `src/content.config.ts`; `src/pages/docs/[lang]/[...slug].astro` the frame (the menu, On this page, Previous and Next), at `/docs/<lang>` for the introduction and `/docs/<lang>/<slug>` for the rest; `/docs` leads to `/docs/en` (`astro.config.mjs`). A page is written in English and in Vietnamese, the Vietnamese keeping the app's English words for its buttons and messages; the build fails when one is missing. Like the legal pages, the docs say what the app does: a change to the app that makes a page untrue changes it.
- `src/layouts/Base.astro`: the head (the link preview `og.png`, the page's schema.org data), the bar at the top and the footer. `src/layouts/Legal.astro`: the frame of the Terms, the Privacy Policy and Security (the breadcrumb, the date, On this page, numbered for the first two). `src/links.ts`: the addresses more than one page uses. `src/engines.ts`: the engines, with their kind, their language, one line and their logo (Simple Icons, CC0), which the home page, the databases page and `src/seo.ts` read.
- `src/seo.ts`: what search engines and AI assistants read about Kemable: the summary, the words people search with (`KEYWORDS`), the home page's Questions and its schema.org data (`SoftwareApplication`, `FAQPage`, and `breadcrumbs` for the pages under it). `src/pages/llms.txt.ts` (`/llms.txt`, the site in Markdown for AI assistants), `llms-full.txt.ts` (the same with every page's text), `docs/[lang]/[slug].md.ts` (each docs page as Markdown), `robots.txt.ts` (every crawler welcome) and `sitemap.xml.ts` (a new page is listed there) are built from it. An answer states what the app does today; a change to the app that makes one untrue changes it (`docs/decisions/0037-site-search-pages.md`).
- `src/engine-pages.ts`: each engine's page, its title as people search for it and what the app does with it, from the docs; `src/compare.ts`: the comparisons, which say when the other tool is the better choice and say of it only what its makers do.
- `src/components/`: `ThemeToggle.tsx` (dark or light, kept in the browser's storage), `GetKemable.astro` (every "get the app": the Microsoft Store badge once `STORE_ID` in `src/links.ts` is set, until then Download for Windows to GitHub; `pnpm dev` shows the badge outlined in ember). `EngineStrip.astro` (the engines' logos running across the home page, in CSS). `home/`: the home page's React islands, each a piece of the app rebuilt (`RunDemo`, `SortRace`, `Palette`, `Engines`, `SafeDemo`).
- `src/styles/home.css`: the home page's own styles: the app's tokens and parts (`.k-app`, `.k-window`, `.k-grid` and the rest), copied from `ui/windows/src/app.css` and used only inside a rebuilt piece; the frame around a piece; the scroll-in animations, with no script.
- `public/`: copied as is: the app's icon (`app-icon.svg`, the favicon and the logo; `apple-touch-icon.png`, 180 px), `og.png` (the 1200 by 630 link preview: the icon, the headline and the demo's poster), the screenshots and the demo video (H.264 only: a VP9 webm failed in GPU decoders), `_headers` (the headers Cloudflare serves the files with: long caching for `/_astro/*`).
- `src/pages/waitlist/`: `joined.astro` and `failed.astro`, where the waitlist's form leads (`noindex`, not in the sitemap).
- `src/components/Measure.astro`: the cookie notice and the one script on every page: a beacon per arrival and per Download click, the waitlist's hidden source fields, and Google Analytics and the Meta Pixel after consent. `src/analytics.ts`: their ids (empty leaves a tool out) and what the notice says.
- `worker/`: the Worker, run for `/api/*` only. `index.ts`: `POST /api/waitlist` and `POST /api/visit`, into D1; it declares the few Cloudflare types it uses instead of a types package. `source.ts`: where a visit came from (UTM tags, click ids, the Referer), with `source.test.ts` (`pnpm test`). `migrations/`: the D1 tables. `wrangler.toml`: the Worker, its assets, its domain and its D1 binding. `pnpm dev` does not run the Worker; `README.md` says how to try it.
- `astro.config.mjs`: the site's address (`site`), the Worker's custom domain, which the app opens too (`README.md`, The domain).
- `pnpm-workspace.yaml`: packages at least two weeks old (`minimumReleaseAge`), and no `sharp`.

## The home page

1. **Show, do not tell.** Each section shows a piece of the app rebuilt in HTML, with the app's own words, columns and shortcuts; text only captions it. A piece is drawn at the app's size in `em` and scales with its box through a container query (`home.css`, `.k-fit`), so it stays sharp at every width without a script. When the app's look or wording changes, the piece changes with it.
2. **Each section answers the next question**, in order: what it is, whether it is fast, whether edits are safe, whether it is quick to use, which engines, whether connections are safe, macOS and Linux, questions, the last call. Two sections in a row never share a layout or a heading size.
3. **One ember spot per screen.** The page is black and white; ember marks the one thing to look at.
4. **Real numbers.** Every time and count is measured and names its source beside it in the code (`docs/roadmap.md`, `src/seo.ts`). Sample data (connection names, rows) is plain example data, never a claim.
5. **Motion shows the app working**, plays only while on screen, and stands still at its clearest frame under `prefers-reduced-motion`. Scroll-in reveals are CSS scroll timelines; a browser without them shows the page at once.

## Commands

From `site/`:

```bash
pnpm install
pnpm dev        # http://localhost:4321 with hot reload
pnpm check      # astro check: types in .astro and .tsx
pnpm build      # the pages into dist/
pnpm test       # worker/source.test.ts
pnpm worker     # the Worker on :8787 with a local D1; `pnpm dev` forwards /api/* to it
```

`node scripts/verify.mjs` installs, tests and builds the site; `.github/workflows/site.yml` also runs `pnpm check`, then deploys from `main`. To run the Worker with the pages: `README.md`, On this PC.

## Dependencies

Exact versions, each at least two weeks old when added. Licenses permissive, as for the app (`docs/decisions/0023-licensing.md`): check with `pnpm licenses list --prod`. Nothing from here ships inside the app, so the site's packages are not in `ui/windows/THIRD-PARTY-NOTICES.md`.
