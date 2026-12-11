import { useEffect, useRef, useState } from "react";

// The hero: Kemable's window, rebuilt, running the query of the measured demo. Its times are
// real (seo.ts's FAQ, docs/roadmap.md): 2,000,000 rows streamed in 1.07 s and sorted by a number
// in 0.13 s. They play at their real speed. Before it hydrates, and with reduced motion, the
// window stands at the end of the run.

const TOTAL = 2_000_000;
const STREAM_MS = 1070;
const SORT_MS = 130;
const ROWS = 19;

// The timeline of one loop, in ms; each stage owns one of the buttons under the window.
const STAGE_MS = 4200;
const RUN_AT = 700;
const SORT_AT = 2 * STAGE_MS + 900;
const LOOP_MS = 3 * STAGE_MS;

const STAGES: [string, string][] = [
  ["Run", "Rows stream in while the query runs: 2,000,000 in 1.07 s."],
  ["Scroll", "Only the rows on screen are drawn, so the last row is as quick as the first."],
  ["Sort", "Click a header: 2,000,000 rows sorted by a number in 0.13 s."],
];

const fmt = new Intl.NumberFormat("en-US");

interface Frame {
  rows: number; // rows streamed so far
  top: number; // index of the first row on screen
  sorted: boolean;
  status: "idle" | "running" | "done" | "sorting" | "sorted";
}

function frameAt(t: number): Frame {
  if (t < RUN_AT) return { rows: 0, top: 0, sorted: false, status: "idle" };
  const streamed = Math.min(TOTAL, Math.round(((t - RUN_AT) / STREAM_MS) * TOTAL));
  if (t < RUN_AT + STREAM_MS) return { rows: streamed, top: 0, sorted: false, status: "running" };
  if (t < STAGE_MS) return { rows: TOTAL, top: 0, sorted: false, status: "done" };
  if (t < 2 * STAGE_MS) {
    // A flick of the wheel, then a long drag of the scroll bar to the end.
    const p = Math.min(1, (t - STAGE_MS - 300) / 2600);
    const eased = p <= 0 ? 0 : 1 - Math.pow(1 - p, 4);
    return { rows: TOTAL, top: Math.round(eased * (TOTAL - ROWS)), sorted: false, status: "done" };
  }
  if (t < SORT_AT) return { rows: TOTAL, top: TOTAL - ROWS, sorted: false, status: "done" };
  if (t < SORT_AT + SORT_MS) return { rows: TOTAL, top: TOTAL - ROWS, sorted: false, status: "sorting" };
  return { rows: TOTAL, top: 0, sorted: true, status: "sorted" };
}

const END = frameAt(RUN_AT + STREAM_MS + 1);

