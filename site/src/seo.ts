// What search engines and AI assistants read about Kemable: the home page's
// structured data, its questions and answers, and /llms.txt all come from here,
// so they never say different things. Each answer states what the app does
// today; when the app changes, the answer changes with it.
import { ENGINES as ENGINE_LIST } from "./engines";
import { DOWNLOAD, REPOSITORY, STORE } from "./links";

export const NAME = "Kemable";
export const SUMMARY =
  "A fast, free database client and SQL editor. Open source and light, it streams millions of rows without a stutter.";
/**
 * What people type when they look for an app like Kemable, from Google's suggestions and Trends
 * (2026-12-10): the schema's keywords, and the words the pages' titles and answers are written with.
 */
export const KEYWORDS = [
  "database client",
  "SQL client",
  "SQL editor",
  "database GUI",
  "free database client",
  "lightweight database client",
  "open source database client",
  "PostgreSQL client",
  "SQL Server client",
  "SQLite browser",
  "Redis GUI",
  "Cloudflare D1 GUI",
  "Firestore GUI",
  "RabbitMQ GUI",
  "DBeaver alternative",
  "Azure Data Studio alternative",
  "TablePlus alternative",
];
/** The engines by name, from engines.ts. */
export const ENGINES = ENGINE_LIST.map((engine) => engine.name);
export const PLATFORM = "Windows 10 and 11, x64";

export const FAQ: { question: string; answer: string }[] = [
  {
    question: "What is Kemable?",
    answer:
      "Kemable is a free, open-source database client and SQL editor for Windows. One Rust core does the work and a light native window shows it, so it opens fast and stays smooth with millions of rows. It works with SQLite, PostgreSQL (Neon and Supabase too), SQL Server, Redis, Cloudflare D1, RabbitMQ and Firebase.",
  },
  {
    question: "Is Kemable free?",
    answer:
      "Yes. Kemable is open source under the AGPL-3.0 license, free to download and use. A commercial license is offered to anyone who wants to use it without the AGPL's conditions.",
  },
  {
    question: "Does Kemable run on macOS or Linux?",
    answer:
      "Not yet. Kemable 0.1 runs on Windows 10 and 11 (x64). macOS and Linux versions will come later, built on the same core. The home page has a waitlist for each: leave your email there to hear once when it is ready.",
  },
  {
    question: "Is Kemable a lightweight alternative to DBeaver, HeidiSQL or TablePlus?",
    answer:
      "For PostgreSQL, SQL Server, SQLite, Redis and Cloudflare D1 on Windows, yes: a free SQL client whose Rust core streams millions of rows into the grid, with no Java and nothing to download per engine. It opens fewer engines than they do (no MySQL, MariaDB or Oracle yet), so check the Databases page for yours; each comparison page says what the other tool does better.",
  },
  {
    question: "What can replace Azure Data Studio for SQL Server?",
    answer:
      "Microsoft retired Azure Data Studio on 28 February 2026 and points to Visual Studio Code with the MSSQL extension. Kemable is a free desktop app for everyday SQL Server work: T-SQL with GO batches, a SQL Server login or your Windows account, browsing and editing tables, export to CSV, JSON or SQL, and SSH tunnels. It has no notebooks and no Microsoft Entra sign-in.",
  },
  {
    question: "Is there a GUI for Cloudflare D1, Firestore, Redis or RabbitMQ?",
    answer:
      "Kemable is one. It opens Cloudflare D1 over Cloudflare's HTTP API with an API token; reads Firestore and the Realtime Database with a service account key; lists Redis keys by SCAN with their type and expiry, with a console and pub/sub; and publishes to RabbitMQ and listens to its exchanges and queues in a Live tab.",
  },
  // Said only once the listing is live (STORE_ID in links.ts).
  ...(STORE
    ? [
        {
          question: "Is Kemable on the Microsoft Store?",
          answer:
            "Yes. The Microsoft Store installs Kemable with no SmartScreen warning and keeps it up to date. An installer is also on GitHub, for PCs without the Store.",
        },
      ]
    : []),
  {
    question: "How does Kemable stay fast with millions of rows?",
    answer:
      "Rows stream from the server into a grid drawn on a canvas, and only the rows on screen are painted. Measured on a 2,000,000-row query: 1.07 s to stream every row, and 0.13 s to sort them by a number.",
  },
  {
    question: "Can I edit table data safely?",
    answer:
      "Yes. Before saving, Kemable shows the exact SQL statements an edit will run, and saves them all or none. Inside a transaction you opened yourself, it saves under a savepoint and never commits or ends your transaction.",
  },
  {
    question: "Does Kemable send my data anywhere?",
    answer:
      "No. Kemable has no account, no server of its own and no telemetry. It connects only to the servers you enter. Installed from the Microsoft Store, the Store updates it; installed from GitHub, it asks GitHub once at launch whether a newer version exists, and that check can be turned off.",
  },
  {
    question: "Where does Kemable keep my passwords?",
    answer:
      "In Windows Credential Manager, under your Windows account, never in a file. A saved password is sent only to the host, port and user it was saved for.",
  },
];

/** schema.org data for the home page: the app, and its questions and answers. */
export function structuredData(site: URL) {
  return {
    "@context": "https://schema.org",
    "@graph": [
      {
        "@type": "SoftwareApplication",
        name: NAME,
        description: SUMMARY,
        url: site.href,
        downloadUrl: DOWNLOAD,
        installUrl: DOWNLOAD,
        codeRepository: REPOSITORY,
        sameAs: [REPOSITORY, ...(STORE ? [STORE] : [])],
        keywords: KEYWORDS.join(", "),
        author: { "@type": "Organization", name: "SoleBuilt" },
        applicationCategory: "DeveloperApplication",
        applicationSubCategory: "Database client",
        operatingSystem: PLATFORM,
        license: "https://www.gnu.org/licenses/agpl-3.0.html",
        isAccessibleForFree: true,
        offers: { "@type": "Offer", price: "0", priceCurrency: "USD" },
        image: new URL("/og.png", site).href,
        screenshot: new URL("/demo-poster.webp", site).href,
        featureList: [
          "Streams millions of rows into a canvas grid",
          "Edits table data and shows the SQL before saving",
          "SSH tunnels with password or key",
          "Live tabs for PostgreSQL NOTIFY, Redis pub/sub, Firebase Realtime and RabbitMQ queues",
          "Passwords kept in Windows Credential Manager",
          "Command palette (Ctrl+K), light and dark themes",
          `Works with ${ENGINES.join(", ")}`,
        ],
      },
      {
        "@type": "FAQPage",
        mainEntity: FAQ.map(({ question, answer }) => ({
          "@type": "Question",
          name: question,
          acceptedAnswer: { "@type": "Answer", text: answer },
        })),
      },
    ],
  };
}

/** schema.org breadcrumbs for a page under the home page: each step's name and path. */
export function breadcrumbs(site: URL, steps: [string, string][]) {
  return {
    "@context": "https://schema.org",
    "@type": "BreadcrumbList",
    itemListElement: [["Home", "/"] as [string, string], ...steps].map(([name, path], i) => ({
      "@type": "ListItem",
      position: i + 1,
      name,
      item: new URL(path, site).href,
    })),
  };
}
