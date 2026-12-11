import { useEffect, useRef, useState, type ReactNode } from "react";

// What keeps a connection safe, as one paragraph of phrases to pick. Each one's words come from the
// app or its decisions, as the Security page says them (security.astro, ADRs 0004, 0024, 0033, 0035).
// The next phrase comes up every 5 seconds, 9 after a click, while the section is on screen.

const SAMPLE_KEY = "SHA256:q8Xh2Wm0rJ4vPz1cN6tLs9yBd3eKfUo7aGiR5jTn2Hc";
const out = "m-0 rounded-[0.5em] border border-[var(--k-line)] bg-[var(--canvas)] px-[0.9em] py-[0.75em] font-mono text-[0.8em] leading-[1.6] whitespace-pre-wrap text-[var(--k-fg2)]";

const ITEMS: { phrase: string; title: string; text: string; demo: ReactNode }[] = [
  {
    phrase: "Keep passwords out of files.",
    title: "Windows Credential Manager",
    text: "Passwords, API tokens and SSH passphrases stay in Credential Manager, under your Windows account. A saved password is sent only to the host, port and user it was saved for.",
    demo: (
      <>
        <div className="k-tree-row" style={{ height: "auto", padding: "0.8em", border: "1px solid var(--k-line)", borderRadius: "0.5em", background: "var(--canvas)", display: "block" }}>
          <div style={{ fontWeight: 600 }}>Generic Credentials</div>
          <div style={{ marginTop: "0.5em", fontFamily: "var(--font-mono)", fontSize: "0.85em", color: "var(--k-fg2)" }}>connection/&lt;id&gt;/password.Kemable</div>
          <div style={{ marginTop: "0.25em", fontFamily: "var(--font-mono)", fontSize: "0.85em", color: "var(--k-fg2)" }}>connection/&lt;id&gt;/password-for.Kemable</div>
        </div>
        <pre className={out}>{"host, port or user changed:\nthe password is asked again, never sent somewhere new"}</pre>
      </>
    ),
  },
  {
    phrase: "Check the SSH host key.",
    title: "Known hosts",
    text: "A server seen for the first time shows its key and waits for you to trust it. A server whose key has changed is refused, as ssh refuses it.",
    demo: (
      <div style={{ padding: "0.9em", borderRadius: "0.5em", background: "var(--warning-soft)", color: "var(--k-fg)" }}>
        <div style={{ fontWeight: 600, color: "var(--warning)" }}>bastion.example.com is not a known SSH server</div>
        <div style={{ marginTop: "0.4em", color: "var(--k-fg2)" }}>
          Its key is <span style={{ fontFamily: "var(--font-mono)", fontSize: "0.9em", wordBreak: "break-all" }}>{SAMPLE_KEY}</span>. Trust it only if your server's administrator gives the same fingerprint.
        </div>
        <span className="k-btn" style={{ marginTop: "0.8em" }}>
          Trust this key
        </span>
      </div>
    ),
  },
  {
    phrase: "Go through your proxy.",
    title: "HTTP proxies",
    text: "Every database link, the SSH server and Supabase Realtime go through the proxy ALL_PROXY or HTTPS_PROXY names, except the hosts NO_PROXY lists.",
    demo: <pre className={out}>{"HTTPS_PROXY=http://proxy.corp:3128\nNO_PROXY=localhost,.internal\n\nPostgreSQL  → proxy.corp:3128 → db.example.com:5432\nPostgreSQL  → db.internal:5432 (NO_PROXY)"}</pre>,
  },
  {
    phrase: "See the SQL before it runs.",
    title: "Changes are shown first",
    text: "Edits, imports, drops and truncates show the exact statements before you confirm. Saving edits is all or nothing.",
    demo: (
      <div className="k-dialog" style={{ fontSize: "1em" }}>
        <div style={{ padding: "0.8em 1em", fontWeight: 600, borderBottom: "1px solid var(--k-line)" }}>Save 3 changes</div>
        <div style={{ padding: "0.8em 1em" }}>
          <pre className={out}>{`UPDATE "main"."orders" SET "status" = 'delivered' WHERE "id" = 3;\nUPDATE "main"."orders" SET "quantity" = 3 WHERE "id" = 5;\nUPDATE "main"."orders" SET "status" = 'paid' WHERE "id" = 9;`}</pre>
        </div>
      </div>
    ),
  },
  {
    phrase: "Never cancel a write at the row cap.",
    title: "A safe row limit",
    text: "A plain query stops at the limit on the server. A statement that may write is read to its end, the rows past the limit dropped, so its work is never rolled back.",
    demo: (
      <>
        <div style={{ display: "flex", alignItems: "center", gap: "0.8em" }}>
          <span className="k-badge is-warning">
            <span className="k-dot" /> Stopped at 1,000 rows
          </span>
          <span style={{ color: "var(--k-muted)" }}>Fetch all</span>
        </div>
        <pre className={out}>{"insert into audit select … returning *\n→ every row inserted, 1,000 shown"}</pre>
      </>
    ),
  },
  {
    phrase: "Send nothing about you.",
    title: "No telemetry",
    text: "No account, no server of its own, no usage statistics or crash reports. Its one request of its own is the update check at launch, which you can turn off.",
    demo: (
      <div style={{ display: "flex", alignItems: "center", justifyContent: "space-between", padding: "0.9em", border: "1px solid var(--k-line)", borderRadius: "0.5em", background: "var(--canvas)" }}>
        <span>
          <b style={{ display: "block" }}>Check for updates at launch</b>
          <span style={{ color: "var(--k-muted)", fontSize: "0.9em" }}>Settings › Updates</span>
        </span>
        <span aria-hidden="true" style={{ width: "2.4em", height: "1.3em", borderRadius: "1em", background: "var(--k-accent)", position: "relative" }}>
          <span style={{ position: "absolute", right: "0.2em", top: "0.2em", width: "0.9em", height: "0.9em", borderRadius: "50%", background: "var(--k-on-accent)" }} />
        </span>
      </div>
    ),
  },
];