export default function RunDemo() {
  const [frame, setFrame] = useState<Frame>(END);
  const [clock, setClock] = useState(-1);
  const box = useRef<HTMLDivElement>(null);
  const time = useRef(0);
  const visible = useRef(false);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const seen = new IntersectionObserver(([entry]) => (visible.current = entry.isIntersecting), { threshold: 0.3 });
    if (box.current) seen.observe(box.current);
    let raf = 0;
    let last = performance.now();
    const loop = (now: number) => {
      if (visible.current) {
        time.current = (time.current + Math.min(100, now - last)) % LOOP_MS;
        setFrame(frameAt(time.current));
        setClock(time.current);
      }
      last = now;
      raf = requestAnimationFrame(loop);
    };
    raf = requestAnimationFrame(loop);
    return () => {
      cancelAnimationFrame(raf);
      seen.disconnect();
    };
  }, []);

  const stage = clock < 0 ? -1 : Math.floor(clock / STAGE_MS);
  const shown = Math.max(0, Math.min(ROWS, frame.rows - frame.top));
  const value = (i: number) => (frame.sorted ? TOTAL - i : i + 1);
  const thumb = frame.rows ? Math.min(1, frame.top / Math.max(1, frame.rows - ROWS)) : 0;

  return (
    <div ref={box}>
      <div className="frame">
        <div className="k-fit">
          <div className="k-app k-window" role="img" aria-label="Kemable runs a query that returns two million rows, scrolls to the last one and sorts them">
            <TitleBar />
            <div style={{ display: "grid", gridTemplateColumns: "16.25em minmax(0, 1fr)", minHeight: 0 }}>
              <Sidebar />
              <div style={{ display: "grid", gridTemplateRows: "2.75em 10.5em 2.75em minmax(0, 1fr)", minHeight: 0, background: "var(--canvas)" }}>
                <div className="k-bar" style={{ borderBottom: "1px solid var(--k-line)", background: "var(--chrome)" }}>
                  <span className="k-tab is-on">
                    <FileIcon /> Query 1
                  </span>
                  <span className="k-tab">
                    <TableIcon /> orders <span style={{ color: "var(--k-muted)", fontWeight: 400 }}>300,000</span>
                  </span>
                  <span style={{ flex: 1 }} />
                  <span className={`k-btn is-primary${frame.status === "running" ? " is-off" : ""}`}>▶ Run</span>
                  <span className={`k-btn${frame.status === "running" ? "" : " is-off"}`}>■ Stop</span>
                  <span className="k-btn" style={{ fontWeight: 500 }}>
                    No limit ⌄
                  </span>
                </div>
                <div className="k-code" style={{ padding: "0.6em 0" }}>
                  <div style={{ background: "var(--statement)" }}>
                    <span className="ln">1</span>
                    <span className="kw">with recursive</span> c(x) <span className="kw">as</span> (<span className="kw">select</span> <span className="nu">1</span> <span className="kw">union all select</span> x + <span className="nu">1</span> <span className="kw">from</span> c <span className="kw">limit</span> <span className="nu">2000000</span>)
                  </div>
                  <div style={{ background: "var(--statement)" }}>
                    <span className="ln">2</span>
                    <span className="kw">select</span> x, x * <span className="nu">2</span> <span className="kw">as</span> doubled, <span className="st">'row '</span> || x <span className="kw">as</span> label <span className="kw">from</span> c
                  </div>
                </div>
                <div className="k-bar" style={{ borderTop: "1px solid var(--k-line)", borderBottom: "1px solid var(--k-line)", gap: "1.5em" }}>
                  <span style={{ fontWeight: 600 }}>
                    Result 1 <span style={{ color: "var(--k-muted)", fontWeight: 400 }}>{frame.rows ? fmt.format(frame.rows) : ""}</span>
                  </span>
                  <span style={{ color: "var(--k-muted)" }}>Messages</span>
                  <span style={{ flex: 1 }} />
                  <span style={{ color: "var(--k-muted)" }}>Filter</span>
                </div>
                <div className="k-grid" style={{ position: "relative", overflow: "hidden" }}>
                  <div className="row head">
                    <span className="cell rn" style={{ width: "5.6em" }} />
                    <span className="cell" style={{ width: "6.4em" }}>
                      x{frame.sorted && <span style={{ marginLeft: "auto", color: "var(--k-fg)" }}>↓</span>}
                    </span>
                    <span className="cell" style={{ width: "6em" }}>
                      doubled
                    </span>
                    <span className="cell" style={{ width: "8em" }}>
                      label
                    </span>
                  </div>
                  {Array.from({ length: shown }, (_, k) => {
                    const i = frame.top + k;
                    const x = value(i);
                    return (
                      <div className="row" key={k}>
                        <span className="cell rn" style={{ width: "5.6em" }}>
                          {fmt.format(i + 1)}
                        </span>
                        <span className="cell num" style={{ width: "6.4em" }}>
                          {x}
                        </span>
                        <span className="cell num" style={{ width: "6em" }}>
                          {x * 2}
                        </span>
                        <span className="cell" style={{ width: "8em" }}>
                          row {x}
                        </span>
                      </div>
                    );
                  })}
                  {frame.rows > 0 && (
                    // The track runs from under the header (2.3em) to the grid's bottom, 0.25em clear of
                    // each end, so the last row puts the thumb at the bottom.
                    <span
                      aria-hidden="true"
                      style={{ position: "absolute", right: "0.25em", top: `calc(2.55em + (100% - 5.2em) * ${thumb})`, width: "0.35em", height: "2.4em", borderRadius: "1em", background: "var(--k-faint)" }}
                    />
                  )}
                </div>
              </div>
            </div>
            <div className="k-bar" style={{ borderTop: "1px solid var(--k-line)", gap: "1.2em", fontSize: "0.8em", color: "var(--k-muted)" }}>
              <Status frame={frame} />
            </div>
          </div>
        </div>
      </div>

      <div className="mt-5 grid gap-2.5 sm:grid-cols-3" aria-hidden="true">
        {STAGES.map(([title, text], i) => (
          <div
            key={title}
            className={`relative overflow-hidden rounded-xl border px-4 pt-3.5 pb-4 text-left text-sm leading-snug transition-colors duration-300 ${i === stage ? "border-line-strong bg-canvas text-fg2" : "border-line text-fg3"}`}
          >
            <b className={`mb-0.5 block font-semibold ${i === stage ? "text-fg" : "text-fg2"}`}>
              <span className="mr-1.5 font-mono text-xs font-normal text-fg3">{i + 1}</span>
              {title}
            </b>
            {text}
            <span
              className="absolute bottom-0 left-0 h-0.5 w-full origin-left bg-ember"
              style={{ transform: `scaleX(${i === stage ? Math.min(1, (clock - i * STAGE_MS) / STAGE_MS) : 0})` }}
            />
          </div>
        ))}
      </div>
    </div>
  );
}

