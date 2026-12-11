import { useEffect, useRef, useState, type CSSProperties, type ReactNode } from "react";
import { COMING, ENGINES } from "../../engines";

// "One window, N engines": a technical drawing, one figure per kind of engine, each a piece of the app
// rebuilt and playing what it does. One clock drives every figure, ticking only while the drawing is
// on screen; each figure is a function of that clock, so it can never drift or pile up timers. With
// reduced motion the clock stands at FRAME, where every figure shows its clearest state.
// What each piece shows is the app's own: the tree's folders (each driver's EngineInfo), the Keys
// pane's expiry wording (KeyBrowser.svelte), D1's "rows read" note, a Live tab's columns (live.rs).

const TICK = 100;
const FRAME = 5200;

export default function Engines() {
  const [t, setT] = useState(FRAME);
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let timer: ReturnType<typeof setInterval> | undefined;
    let start = performance.now() - FRAME;
    let paused = 0;
    const seen = new IntersectionObserver(
      ([entry]) => {
        clearInterval(timer);
        if (!entry.isIntersecting) {
          paused = performance.now();
          return;
        }
        if (paused) start += performance.now() - paused;
        timer = setInterval(() => setT(performance.now() - start), TICK);
      },
      { threshold: 0.1 },
    );
    if (box.current) seen.observe(box.current);
    return () => {
      clearInterval(timer);
      seen.disconnect();
    };
  }, []);

  return (
    <div ref={box} className="grid gap-px border border-line bg-line lg:grid-cols-3 *:bg-bg">
      <div className="flex flex-col">
        <div className="flex-1 p-10 max-md:p-7">
          <p className="eyebrow m-0">Kemable / Engines</p>
          <h2 className="m-0 mt-8 text-[clamp(40px,4.2vw,58px)] leading-[1.04] font-semibold tracking-[-0.04em]">
            One window.<span className="block text-ember">{ENGINES.length} engines.</span>
          </h2>
        </div>
        <div className="border-t border-line p-10 max-md:p-7">
          <p className="m-0 font-mono text-[13px] leading-[1.75] text-fg3">
            SQL servers, key-value stores, HTTP databases and message brokers, each with what fits it: a tree, a console, a Live tab.
          </p>
          <a href="/databases" className="mt-6 inline-flex items-center gap-2 font-mono text-[13px] font-medium text-fg hover:text-ember">
            Every engine <span aria-hidden="true">↗</span>
          </a>
        </div>
      </div>

      <Figure n="01" wide caption="SQL engines" text="Every database the login may see, then its schemas and tables, read as you open them.">
        <SqlTree t={t} />
      </Figure>

      <Figure n="02" caption="Redis" text="Keys by SCAN, their types, and when each expires.">
        <RedisKeys t={t} />
      </Figure>
      <Figure n="03" caption="Cloudflare D1" text="Over HTTPS, with an API token kept in Credential Manager.">
        <D1Run t={t} />
      </Figure>
      <Figure n="04" caption="Firebase" text="Firestore's collections and the Realtime Database's children, from a service account's key.">
        <FirebaseTree t={t} />
      </Figure>

      <Figure n="05" wide>
        <LiveTab t={t} />
      </Figure>
      <div className="flex flex-col justify-end p-10 max-md:p-7">
        <h3 className="m-0 text-xl font-medium">The Live tab</h3>
        <p className="mt-2 mb-0 font-mono text-[13px] leading-[1.75] text-fg3">
          What a server pushes, one event a row: PostgreSQL NOTIFY, Redis pub/sub, Supabase Realtime, RabbitMQ queues, Firebase paths. It keeps listening while you work in
          another tab.
        </p>
      </div>

      <div className="dots relative grid items-center gap-6 p-8 opacity-60 sm:grid-cols-[minmax(0,1fr)_auto] lg:col-span-3">
        <span className="eyebrow absolute top-4 left-5">FIG_06</span>
        {COMING.map((engine) => (
          <div key={engine.slug} className="pt-4">
            <h3 className="m-0 text-xl font-medium">{engine.name}</h3>
            <p className="mt-2 mb-0 font-mono text-[13px] text-fg3">{engine.line} Not available yet.</p>
          </div>
        ))}
        <span className="w-fit rounded-full border border-dashed border-line-strong px-3 py-1 font-mono text-[10px] tracking-[0.08em] text-fg3">IN PROGRESS</span>
      </div>
    </div>
  );
}

