// The addresses more than one page links to.
export const REPOSITORY = "https://github.com/SoleBuilt/Kemable";
/** The newest published release on GitHub: its installer. */
export const RELEASES = `${REPOSITORY}/releases/latest`;
/**
 * Kemable's product ID on the Microsoft Store (Partner Center › Product identity). Empty leaves
 * the Store out: the badge then shows only in `pnpm dev`, outlined as unfinished, and every
 * Download points to GitHub's installer instead. Deploy the site with it only once the listing
 * is live, or Download leads to a page the Store does not show yet.
 */
// Set back to "9P243QCM9PZC" once the listing is live (docs/testing/store.md).
export const STORE_ID: string = "";
export const STORE = STORE_ID ? `https://apps.microsoft.com/detail/${STORE_ID}?mode=direct` : "";
/** Where Download leads: the Store once Kemable is listed there (installed without SmartScreen's warning), else GitHub. */
export const DOWNLOAD = STORE || RELEASES;
/** Whether a link is a download, for the visit counts (Measure.astro). */
export const isDownload = (href: string) => href.startsWith(RELEASES) || (STORE !== "" && href.startsWith(STORE));
export const SOLEBUILT = "https://solebuilt.ducht.info.vn/";
/** Asked about the commercial license, and about these pages (LICENSING.md). */
export const CONTACT = "solebuilt.sb@gmail.com";
