import { useEffect, useRef, useState } from "react";

// Ctrl+K, rebuilt: the commands and their keys are the app's own (ui/windows/src/App.svelte, the
// palette's list); the saved connections are examples. It types a few searches in turn, as a
// person would, and narrows the list as the app does.

interface Item {
  group: string;
  label: string;
  hint?: string;
  keys?: string[];
  dot?: string;
}

const ITEMS: Item[] = [
  { group: "Start", label: "New query tab", keys: ["Ctrl", "T"] },
  { group: "Start", label: "New Live tab", keys: ["Ctrl", "Alt", "L"] },
  { group: "Start", label: "New connection…", keys: ["Ctrl", "N"] },
  { group: "Start", label: "Open file…", keys: ["Ctrl", "O"] },
  { group: "Start", label: "Link a folder of .sql files…" },
  { group: "Saved connections", label: "Orders, production", hint: "PostgreSQL · db.internal", dot: "var(--conn-orange)" },
  { group: "Saved connections", label: "Orders, staging", hint: "PostgreSQL · localhost", dot: "var(--conn-green)" },
  { group: "Saved connections", label: "Cache", hint: "Redis · localhost", dot: "var(--conn-blue)" },
  { group: "Settings", label: "Settings…", keys: ["Ctrl", ","] },
  { group: "Settings", label: "Credential profiles…", hint: "A user and password for many connections" },
];

const SEARCHES = ["", "orders", "", "live", "", "sett"];

function matches(item: Item, query: string) {
  return item.label.toLowerCase().includes(query) || item.group.toLowerCase().includes(query);
}

export default function Palette() {
  const [query, setQuery] = useState("");
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let visible = false;
    let alive = true;
    const seen = new IntersectionObserver(([entry]) => (visible = entry.isIntersecting), { threshold: 0.3 });
    if (box.current) seen.observe(box.current);
    const wait = (ms: number) =>
      new Promise<void>((done) => {
        const step = () => (!alive ? undefined : visible ? setTimeout(done, ms) : setTimeout(step, 200));
        step();
      });
    (async () => {
      for (let n = 0; alive; n = (n + 1) % SEARCHES.length) {
        const word = SEARCHES[n];
        if (!word) {
          setQuery("");
          await wait(1600);
          continue;
        }
        for (let i = 1; i <= word.length && alive; i++) {
          setQuery(word.slice(0, i));
          await wait(110 + Math.random() * 90);
        }
        await wait(2200);
      }
    })();
    return () => {
      alive = false;
      seen.disconnect();
    };
  }, []);

  const shown = ITEMS.filter((item) => matches(item, query));
  const groups = [...new Set(shown.map((item) => item.group))];

  return (
    <div ref={box} className="k-fit">
      <div className="k-app k-dialog" style={{ ["--w" as string]: 36 }} role="img" aria-label="Kemable's command palette, opened with Ctrl+K, narrows its commands and saved connections as you type">
        <div className="k-bar" style={{ height: "3.4em", gap: "0.6em", borderBottom: "1px solid var(--k-line)", fontSize: "1em" }}>
          <span style={{ color: "var(--k-muted)" }}>⌕</span>
          <span style={{ color: query ? "var(--k-fg)" : "var(--k-faint)" }}>
            {query || "Type a command or search…"}
            {query && <span style={{ display: "inline-block", width: "1px", height: "1.1em", marginLeft: "1px", verticalAlign: "-0.15em", background: "var(--k-fg)" }} />}
          </span>
          <span className="k-keys" style={{ marginLeft: "auto" }}>
            <kbd>Esc</kbd>
          </span>
        </div>
        <div style={{ height: "21.5em", padding: "0.35em 0.4em", overflow: "hidden" }}>
          {groups.map((group) => (
            <div key={group}>
              <div style={{ padding: "0.7em 0.6em 0.35em", fontSize: "0.85em", fontWeight: 600, color: "var(--k-fg2)" }}>{group}</div>
              {shown
                .filter((item) => item.group === group)
                .map((item) => (
                  <div
                    key={item.label}
                    className="k-tree-row"
                    style={{ height: "2.3em", background: item === shown[0] ? "var(--selection)" : undefined, fontWeight: item === shown[0] ? 600 : 500 }}
                  >
                    {item.dot ? <span className="k-dot" style={{ color: item.dot }} /> : <span style={{ width: "0.5em" }} />}
                    {item.label}
                    {item.hint && <span style={{ color: "var(--k-muted)", fontWeight: 400, fontSize: "0.9em" }}>{item.hint}</span>}
                    {item.keys && (
                      <span className="k-keys" style={{ marginLeft: "auto" }}>
                        {item.keys.map((key) => (
                          <kbd key={key}>{key}</kbd>
                        ))}
                      </span>
                    )}
                  </div>
                ))}
            </div>
          ))}
        </div>
        <div className="k-bar" style={{ height: "2.6em", gap: "1em", borderTop: "1px solid var(--k-line)", color: "var(--k-muted)", fontSize: "0.8em" }}>
          <span className="k-keys">
            <kbd>↑</kbd>
            <kbd>↓</kbd>
          </span>
          to move
          <span className="k-keys">
            <kbd>↵</kbd>
          </span>
          to open
          <span className="k-keys">
            <kbd>Esc</kbd>
          </span>
          to close
        </div>
      </div>
    </div>
  );
}