function Figure({ n, wide = false, caption, text, children }: { n: string; wide?: boolean; caption?: string; text?: string; children: ReactNode }) {
  return (
    <figure className={`dots relative m-0 flex flex-col px-6 pt-14 pb-8 ${wide ? "lg:col-span-2 lg:px-8" : ""}`}>
      <span className="eyebrow absolute top-4 left-5">FIG_{n}</span>
      <div aria-hidden="true">{children}</div>
      {caption && (
        <figcaption className="mt-auto pt-6">
          <h3 className="m-0 text-xl font-medium">{caption}</h3>
          <p className="mt-2 mb-0 font-mono text-[13px] leading-[1.75] text-fg3">{text}</p>
        </figcaption>
      )}
    </figure>
  );
}

/** A piece of the app at a given width in the app's ems (home.css, .k-fit). */
function Piece({ w, children, pad = "0.6em" }: { w: number; children: ReactNode; pad?: string }) {
  return (
    <div className="k-fit">
      <div className="k-app" style={{ ["--w" as string]: w, border: "1px solid var(--k-line)", borderRadius: "0.6em", padding: pad, overflow: "hidden" }}>
        <div style={{ fontSize: "0.875em" }}>{children}</div>
      </div>
    </div>
  );
}

/** Shows from `at` ms of the loop on, rising in as it comes. */
function shown(u: number, at: number): CSSProperties {
  const p = Math.max(0, Math.min(1, (u - at) / 250));
  return { opacity: p, transform: `translateY(${(1 - p) * -4}px)`, display: u < at ? "none" : undefined };
}

function Logo({ slug, size = "1.1em", on = true }: { slug: string; size?: string; on?: boolean }) {
  const engine = ENGINES.find((e) => e.slug === slug);
  if (!engine) return null;
  return (
    <svg viewBox="0 0 24 24" style={{ width: size, height: size, flex: "none", color: on ? engine.color : "var(--k-faint)", transition: "color .4s" }} aria-hidden="true">
      <path fill="currentColor" d={engine.logo} />
    </svg>
  );
}

// ── FIG_01: a SQL server's tree opening, one engine after another ───────────────────────────────

const SERVERS = [
  { slug: "postgresql", conn: "orders-db", version: "PostgreSQL 17", dbs: ["orders", "analytics", "postgres"], schema: "public", tables: ["customers", "orders", "products", "shipments"] },
  { slug: "sql-server", conn: "erp", version: "SQL Server 2022", dbs: ["Sales", "Inventory", "Reporting"], schema: "dbo", tables: ["Customers", "Invoices", "Orders", "Products"] },
  { slug: "sqlite", conn: "shop.db", version: "SQLite 3.54.1", dbs: ["main"], schema: "", tables: ["customers", "orders", "products"] },
];
const SERVER_MS = 6000;

function SqlTree({ t }: { t: number }) {
  const k = Math.floor(t / SERVER_MS) % SERVERS.length;
  const u = t % SERVER_MS;
  const s = SERVERS[k];
  let at = 500;
  const rows: { depth: number; text: ReactNode; at: number; on?: boolean; count?: number }[] = [];
  s.dbs.forEach((db, i) => {
    rows.push({ depth: 0, text: `${i === 0 ? "⌄" : "›"} ${db}`, at });
    at += 220;
    if (i !== 0) return;
    const open = at + 400;
    if (s.schema) rows.push({ depth: 1, text: `⌄ ${s.schema}`, at: open });
    rows.push({ depth: s.schema ? 2 : 1, text: "⌄ Tables", at: open + 300, count: s.tables.length });
    s.tables.forEach((table, j) => rows.push({ depth: s.schema ? 3 : 2, text: table, at: open + 550 + j * 180, on: j === 1 && u > open + 1700 + s.tables.length * 180 }));
    at = open + 600 + s.tables.length * 180;
  });

  return (
    <div className="grid gap-4 sm:grid-cols-[minmax(0,2fr)_minmax(0,3fr)]">
      <div className="flex flex-col gap-2.5">
        {SERVERS.map((server, i) => {
          const engine = ENGINES.find((e) => e.slug === server.slug);
          return (
            <div key={server.slug} className={`flex items-center gap-3 rounded-xl border px-4 py-3 transition-colors duration-500 ${i === k ? "border-line-strong bg-canvas" : "border-line"}`}>
              <Logo slug={server.slug} size="22px" on={i === k} />
              <span>
                <b className={`block text-sm font-semibold ${i === k ? "text-fg" : "text-fg3"}`}>{engine?.name}</b>
                <span className="font-mono text-xs text-fg3">{engine?.language}</span>
              </span>
            </div>
          );
        })}
      </div>
      <Piece w={20} pad="0.75em 0.5em">
        <div className="k-chip" style={{ marginBottom: "0.6em", background: "var(--chrome)" }}>
          <Logo slug={s.slug} />
          <b>{s.conn}</b> <span style={{ color: "var(--k-muted)" }}>{u < 500 ? "Connecting…" : s.version}</span>
        </div>
        <div style={{ height: "15.2em" }}>
          {rows.map((row, i) => (
            <div key={`${k}-${i}`} className={`k-tree-row${row.on ? " is-on" : ""}`} style={{ paddingLeft: `${0.6 + row.depth * 1.1}em`, ...shown(u, row.at) }}>
              {row.depth > 0 && !String(row.text).startsWith("⌄") ? <TableGlyph /> : null}
              {row.text}
              {row.count !== undefined && <span className="k-count">{row.count}</span>}
            </div>
          ))}
        </div>
      </Piece>
    </div>
  );
}

