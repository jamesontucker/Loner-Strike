// The abilities' pictures, and the few sliders each power has in plain words. Everything else
// about a power is under More (the same list editor Weapon Studio has).

import type { ReactNode } from "react";
import { behaviorDefault } from "../range/rules";
import { entries, getKv, joinEntries, setKv } from "../weapons/weaponsApi";
import { Slide } from "./parts";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

/** 24 x 24, drawn in lines. */
const ICONS: Record<string, ReactNode> = {
  dash: <path d="M3 8h7M2 12h9M3 16h7M12 5l7 7-7 7" />,
  double_jump: <path d="M6 12l6-6 6 6M6 19l6-6 6 6" />,
  jetpack: <path d="M9 14V6a3 3 0 0 1 6 0v8zM9 10H6v4h3M15 10h3v4h-3M10 17l-1 4M14 17l1 4M12 17v5" />,
  wall_climb: <path d="M18 3v18M18 8h3M18 14h3M15 6l-4 3 3 4-5 3 1 5M9 3.5a1.5 1.5 0 1 0 .1 0" />,
  speed: <path d="M13 2L5 13h6l-1 9 9-12h-6z" />,
  invisible: <path d="M3 3l18 18M6 7c-2 1.4-3.5 3.5-4 5 1.5 3.5 5 7 10 7 1.700 0 3.200-.4 4.5-1M10 5.200c.6-.1 1.300-.2 2-.2 5 0 8.5 3.5 10 7-.4 1-1.100 2.200-2 3.200" />,
  heal: <path d="M9 3h6v6h6v6h-6v6H9v-6H3V9h6z" />,
  aura: <path d="M12 8v8M8 12h8M12 2a10 10 0 1 0 .01 0M12 5.5a6.5 6.5 0 1 0 .01 0" />,
  shield: <path d="M12 2l8 3v6c0 5-3.5 8.5-8 11-4.5-2.5-8-6-8-11V5z" />,
  scream: <path d="M3 10v4h4l5 4V6L7 10zM15.5 9a4 4 0 0 1 0 6M18 6a8 8 0 0 1 0 12" />,
  freeze: <path d="M12 2v20M3.5 7l17 10M20.5 7l-17 10M9.5 3.5L12 6l2.5-2.5M9.5 20.5L12 18l2.5 2.5" />,
  slow: <path d="M6 2h12M6 22h12M7 2c0 5 5 6 5 10s-5 5-5 10M17 2c0 5-5 6-5 10s5 5 5 10" />,
  explode: <path d="M12 2l2 6 6-3-3 6 5 2-5 2 2 6-6-3-2 4-2-4-5 3 2-6-4-2 4-2-3-6 6 3z" />,
  knockback: <path d="M3 12h11M10 7l5 5-5 5M20 4v16" />,
  teleport: <path d="M4 18a8 3 0 1 0 16 0 8 3 0 1 0-16 0M12 3v11M8 8l4-5 4 5" />,
  own: <path d="M4 6h9M17 6h3M4 12h3M11 12h9M4 18h11M19 18h1M15 4v4M9 10v4M17 16v4" />,
};
const STAR = <path d="M12 2.5l2.900 6.300 6.800.7-5.100 4.600 1.5 6.800-6.100-3.5-6.100 3.5 1.5-6.800L2.300 9.5l6.800-.7z" />;

export function PowerIcon({ of }: { of: string }) {
  return (
    <svg className="cl-icon" viewBox="0 0 24 24" fill="none" stroke="currentColor" strokeWidth="2" strokeLinecap="round" strokeLinejoin="round" aria-hidden="true">
      {ICONS[of] ?? STAR}
    </svg>
  );
}