function Status({ frame }: { frame: Frame }) {
  switch (frame.status) {
    case "idle":
      return <span>Ready</span>;
    case "running":
      return (
        <>
          <span style={{ display: "inline-flex", alignItems: "center", gap: "0.5em", color: "var(--k-fg)", fontWeight: 600 }}>
            <span className="k-spin" /> Running…
          </span>
          <span>Ran 1 statement</span>
          <span>{fmt.format(frame.rows)} rows so far</span>
        </>
      );
    case "sorting":
      return (
        <>
          <span style={{ display: "inline-flex", alignItems: "center", gap: "0.5em", color: "var(--k-fg)", fontWeight: 600 }}>
            <span className="k-spin" /> Sorting…
          </span>
          <span>{fmt.format(TOTAL)} rows</span>
        </>
      );
    case "sorted":
      return (
        <>
          <span style={{ color: "var(--k-fg)" }}>0.13 s</span>
          <span>Sorted by x, descending</span>
          <span>{fmt.format(TOTAL)} rows</span>
        </>
      );
    default:
      return (
        <>
          <span style={{ color: "var(--k-fg)" }}>1.07 s</span>
          <span>Ran 1 statement</span>
          <span>{fmt.format(TOTAL)} rows</span>
        </>
      );
  }
}

function TitleBar() {
  return (
    <div className="k-bar" style={{ borderBottom: "1px solid var(--k-line)" }}>
      <img src="/app-icon.svg" alt="" width="18" height="18" style={{ width: "1.3em", height: "1.3em" }} />
      <span className="k-chip">
        <span className="k-dot" style={{ color: "var(--k-muted)" }} />
        <b>In memory</b> <span style={{ color: "var(--k-muted)" }}>SQLite 3.54.1</span>
      </span>
      <span style={{ flex: 1 }} />
      <span className="k-chip" style={{ width: "24em", color: "var(--k-faint)", background: "var(--chrome)" }}>
        Search connections and commands…
        <span className="k-keys" style={{ marginLeft: "auto" }}>
          <kbd>Ctrl</kbd>
          <kbd>K</kbd>
        </span>
      </span>
      <span style={{ flex: 1 }} />
      <span style={{ display: "inline-flex", gap: "2.2em", color: "var(--k-muted)", paddingRight: "0.6em" }} aria-hidden="true">
        <span>—</span>
        <span>▢</span>
        <span>✕</span>
      </span>
    </div>
  );
}

export function Sidebar() {
  return (
    <div className="k-side" style={{ padding: "0.75em 0.5em", gap: "0.6em" }}>
      <div style={{ display: "flex", padding: "0 0.25em" }}>
        <span className="k-label">Objects</span>
      </div>
      <span className="k-input">⌕ Filter objects</span>
      <div>
        <div className="k-tree-row">⌄ main</div>
        <div className="k-tree-row" style={{ paddingLeft: "1.6em" }}>
          ⌄ Tables <span className="k-count">3</span>
        </div>
        {["customers", "orders", "products"].map((name) => (
          <div key={name} className={`k-tree-row${name === "orders" ? " is-on" : ""}`} style={{ paddingLeft: "3.4em" }}>
            <TableIcon /> {name}
          </div>
        ))}
        <div className="k-tree-row" style={{ paddingLeft: "1.6em" }}>
          › Views <span className="k-count">1</span>
        </div>
      </div>
      <span style={{ flex: 1 }} />
      {[
        ["Queries", 0],
        ["SQL files", 0],
        ["History", 8],
      ].map(([name, n]) => (
        <div key={name} className="k-tree-row k-label" style={{ fontSize: "0.8em" }}>
          › {name} <span className="k-count">{n}</span>
        </div>
      ))}
    </div>
  );
}

export function TableIcon() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.2" style={{ width: "1em", height: "1em", flex: "none" }} aria-hidden="true">
      <rect x="1.5" y="2.5" width="13" height="11" rx="1.5" />
      <path d="M1.5 6.5h13M1.5 10h13M6 6.5v7" />
    </svg>
  );
}

function FileIcon() {
  return (
    <svg width="14" height="14" viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.2" style={{ width: "1em", height: "1em", flex: "none" }} aria-hidden="true">
      <path d="M4 1.5h5.5L13 5v9.5H4z" />
      <path d="M9.5 1.5V5H13" />
    </svg>
  );
}