function TableGlyph() {
  return (
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.2" style={{ width: "1em", height: "1em", flex: "none" }} aria-hidden="true">
      <rect x="1.5" y="2.5" width="13" height="11" rx="1.5" />
      <path d="M1.5 6.5h13M1.5 10h13M6 6.5v7" />
    </svg>
  );
}

// ── FIG_02: Redis keys, their expiry counting down; one runs out and comes back ─────────────────

function ttl(seconds: number | null): string {
  // KeyBrowser.svelte's wording.
  if (seconds === null) return "no expiry";
  if (seconds < 120) return `expires in ${seconds} s`;
  if (seconds < 7200) return `expires in ${Math.round(seconds / 60)} min`;
  return `expires in ${Math.round(seconds / 3600)} h`;
}

function RedisKeys({ t }: { t: number }) {
  const s = Math.floor(t / 1000);
  const RATE = 14; // seconds alive, then gone for 3 s, then set again
  const rate = (t / 1000) % (RATE + 3);
  const keys: [string, string, number | null, boolean][] = [
    ["session:8f2c", "hash", 1380 - s, true],
    ["cart:1042", "list", 7200 - s, true],
    ["rate:203.0.113.7", "string", Math.max(0, RATE - Math.floor(rate)), rate < RATE],
    ["leaderboard", "zset", null, true],
    ["feature:flags", "set", null, true],
  ];
  return (
    <Piece w={18}>
      <div className="k-input" style={{ marginBottom: "0.5em", fontFamily: "var(--font-mono)", fontSize: "0.9em" }}>
        ⌕ Text, or a glob like user:*
      </div>
      <div style={{ height: "14.6em" }}>
        {keys.map(([key, type, left, alive]) => (
          <div
            key={key}
            className="k-tree-row"
            style={{ height: "auto", padding: "0.45em 0.6em", display: "grid", gridTemplateColumns: "1fr auto", rowGap: "0.1em", opacity: alive ? 1 : 0.25, transition: "opacity .5s" }}
          >
            <span style={{ fontFamily: "var(--font-mono)", fontSize: "0.9em", textDecoration: alive ? undefined : "line-through" }}>{key}</span>
            <span className="k-badge" style={{ fontSize: "0.75em", gridRow: "span 2", alignSelf: "center" }}>
              {type}
            </span>
            <span style={{ color: alive && left !== null && left < 6 ? "var(--warning)" : "var(--k-muted)", fontSize: "0.8em", fontVariantNumeric: "tabular-nums" }}>
              {alive ? ttl(left) : "expired"}
            </span>
          </div>
        ))}
      </div>
      <div style={{ display: "flex", justifyContent: "space-between", padding: "0.3em 0.6em 0", color: "var(--k-muted)", fontSize: "0.8em" }}>
        <span>{keys.filter((k) => k[3]).length} keys</span>
        <span>Scan more</span>
      </div>
    </Piece>
  );
}

// ── FIG_03: a D1 query typed, run over HTTPS, and its rows ──────────────────────────────────────