export default function SafeDemo() {
  const [k, setK] = useState(0);
  const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
  const visible = useRef(false);
  const box = useRef<HTMLDivElement>(null);

  function show(i: number, auto: boolean) {
    setK(i);
    clearTimeout(timer.current);
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    timer.current = setTimeout(() => (visible.current ? show((i + 1) % ITEMS.length, true) : show(i, true)), auto ? 5000 : 9000);
  }

  useEffect(() => {
    const seen = new IntersectionObserver(([entry]) => (visible.current = entry.isIntersecting), { threshold: 0.3 });
    if (box.current) seen.observe(box.current);
    show(0, true);
    return () => {
      clearTimeout(timer.current);
      seen.disconnect();
    };
  }, []);

  const item = ITEMS[k];
  return (
    <div ref={box} className="grid items-center gap-14 lg:grid-cols-2">
      <div>
        <h2 className="m-0 text-[clamp(30px,4vw,42px)] font-semibold leading-[1.08] tracking-[-0.035em]">
          Connect to production.
          <span className="block text-fg3">Sleep fine.</span>
        </h2>
        <p className="mt-8 mb-0 text-[22px] leading-[1.55] font-medium text-fg3/50">
          {ITEMS.map((it, i) => (
            <span key={it.phrase}>
              <button
                type="button"
                aria-pressed={i === k}
                onClick={() => show(i, false)}
                className="m-0 inline cursor-pointer rounded border-0 bg-transparent p-0 text-left font-[inherit] leading-[inherit] text-inherit transition-colors duration-300 hover:text-fg2 aria-pressed:text-fg"
              >
                {it.phrase}
              </button>{" "}
            </span>
          ))}
        </p>
        <div className="mt-8 min-h-28 border-t border-line pt-6" aria-live="polite">
          <p className="eyebrow m-0 text-ember">{item.title}</p>
          <p className="mt-2.5 mb-0 max-w-136 text-base text-fg3">{item.text}</p>
        </div>
      </div>
      <div className="frame">
        <div className="k-fit">
          <div className="k-app" style={{ ["--w" as string]: 32, padding: "1.4em", minHeight: "17em", display: "flex", flexDirection: "column", justifyContent: "center", gap: "0.8em", fontSize: "calc(100cqw / 32 * 0.875)" }} aria-hidden="true">
            {item.demo}
          </div>
        </div>
      </div>
    </div>
  );
}
