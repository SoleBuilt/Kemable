// Each engine's own page, /databases/<slug>: what someone searching for a client for it reads. The
// titles use the words people search with (`seo.ts`, KEYWORDS); each point says what the app does
// today, from the engine's section of the docs (src/content/docs/en/engines.md and live.md). When the
// app changes, the point changes with it.
import { ENGINES, type Engine } from "./engines";

export interface EnginePage {
  /** The page's title before " · Kemable": the name people search for. */
  title: string;
  h1: string;
  description: string;
  points: string[];
}

const PAGES: Record<string, EnginePage> = {
  postgresql: {
    title: "PostgreSQL client and SQL editor",
    h1: "A fast, free PostgreSQL client.",
    description:
      "Kemable is a free, open-source PostgreSQL client and SQL editor: run SQL, browse and edit tables, LISTEN in a Live tab, connect through SSH. Neon and Supabase too.",
    points: [
      "Every database the login may see shows in the tree; the toolbar's picker switches between them, each with its own session.",
      "Stop sends a real cancel request to the server.",
      "LISTEN to channels in a Live tab and read each NOTIFY as it arrives.",
      "TLS with Verify full, against Windows' trusted roots or a CA file of your own.",
      "A private server is reached through an SSH tunnel or an HTTP proxy.",
      "Neon and Supabase open by pasting their connection string.",
    ],
  },
  "sql-server": {
    title: "SQL Server client",
    h1: "A fast, free SQL Server client.",
    description:
      "Kemable is a free SQL Server client: T-SQL with GO batches, a SQL Server login or your Windows account, table editing and export. A light alternative to SSMS and Azure Data Studio.",
    points: [
      "Sign in with a SQL Server login or your Windows account.",
      "host\\INSTANCE reaches a named instance through SQL Server Browser.",
      "GO on its own line ends a batch; a batch is sent whole, as SQL Server's own tools send it.",
      "Edits use [brackets] and N'…' text, and show the T-SQL before it runs.",
      "A private server is reached through an SSH tunnel or an HTTP proxy.",
    ],
  },
  neon: {
    title: "Neon database client",
    h1: "A fast, free client for Neon.",
    description:
      "Open your Neon serverless PostgreSQL in Kemable, a free database client and SQL editor: paste the connection URL, run SQL, browse and edit tables.",
    points: [
      "Paste the connection string from Neon's console; Kemable reads the rest from it.",
      "TLS is on, and the endpoint travels in the server name, as Neon requires.",
      "A suspended compute wakes in a few seconds, so the first connection may take a moment.",
      "Everything Kemable does with PostgreSQL: the tree, the grid, edits and LISTEN.",
    ],
  },
  supabase: {
    title: "Supabase database client",
    h1: "A fast, free client for Supabase.",
    description:
      "Open your Supabase Postgres in Kemable, a free database client and SQL editor: run SQL, edit tables, and watch Realtime changes and broadcasts in a Live tab.",
    points: [
      "Paste the connection string from Project Settings › Database.",
      "Direct connections and the session pooler work as plain PostgreSQL, LISTEN included; the transaction pooler works for queries.",
      "Realtime table changes and broadcast channels in a Live tab.",
      "Everything Kemable does with PostgreSQL: the tree, the grid and edits shown as SQL before they run.",
    ],
  },
  "cloudflare-d1": {
    title: "Cloudflare D1 GUI client",
    h1: "A GUI for Cloudflare D1.",
    description:
      "Kemable is a free desktop GUI for Cloudflare D1: browse every D1 database of an account, run SQL, edit rows, and see the rows each statement read and wrote.",
    points: [
      "Reached through Cloudflare's HTTP API with your account ID and an API token (Account · D1 · Edit): no port to open.",
      "Leave Database empty to see every D1 database of the account.",
      "Each statement says what D1 counted: rows read, rows written and the time it took.",
      "The API token stays in Windows Credential Manager, never in a file.",
    ],
  },
  redis: {
    title: "Redis GUI client",
    h1: "A fast, free Redis GUI.",
    description:
      "Kemable is a free Redis GUI: keys by SCAN with their type and time to live, every data type, a console, and pub/sub and key events in a Live tab. Upstash too.",
    points: [
      "The Keys pane lists keys with SCAN; a word, a glob or a type narrows them, and each key shows its type and time to live.",
      "Strings, hashes, lists, sets, sorted sets and streams read as rows.",
      "A console, one command per line, such as HGETALL user:1.",
      "Pub/sub channels and key events in a Live tab.",
      "Upstash and other TLS servers with a rediss:// URL.",
    ],
  },
  firebase: {
    title: "Firestore and Firebase GUI",
    h1: "A GUI for Firestore and Firebase.",
    description:
      "Browse Firestore collections and the Realtime Database in Kemable, a free desktop client: query with get, read paths, and watch a path change live.",
    points: [
      "Sign in with a service account key file; Kemable keeps its path, never its content.",
      "The tree shows Firestore collections and Realtime Database children.",
      "Query Firestore with get, such as get orders where total > 5 limit 10.",
      "Read the Realtime Database with rtdb /path, and watch a path in a Live tab.",
      "The Firestore emulator works too. Writing from the console is not supported yet.",
    ],
  },
  rabbitmq: {
    title: "RabbitMQ GUI client",
    h1: "A GUI for RabbitMQ.",
    description:
      "Kemable is a free desktop client for RabbitMQ: publish from a console, and watch what an exchange routes or take messages from a queue in a Live tab.",
    points: [
      "Paste an amqp:// or amqps:// URL; the virtual host shows beside it.",
      'Publish from the console: publish amq.topic orders.new {"id":1}.',
      "A Live tab copies what an exchange routes, or takes messages from a queue.",
      "TLS, through an HTTP proxy or an SSH tunnel when the broker is private.",
    ],
  },
  sqlite: {
    title: "SQLite browser and editor",
    h1: "A fast, free SQLite browser.",
    description:
      "Open a SQLite file in Kemable, a free SQLite browser and SQL editor: run SQL, browse and edit tables, import CSV, and export to CSV, JSON or SQL.",
    points: [
      "Open a file with Ctrl+O, or an empty database in memory from Ctrl+K.",
      "A blank line ends a statement.",
      'Edits use "double quotes" and show the SQL before it runs.',
      "Stop interrupts only your own statement.",
    ],
  },
};

/** What Kemable does with any SQL engine, from the docs' introduction. */
export const SQL_FEATURES: { text: string; href: string }[] = [
  { text: "Run SQL and read each statement's result in its own tab, with its time and row count.", href: "/docs/en/queries" },
  { text: "Browse a table page by page, and sort and filter it on the server.", href: "/docs/en/results" },
  { text: "Edit rows in the grid, read the exact statements first, and save them in one transaction.", href: "/docs/en/editing" },
  { text: "Export a table to CSV, JSON or SQL, import a CSV file, and generate test rows.", href: "/docs/en/objects" },
];

/** Every engine with its page; the build fails when one has none. */
export const ENGINE_PAGES: (Engine & { page: EnginePage })[] = ENGINES.map((engine) => {
  const page = PAGES[engine.slug];
  if (!page) throw new Error(`src/engine-pages.ts has no page for ${engine.slug}`);
  return { ...engine, page };
});