const D1_SQL = ["select country, count(*)", "from visits group by 1", "order by 2 desc;"];
const D1_ROWS: [string, string][] = [
  ["Vietnam", "6,412"],
  ["United States", "4,977"],
  ["Germany", "2,310"],
  ["Japan", "1,894"],
];
const D1_MS = 10000;
const TOKENS = /\b(select|from|group|by|order|desc|count)\b|\b\d+\b/g;

function D1Run({ t }: { t: number }) {
  const u = t % D1_MS;
  const total = D1_SQL.join("").length;
  const typed = Math.min(total, Math.floor(Math.max(0, u - 300) / 55));
  // The line the caret is on: the first not yet typed whole, else the last.
  let left = typed;
  let caretLine = D1_SQL.length - 1;
  const lines = D1_SQL.map((line, i) => {
    const part = line.slice(0, Math.max(0, left));
    if (left < line.length && caretLine === D1_SQL.length - 1 && i < caretLine) caretLine = i;
    left -= line.length;
    return part;
  });
  const doneTyping = 300 + total * 55;
  const ran = doneTyping + 500;
  const running = u > doneTyping + 200 && u < ran;
  return (
    <Piece w={18}>
      <div className="k-chip" style={{ marginBottom: "0.7em", background: "var(--chrome)" }}>
        <Logo slug="cloudflare-d1" />
        <b>analytics</b> <span style={{ color: "var(--k-muted)" }}>Cloudflare API</span>
      </div>
      <div className="k-code" style={{ fontSize: "0.9em", minHeight: "4.4em" }}>
        {lines.map((line, i) => (
          <div key={i}>
            {highlight(line)}
            {i === caretLine && u < ran ? <Caret /> : null}
          </div>
        ))}
      </div>
      <div className="k-grid" style={{ marginTop: "0.7em", border: "1px solid var(--k-line)", borderRadius: "0.4em", overflow: "hidden", height: "9.4em", background: "var(--canvas)" }}>
        <div className="row head">
          <span className="cell" style={{ width: "62%" }}>country</span>
          <span className="cell num" style={{ width: "38%" }}>count(*)</span>
        </div>
        {D1_ROWS.map(([country, n], i) => (
          <div key={country} className="row" style={shown(u, ran + i * 140)}>
            <span className="cell" style={{ width: "62%" }}>{country}</span>
            <span className="cell num" style={{ width: "38%" }}>{n}</span>
          </div>
        ))}
      </div>
      <div style={{ marginTop: "0.6em", display: "flex", alignItems: "center", gap: "0.5em", color: "var(--k-muted)", fontSize: "0.85em", minHeight: "1.4em" }}>
        {running && (
          <>
            <span className="k-spin" /> Running…
          </>
        )}
        {u >= ran && "D1: 18,204 rows read · 214 ms"}
      </div>
    </Piece>
  );
}

function highlight(line: string): ReactNode {
  const out: ReactNode[] = [];
  let last = 0;
  for (const m of line.matchAll(TOKENS)) {
    out.push(
      line.slice(last, m.index),
      <span key={m.index} className={/\d/.test(m[0]) ? "nu" : "kw"}>
        {m[0]}
      </span>,
    );
    last = (m.index ?? 0) + m[0].length;
  }
  out.push(line.slice(last));
  return out;
}

function Caret() {
  return <span style={{ display: "inline-block", width: "1px", height: "1.05em", marginLeft: "1px", verticalAlign: "-0.15em", background: "var(--k-fg)" }} />;
}

// ── FIG_04: Firebase's tree, Firestore and the Realtime Database, opening ───────────────────────

const FIREBASE_MS = 8000;

