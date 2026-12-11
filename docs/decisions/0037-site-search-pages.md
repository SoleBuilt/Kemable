# 0037: The website answers what people search for: a page per engine, comparisons, release notes, and Markdown for AI assistants

- **Status**: Accepted
- **Date**: 2026-12-11
- **Amends**: `docs/decisions/0030-website.md` (the pages). Decided with the user on 2026-12-11.

## Context

The site had one page per subject: the home page, the databases, the docs and the legal pages. Research into what people type (Google's suggestions and Trends, 2026-12-10, kept outside this repository) showed three kinds of search Kemable answers but no page matched:

- A client for one engine: "postgresql client", "sql server client", "redis gui", "cloudflare d1 gui", "firestore gui". `/databases` had them only as anchors on one page.
- A way out of a tool: "azure data studio alternative" (Microsoft retired it on 28 February 2026), "dbeaver alternative", "tableplus alternative windows", "ssms alternative", "heidisql alternative". The first results are directories and other clients' comparison pages.
- In Vietnamese: "phần mềm quản lý database miễn phí", "DBeaver là gì", "TablePlus là gì".

AI assistants answer the same questions from pages they can read in full. A Store install also needed a place to read what a new version brings, since the Store updates it with no notice of its own (ADR 0036).

## Decision

- **The home page's title and description** carry the words people search with: "Kemable: fast, free database client & SQL editor", without "for Windows", which the platform line and the schema still say. `seo.ts` holds the words (`KEYWORDS`) and the answers, four of them for these searches.
- **A page per engine**, `/databases/<slug>` (`src/engine-pages.ts`): its title as people search for it ("Redis GUI client"), what Kemable does with it from the docs, and what it does with any SQL engine. `/databases` links each card there.
- **Comparisons**, `/compare` and `/compare/<slug>` (`src/compare.ts`): Azure Data Studio, DBeaver, TablePlus, HeidiSQL, SSMS, pgAdmin and Redis Insight. Each says when the other tool is the better choice. What it says of the other tool is only what its makers say of it, with no number of ours about its speed; a line we cannot confirm is left out.
- **What's new**, `/changelog`, from `docs/releases` through a content collection, so the notes stay in one place. The app's Settings › Updates opens it for a Store install (`open_terms("changelog")`), and `pnpm msix` writes the listing's "What's new" text from the same file.
- **One page in Vietnamese**, `/vi/phan-mem-quan-ly-database`, with its own questions as `FAQPage`.
- **For AI assistants**: each docs page also as Markdown (`/docs/<lang>/<slug>.md`, named in the page's `<link rel="alternate">`), `/llms.txt` listing every page, and `/llms-full.txt` with their text in one file.
- Every new page is in the sitemap, carries `BreadcrumbList` data, and is reached from the footer.

## Consequences

- A change to what the app does with an engine now changes `src/engine-pages.ts` too; a change to another tool, as its makers describe it, changes `src/compare.ts`.
- `.github/workflows/site.yml` also runs when `docs/releases` changes, so a new version's notes reach `/changelog`.
- The comparisons name other products: as trademarks of their owners, only to say what is compared, as `engines.ts` does for logos.

## Alternatives considered

- **Keep one Databases page with anchors.** Search engines rank pages, not anchors; one page cannot be "the Redis GUI" and "the SQL Server client" at once.
- **Comparison posts in a blog.** A blog needs a date and a voice to keep up; a table per tool, kept beside the app's facts, stays true longer.