type Tune = { key: string; word: string; min: number; max: number; step: number; pct?: boolean; /** shown as a share of this */ of?: number; unit?: string };
const secs = (max = 15): Tune => ({ key: "time", word: "lasts", min: 0.5, max, step: 0.5, unit: "s" });
/** The sliders, by power. `word`: tune.<word>. */
const TUNES: Record<string, Tune[]> = {
  dash: [{ key: "force", word: "power", min: 200, max: 1500, step: 50 }, { key: "up", word: "lift", min: 0, max: 400, step: 20 }],
  double_jump: [{ key: "jumps", word: "jumps", min: 1, max: 5, step: 1 }, { key: "up", word: "height", min: 150, max: 600, step: 10 }],
  jetpack: [{ key: "force", word: "lift", min: 150, max: 800, step: 10 }, secs(10)],
  wall_climb: [{ key: "speed", word: "climb", min: 60, max: 400, step: 10 }],
  speed: [{ key: "factor", word: "speed", min: 1, max: 2.5, step: 0.05, pct: true }, secs(30)],
  invisible: [{ key: "alpha", word: "seen", min: 0, max: 1, step: 0.01, pct: true, of: 255 }, secs(30)],
  heal: [{ key: "hps", word: "hps", min: 1, max: 50, step: 1 }, secs(15)],
  aura: [{ key: "hps", word: "hps", min: 1, max: 50, step: 1 }, { key: "radius", word: "reach", min: 50, max: 800, step: 10 }, secs(30)],
  shield: [{ key: "block", word: "block", min: 0.1, max: 1, step: 0.05, pct: true }, secs(15)],
  scream: [{ key: "radius", word: "reach", min: 100, max: 800, step: 10 }, { key: "factor", word: "theirSpeed", min: 0, max: 0.9, step: 0.05, pct: true }, secs(8)],
  freeze: [secs(8)],
  slow: [{ key: "factor", word: "theirSpeed", min: 0.1, max: 0.9, step: 0.05, pct: true }, secs(15)],
  explode: [{ key: "damage", word: "damage", min: 5, max: 300, step: 5 }, { key: "radius", word: "reach", min: 50, max: 500, step: 10 }],
  knockback: [{ key: "force", word: "power", min: 100, max: 1500, step: 50 }, { key: "up", word: "lift", min: 0, max: 500, step: 10 }],
  power: [{ key: "mult", word: "times", min: 1, max: 5, step: 0.25, pct: true }, secs(30)],
  armor: [{ key: "amount", word: "armor", min: 5, max: 200, step: 5 }],
  burn: [{ key: "dps", word: "dps", min: 1, max: 50, step: 1 }, secs(15)],
  poison: [{ key: "dps", word: "dps", min: 1, max: 50, step: 1 }, secs(15)],
  gravity: [{ key: "value", word: "weight", min: 0.1, max: 2, step: 0.05, pct: true }, secs(30)],
};

/** An ability's sliders: its own numbers, changed in its behavior list. */
export function PowerSliders({ value, onChange }: { value: string; onChange: (v: string) => void }) {
  const list = entries(value);
  return (
    <>
      {list.map((e, i) =>
        (TUNES[e.word] ?? []).map((t) => {
          const set = getKv(e, t.key);
          const now = (set === "" ? (behaviorDefault(e.word, t.key) ?? t.min) : Number(set)) / (t.of ?? 1);
          const name = tx(`tune.${t.word}`);
          return (
            <Slide
              key={i + t.key}
              label={list.length > 1 ? tx("tuneOf", { power: tr(`weapons:bh.${e.word}`), what: name }) : name}
              // (what's written already always fits on the slider)
              value={t.of ? Math.round(now * 100) / 100 : now} min={Math.min(t.min, now)} max={Math.max(t.max, now)} step={t.step}
              scale={t.pct ? 100 : 1}
              unit={t.pct ? "%" : t.unit === "s" ? tx("seconds") : undefined}
              onChange={(v) => Number.isFinite(v) && onChange(joinEntries(list.map((x, j) => (j === i ? setKv(x, t.key, String(t.of ? Math.round(v * t.of) : v)) : x))))}
            />
          );
        }),
      )}
    </>
  );
}