function FirebaseTree({ t }: { t: number }) {
  const u = t % FIREBASE_MS;
  const rows: { depth: number; text: string; at: number; folder?: boolean; count?: number }[] = [
    { depth: 0, text: `${u > 500 ? "⌄" : "›"} Firestore`, at: 0 },
    { depth: 1, text: "⌄ Collections", at: 700, count: 3 },
    { depth: 2, text: "orders", at: 950 },
    { depth: 2, text: "customers", at: 1130 },
    { depth: 2, text: "products", at: 1310 },
    { depth: 0, text: `${u > 2200 ? "⌄" : "›"} Realtime Database`, at: 0 },
    { depth: 1, text: "⌄ Children", at: 2400, count: 2 },
    { depth: 2, text: "chats", at: 2650 },
    { depth: 2, text: "presence", at: 2830 },
  ];
  return (
    <Piece w={18} pad="0.75em 0.5em">
      <div className="k-chip" style={{ marginBottom: "0.6em", background: "var(--chrome)" }}>
        <Logo slug="firebase" />
        <b>shop-prod</b> <span style={{ color: "var(--k-muted)" }}>Firebase</span>
      </div>
      <div style={{ height: "19.4em" }}>
        {rows.map((row) => (
          <div
            key={row.text.slice(2)}
            className={`k-tree-row${row.text === "orders" && u > 3600 ? " is-on" : ""}`}
            style={{ paddingLeft: `${0.6 + row.depth * 1.1}em`, ...shown(u, row.at) }}
          >
            {row.depth === 2 ? <span style={{ color: "var(--k-muted)" }}>▤</span> : null}
            {row.text}
            {row.count !== undefined && <span className="k-count">{row.count}</span>}
          </div>
        ))}
      </div>
    </Piece>
  );
}

// ── FIG_05: a Live tab, events arriving one a row ───────────────────────────────────────────────

const EVENTS: [string, string, string][] = [
  ["orders", '{"id":300001,"status":"paid"}', "4821"],
  ["orders", '{"id":300002,"status":"pending"}', "4821"],
  ["stock", '{"sku":"A1","qty":11}', "4907"],
  ["orders", '{"id":300001,"status":"shipped"}', "4821"],
  ["stock", '{"sku":"B7","qty":0}', "4907"],
  ["orders", '{"id":300003,"status":"paid"}', "4833"],
];
const EVENT_MS = 1400;
const LIVE_ROWS = 5;

function clock(ms: number) {
  const at = new Date(Date.UTC(2026, 11, 9, 9, 41, 7) + ms);
  const p = (n: number, d = 2) => String(n).padStart(d, "0");
  return `${p(at.getUTCHours())}:${p(at.getUTCMinutes())}:${p(at.getUTCSeconds())}.${p(at.getUTCMilliseconds(), 3)}`;
}

function LiveTab({ t }: { t: number }) {
  const heard = Math.floor(t / EVENT_MS) + 1;
  const first = Math.max(0, heard - LIVE_ROWS);
  const since = (t % EVENT_MS) / EVENT_MS;
  return (
    <div className="k-fit">
      <div className="k-app" style={{ ["--w" as string]: 46, border: "1px solid var(--k-line)", borderRadius: "0.6em", overflow: "hidden" }}>
        <div className="k-bar" style={{ height: "2.75em", borderBottom: "1px solid var(--k-line)" }}>
          <span className="k-tab is-on">Live</span>
          <span className="k-chip" style={{ fontFamily: "var(--font-mono)" }}>
            orders, stock
          </span>
          <span style={{ flex: 1 }} />
          <span style={{ color: "var(--k-muted)", fontVariantNumeric: "tabular-nums" }}>{heard} events</span>
          <span className="k-badge is-success">
            <span className="k-dot" /> Listening
          </span>
        </div>
        <div className="k-grid" style={{ background: "var(--canvas)", height: `${2.3 + LIVE_ROWS * 2}em`, overflow: "hidden" }}>
          <div className="row head">
            <span className="cell" style={{ width: "8em" }}>received</span>
            <span className="cell" style={{ width: "6em" }}>channel</span>
            <span className="cell" style={{ width: "22em" }}>payload</span>
            <span className="cell num" style={{ width: "5em" }}>pid</span>
          </div>
          {Array.from({ length: heard - first }, (_, i) => {
            const n = first + i;
            const [channel, payload, pid] = EVENTS[n % EVENTS.length];
            const fresh = n === heard - 1;
            return (
              <div key={n} className="row" style={{ background: fresh ? `color-mix(in srgb, var(--selection) ${Math.round((1 - since) * 100)}%, transparent)` : undefined }}>
                <span className="cell" style={{ width: "8em" }}>{clock(n * 731)}</span>
                <span className="cell" style={{ width: "6em" }}>{channel}</span>
                <span className="cell" style={{ width: "22em", fontFamily: "var(--font-mono)", fontSize: "0.9em" }}>{payload}</span>
                <span className="cell num" style={{ width: "5em" }}>{pid}</span>
              </div>
            );
          })}
        </div>
      </div>
    </div>
  );
}
