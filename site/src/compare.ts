// The comparison pages, /compare/<slug>: for people searching for an alternative to a tool they
// use ("dbeaver alternative", "azure data studio alternative", seo.ts KEYWORDS). Each says plainly
// when the other tool is the better choice. What a line says about Kemable is what the app does
// today (the docs); what it says about the other tool is only what that tool's makers say of it,
// with no number or claim of ours about its speed. Names are their owners' trademarks, used only
// to say what is compared.

export interface Comparison {
  slug: string;
  name: string;
  title: string;
  description: string;
  h1: string;
  /** What the other tool is, in its makers' terms. */
  about: string;
  /** When Kemable is the better fit. */
  kemable: string[];
  /** When the other tool is. */
  them: string[];
  /** Feature, Kemable, the other tool. */
  rows: [string, string, string][];
}

const ENGINES_LINE = "PostgreSQL, SQL Server, SQLite, Redis, Cloudflare D1, Firebase, RabbitMQ, Neon, Supabase";

export const COMPARISONS: Comparison[] = [
  {
    slug: "azure-data-studio",
    name: "Azure Data Studio",
    title: "Azure Data Studio alternative for SQL Server",
    description:
      "Microsoft retired Azure Data Studio on 28 February 2026. Kemable is a free, fast SQL Server client: T-SQL with GO batches, table editing, export and SSH tunnels.",
    h1: "An Azure Data Studio alternative for SQL Server.",
    about:
      "Microsoft retired Azure Data Studio on 28 February 2026 and points its users to Visual Studio Code with the MSSQL extension. If you would rather have a desktop app of its own for SQL Server than an editor extension, Kemable is a free one.",
    kemable: [
      "You want an app that opens in a moment and stays smooth with large results.",
      "You also work with PostgreSQL, SQLite, Redis or Cloudflare D1, and want them in the same window.",
      "You edit table data and want to read the exact T-SQL before it runs.",
    ],
    them: [
      "You need notebooks, or sign in with Microsoft Entra ID: Kemable signs in with a SQL Server login or a Windows account.",
      "You would rather stay inside Visual Studio Code, where Microsoft now puts this work.",
    ],
    rows: [
      ["Price", "Free, open source", "Free"],
      ["Still updated", "Yes", "No: retired on 28 February 2026"],
      ["Runs on", "Windows; macOS and Linux later", "Windows, macOS, Linux"],
      ["SQL Server sign-in", "SQL Server login, Windows account", "SQL Server login, Windows account, Microsoft Entra ID"],
      ["GO batches", "Yes", "Yes"],
      ["Other engines", ENGINES_LINE, "PostgreSQL through an extension"],
      ["Notebooks", "No", "Yes"],
    ],
  },
  {
    slug: "dbeaver",
    name: "DBeaver",
    title: "A lightweight DBeaver alternative",
    description:
      "Looking for a lighter DBeaver alternative? Kemable is a free, open-source database client with a Rust core: PostgreSQL, SQL Server, SQLite, Redis and more.",
    h1: "A lightweight DBeaver alternative.",
    about:
      "DBeaver is a universal database tool built on Java and Eclipse, with a free Community edition and paid editions, and drivers for a very wide range of databases. Kemable does less, on purpose: a few engines, built into a light app whose Rust core does the heavy work.",
    kemable: [
      "You want a client that starts fast and stays smooth with millions of rows: 1.07 s to stream 2,000,000 rows into the grid, measured on a release build.",
      "You use Redis, Cloudflare D1, Firebase or RabbitMQ next to your SQL databases, built in and free.",
      "You want no Java runtime and nothing to download the first time you open an engine.",
    ],
    them: [
      "You use MySQL, MariaDB, Oracle or another engine Kemable does not open yet.",
      "You need ER diagrams, schema compare or data compare.",
      "You work on macOS or Linux today.",
    ],
    rows: [
      ["Price", "Free, AGPL-3.0", "Community edition free (Apache-2.0); paid editions"],
      ["Built with", "A Rust core and a WebView2 window", "Java and Eclipse"],
      ["Runs on", "Windows; macOS and Linux later", "Windows, macOS, Linux"],
      ["Engines", ENGINES_LINE, "Dozens, through JDBC drivers"],
      ["MySQL and MariaDB", "Not yet", "Yes"],
      ["Redis", "Built in, free", "In the paid editions"],
    ],
  },
  {
    slug: "tableplus",
    name: "TablePlus",
    title: "A free TablePlus alternative",
    description:
      "Kemable is a free, open-source alternative to TablePlus: a fast database client and SQL editor for PostgreSQL, SQL Server, SQLite, Redis, Cloudflare D1 and more.",
    h1: "A free TablePlus alternative.",
    about:
      "TablePlus is a native, paid database client for macOS, Windows and Linux, with a free trial that limits how many tabs and windows you keep open. Kemable is free with no limits, and its source is open.",
    kemable: [
      "You want a client with no license to buy and no limit on tabs or windows.",
      "You use Firebase or RabbitMQ, or want Live tabs for LISTEN, pub/sub and queues.",
      "You want to read and build the source.",
    ],
    them: [
      "You use MySQL, MariaDB, MongoDB or another engine Kemable does not open yet.",
      "You work on macOS or Linux today, or already own a license.",
    ],
    rows: [
      ["Price", "Free, no limits", "Paid license; a limited free trial"],
      ["Source", "Open, AGPL-3.0", "Closed"],
      ["Runs on", "Windows; macOS and Linux later", "macOS, Windows, Linux, iOS"],
      ["MySQL and MariaDB", "Not yet", "Yes"],
      ["Redis", "Yes", "Yes"],
      ["Firebase, RabbitMQ", "Yes", "No"],
    ],
  },
  {
    slug: "heidisql",
    name: "HeidiSQL",
    title: "A HeidiSQL alternative for Windows",
    description:
      "Kemable is a free, open-source alternative to HeidiSQL on Windows: a fast database client for PostgreSQL, SQL Server, SQLite, Redis, Cloudflare D1 and more.",
    h1: "A HeidiSQL alternative for Windows.",
    about:
      "HeidiSQL is a free, open-source client for Windows, best known for MySQL and MariaDB, that also opens SQL Server, PostgreSQL and SQLite. Kemable covers the same daily work for the engines it opens, and adds Redis, Cloudflare D1, Firebase and RabbitMQ.",
    kemable: [
      "Your work is in PostgreSQL, SQL Server or SQLite, and also Redis, Cloudflare D1 or Firebase.",
      "You want every edit shown as SQL before it runs, and saved in one transaction.",
      "You want Live tabs that listen to PostgreSQL, Redis, Supabase, RabbitMQ and Firebase.",
    ],
    them: [
      "You use MySQL or MariaDB: Kemable does not open them yet.",
      "You manage server users and privileges from the client.",
    ],
    rows: [
      ["Price", "Free", "Free"],
      ["License", "AGPL-3.0", "GPL-2.0"],
      ["MySQL and MariaDB", "Not yet", "Yes"],
      ["PostgreSQL, SQL Server, SQLite", "Yes", "Yes"],
      ["Redis, Cloudflare D1, Firebase, RabbitMQ", "Yes", "No"],
      ["Neon and Supabase", "Yes, with Supabase Realtime", "As plain PostgreSQL"],
    ],
  },
  {
    slug: "ssms",
    name: "SQL Server Management Studio",
    title: "A lightweight SSMS alternative",
    description:
      "Kemable is a light, free alternative to SQL Server Management Studio for everyday work: run T-SQL, browse and edit tables, export, with PostgreSQL and more in the same app.",
    h1: "A lightweight SSMS alternative.",
    about:
      "SQL Server Management Studio (SSMS) is Microsoft's free tool for SQL Server and Azure SQL on Windows, where administration lives: backups, security, SQL Server Agent and execution plans. Kemable is for the everyday part: writing queries and working with data.",
    kemable: [
      "You mostly query and edit data, and want an app that opens in a moment.",
      "You also work with PostgreSQL, SQLite, Redis or Cloudflare D1.",
      "You want to read the exact T-SQL an edit runs before saving it.",
    ],
    them: [
      "You administer SQL Server: backups, logins and permissions, Agent jobs, execution plans. Kemable has none of these.",
      "You sign in with Microsoft Entra ID.",
    ],
    rows: [
      ["Price", "Free", "Free"],
      ["Engines", ENGINES_LINE, "SQL Server, Azure SQL"],
      ["T-SQL with GO batches", "Yes", "Yes"],
      ["Server administration", "No", "Yes"],
      ["Execution plans", "No", "Yes"],
    ],
  },
  {
    slug: "pgadmin",
    name: "pgAdmin",
    title: "A fast pgAdmin alternative",
    description:
      "Kemable is a free, fast alternative to pgAdmin for everyday PostgreSQL work: run SQL, browse and edit tables, LISTEN in a Live tab, with Neon, Supabase and more.",
    h1: "A fast pgAdmin alternative.",
    about:
      "pgAdmin is the open-source administration tool for PostgreSQL: a web application that also runs in a desktop window. Kemable is a desktop client for the everyday part, for PostgreSQL and the other engines it opens.",
    kemable: [
      "You want a grid that stays smooth with millions of rows, and edits shown as SQL before they run.",
      "You also work with SQL Server, SQLite, Redis or Cloudflare D1.",
      "You use Neon or Supabase and want Realtime in a Live tab.",
    ],
    them: [
      "You administer PostgreSQL: roles, backups and restores, server dashboards.",
      "You want to open the client in a browser, from a server.",
    ],
    rows: [
      ["Price", "Free", "Free"],
      ["Engines", ENGINES_LINE, "PostgreSQL"],
      ["Runs as", "A desktop app", "A web app, or a desktop window"],
      ["Backups and roles", "No", "Yes"],
    ],
  },
  {
    slug: "redis-insight",
    name: "Redis Insight",
    title: "A Redis Insight alternative",
    description:
      "Kemable is a free Redis GUI next to your SQL databases: keys by SCAN with their type and time to live, a console, and pub/sub in a Live tab.",
    h1: "A Redis Insight alternative.",
    about:
      "Redis Insight is the free GUI from Redis, for Redis alone, with a key browser, a workbench and tools for memory and profiling. Kemable opens Redis in the same window as your SQL databases.",
    kemable: [
      "You want Redis next to PostgreSQL, SQL Server or SQLite, in one app.",
      "You read keys, run commands and listen to channels, and want that to be quick.",
    ],
    them: [
      "You use Redis modules such as JSON and Search, or need memory analysis and the profiler.",
    ],
    rows: [
      ["Price", "Free", "Free"],
      ["Engines", ENGINES_LINE, "Redis"],
      ["Keys by SCAN, with type and time to live", "Yes", "Yes"],
      ["Console", "Yes", "Yes (Workbench)"],
      ["Pub/sub", "Yes, in a Live tab", "Yes"],
      ["Memory analysis, profiler", "No", "Yes"],
    ],
  },
];
