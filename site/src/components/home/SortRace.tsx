import { useEffect, useRef, useState } from "react";

// Sorting 2,000,000 rows held in the core, before and after the sort by keys: both measured in a
// release build by the same test (docs/roadmap.md, "Sorting a large result by one column in the
// core was slow"; ADR 0005, Order of the rows held). The bars run at real speed, side by side.
const RACES = [
  { by: "by a number", before: 1.7, now: 0.13 },
  { by: "by a time", before: 1.9, now: 0.13 },
  { by: "by a text", before: 5.8, now: 0.31 },
];
const LONGEST = Math.max(...RACES.map((race) => race.before));

export default function SortRace() {
  const [t, setT] = useState(LONGEST); // seconds since the start; the finished race before it plays
  const box = useRef<HTMLDivElement>(null);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    let raf = 0;
    const run = () => {
      cancelAnimationFrame(raf);
      const start = performance.now() + 300;
      const tick = (now: number) => {
        const s = Math.max(0, (now - start) / 1000);
        setT(Math.min(s, LONGEST));
        if (s < LONGEST) raf = requestAnimationFrame(tick);
      };
      raf = requestAnimationFrame(tick);
    };
    // Runs again each time the race comes back into view.
    const seen = new IntersectionObserver(([entry]) => entry.isIntersecting && run(), { threshold: 0.5 });
    if (box.current) seen.observe(box.current);
    return () => {
      cancelAnimationFrame(raf);
      seen.disconnect();
    };
  }, []);

  return (
    <div ref={box} className="flex flex-col gap-9" role="img" aria-label="Sorting 2,000,000 rows: by a number 1.7 s before, 0.13 s now; by a time 1.9 s before, 0.13 s now; by a text 5.8 s before, 0.31 s now">
      {RACES.map((race) => (
        <div key={race.by} aria-hidden="true">
          <p className="m-0 mb-3 text-[15px] font-medium text-fg">Sort 2,000,000 rows {race.by}</p>
          <Bar label="Kemable 0.1" seconds={race.now} t={t} hot />
          <Bar label="Before, same test" seconds={race.before} t={t} />
        </div>
      ))}
    </div>
  );
}

function Bar({ label, seconds, t, hot = false }: { label: string; seconds: number; t: number; hot?: boolean }) {
  const shown = Math.min(t, seconds);
  const done = t >= seconds;
  return (
    <div className="mt-2 grid grid-cols-[8.5rem_minmax(0,1fr)_3.5rem] items-center gap-3 text-[13px]">
      <span className={hot ? "text-fg2" : "text-fg3"}>{label}</span>
      <span className="h-2.5 overflow-hidden rounded-full bg-canvas">
        <span className={`block h-full rounded-full ${hot ? "bg-ember" : "bg-fg3/40"}`} style={{ width: `${(shown / LONGEST) * 100}%` }} />
      </span>
      <span className={`text-right font-mono tabular-nums ${done && hot ? "text-fg" : "text-fg3"}`}>{shown.toFixed(2)} s</span>
    </div>
  );
}
