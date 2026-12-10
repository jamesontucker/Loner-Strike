// The clan sites' shared parts (mockups v6 02-04): the customizer's defaults, the theme colors,
// the banner with its posing players and the clan logo, the site's nav, blocks and hit counter.
import { useEffect, useState, type CSSProperties, type ReactNode } from "react";
import { fmtDate } from "../../../i18n";
import { Crest, clanLogo, hash } from "../art";
import { modelOf } from "../models";
import { seasonMonday, weeksOf } from "../weekKit";
import type { Career as CareerData, Clan, Clock, Night } from "../types";
import type { SiteBlock, SiteCustom } from "./types-site";
import type { When } from "./types";

export const THEMES = ["camo", "chrome", "inferno", "plasma", "desert", "carbon"] as const;
/** each theme's base and glow (the customizer's cards, the custom color choices) */
export const THEME_COLORS: Record<string, [string, string]> = { camo: ["#3b4a2a", "#b8c46a"], chrome: ["#1e3350", "#8fb8e8"], inferno: ["#4a1414", "#e04a3a"], plasma: ["#3a2a52", "#c08aff"], desert: ["#4a3a1a", "#ffb040"], carbon: ["#2a2a2a", "#e0e0e0"] };
export const BLOCKS = ["nextMatch", "shoutbox", "server", "poll", "sponsors", "online", "music"];
export const COUNTERS = ["lcd", "odometer", "flames", "hidden"];
/** the left column's blocks (the rest sit on the right), each column in the customizer's order */
export const LEFT_BLOCKS = ["nextMatch", "server", "poll", "online"];

/** The customizer's values with site.rs set_custom's defaults filled in (a fresh career has none;
 *  a file upload before the first save leaves only its own field) */
export function normCustom(raw: Partial<SiteCustom> | null | undefined): SiteCustom {
  const r = raw ?? {};
  const blocks: SiteBlock[] = [];
  for (const b of r.blocks ?? []) if (BLOCKS.includes(b.id) && !blocks.some((x) => x.id === b.id)) blocks.push({ id: b.id, on: b.on !== false });
  for (const id of BLOCKS) if (!blocks.some((x) => x.id === id)) blocks.push({ id, on: id !== "online" && id !== "music" });
  const m: Partial<SiteCustom["music"]> = r.music ?? {};
  return {
    theme: THEMES.includes(r.theme as never) ? r.theme! : "camo",
    fromLogo: r.fromLogo ?? true,
    colors: (r.colors ?? []).filter((c) => /^#[0-9a-f]{6}$/i.test(c)).slice(0, 3),
    poses: (r.poses ?? []).slice(0, 5),
    image: r.image ?? "",
    title: r.title ?? "",
    slogan: r.slogan ?? "",
    blocks,
    welcome: r.welcome ?? "",
    music: { file: m.file ?? null, title: m.title ?? null, on: m.on ?? false, autoplay: m.autoplay ?? false, lofi: m.lofi ?? true, mono: m.mono ?? true, volume: m.volume ?? 30 },
    logoAvatars: r.logoAvatars ?? true,
    counter: COUNTERS.includes(r.counter ?? "") ? r.counter! : "lcd",
  };
}

const lum = (hex: string) => {
  const n = parseInt(hex.slice(1), 16);
  const [r, g, b] = [(n >> 16) & 255, (n >> 8) & 255, n & 255].map((v) => v / 255);
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
};
/** the logo's colors, brightest first (the swatches "From the clan logo" uses) */
export function logoColors(clan: Clan): string[] {
  const L = clanLogo(clan);
  return [...new Set([L.c1, L.c2, L.c3])].sort((a, b) => lum(b) - lum(a));
}

/** The page's colors over its theme: "From the clan logo" puts the logo's brightest color on the
 *  links and titles; Custom: 1 the glow, 2 the links, 3 the background */
export function themeStyle(cu: SiteCustom, clan: Clan): CSSProperties {
  const s: Record<string, string> = {};
  if (cu.fromLogo) {
    const lc = logoColors(clan)[0];
    if (lc && lum(lc) > 0.3) s["--lk"] = lc;
  } else {
    const [glow, link, base] = cu.colors;
    if (glow) s["--c2"] = glow;
    if (link) s["--lk"] = link;
    if (base) (s["--c1"] = base), (s["--bar1"] = `color-mix(in srgb, ${base} 70%, #fff 10%)`);
  }
  return s as CSSProperties;
}

// ---- the players' pictures, full length (siteFigure3d.ts, loaded on first use) ----------------------

const figures = new Map<string, Promise<string | null>>();
/** (one picture per person, drawn once at banner size: smaller places scale it down) */
function figureOf(model: string, game: string, gun: string) {
  const px = Math.min(2, Math.max(1, window.devicePixelRatio || 1));
  const key = `${model}|${game}|${gun}@${px}`;
  let p = figures.get(key);
  if (!p) {
    p = import("./siteFigure3d").then((m) => m.renderFigure(model, game, gun, Math.round(180 * px), Math.round(250 * px))).catch(() => null);
    figures.set(key, p);
  }
  return p;
}

/** a person's whole model as a picture URL (null until drawn, or where 3D can't draw) */
export function useFigure(id: string, game: string, gun: string) {
  const model = modelOf(id, game);
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    let live = true;
    setUrl(null);
    void figureOf(model, game, gun || "ak47").then((u) => live && setUrl(u));
    return () => {
      live = false;
    };
  }, [model, game, gun]);
  return url;
}

export function Figure({ id, game, gun, className = "", style }: { id: string; game: string; gun: string; className?: string; style?: CSSProperties; w?: number; h?: number }) {
  const url = useFigure(id, game, gun);
  return url ? <img className={className} style={style} src={url} alt="" draggable={false} data-figure={id} /> : null;
}

/** who poses in a banner: [id, gun] */
export type Pose = { id: string; gun: string };
const SPOTS: { side: "left" | "right"; at: string; r2?: boolean }[] = [
  { side: "left", at: "3%" },
  { side: "right", at: "4%" },
  { side: "left", at: "14%", r2: true },
  { side: "right", at: "15%", r2: true },
  { side: "left", at: "25%", r2: true },
];

/** The banner: the clan logo and title on a metal plate, the posing players (or your picture) */
export function Banner({ clan, game, title, slogan, poses, image, short, cable = true }: { clan: Clan; game: string; title: string; slogan: string; poses: Pose[]; image?: string; short?: boolean; cable?: boolean }) {
  return (
    <div className={`ms-ban${short ? " short" : ""}${image ? " pic" : ""}`} style={image ? { backgroundImage: `url("${image}")` } : undefined}>
      {cable && !short && !image && (
        <svg className="cable" viewBox="0 0 980 190" preserveAspectRatio="none" aria-hidden="true">
          <path d="M0 40 C120 60 140 150 260 170" stroke="#0a0b0c" strokeWidth="9" fill="none" />
          <path d="M0 40 C120 60 140 150 260 170" stroke="#3c4046" strokeWidth="3" fill="none" />
          <path d="M980 40 C860 60 840 150 720 170" stroke="#0a0b0c" strokeWidth="9" fill="none" />
          <path d="M980 40 C860 60 840 150 720 170" stroke="#3c4046" strokeWidth="3" fill="none" />
        </svg>
      )}
      {!short &&
        !image &&
        poses.slice(0, SPOTS.length).map((p, i) => {
          const s = SPOTS[i];
          return <Figure key={p.id} id={p.id} game={game} gun={p.gun} className={`ms-sold${s.side === "right" ? " flip" : ""}${s.r2 ? " r2" : ""}`} style={{ [s.side]: s.at }} />;
        })}
      <div className="ms-plate">
        <Crest clan={clan} size={short ? 50 : 66} />
        <span>
          <b>{title}</b>
          <small>{slogan}</small>
        </span>
      </div>
    </div>
  );
}

export function Bolts() {
  return (
    <>
      <span className="ms-bolt" style={{ left: -3, top: -3 }} />
      <span className="ms-bolt" style={{ right: -3, top: -3 }} />
    </>
  );
}

export function Blk({ title, children, id }: { title: ReactNode; children: ReactNode; id?: string }) {
  return (
    <section className="ms-blk" data-block={id}>
      <h5>{title}</h5>
      <div className="bd">{children}</div>
    </section>
  );
}

/** the hit counter in its style (hidden: none) */
export function Counter({ style, n }: { style: string; n: number }) {
  const digits = String(Math.max(0, Math.floor(n))).padStart(6, "0");
  if (style === "hidden") return null;
  if (style === "odometer")
    return (
      <span className="ms-hits odometer" data-counter="odometer" aria-label={digits}>
        {[...digits].map((d, i) => (
          <i key={i}>{d}</i>
        ))}
      </span>
    );
  return (
    <span className={`ms-hits ${style === "flames" ? "flames" : "lcd"}`} data-counter={style === "flames" ? "flames" : "lcd"}>
      {digits}
    </span>
  );
}

// ---- dates: the in-world calendar ------------------------------------------------------------------

/** the weekday of your match nights (Monday 0): your last night of the week */
export function matchDay(clock: Clock | undefined) {
  const days = (clock?.days?.length ? clock.days : [0, 3]).map((d) => (d + 6) % 7).sort((a, b) => a - b);
  return days[days.length - 1] ?? 6;
}
/** a season week's match day (posts and results carry the week) */
export function weekDate(season: string, year: number, week: number, clock: Clock | undefined, before = 0) {
  const mon = seasonMonday(season || "spring", year, Math.max(1, week));
  return new Date(mon.getFullYear(), mon.getMonth(), mon.getDate() + Math.max(0, matchDay(clock) - before), 21);
}
export const whenDate = (w: When | undefined, c: CareerData, clock: Clock | undefined) => (w ? weekDate(w.season, w.year, w.week, clock) : weekDate(c.season, c.year, c.week, clock));
/** a night's date: real time has its own, else its week (scrims the day before the match) */
export function nightDate(c: CareerData, n: Night, clock: Clock | undefined) {
  if (n.at) return new Date(n.at * 1000);
  const wi = weeksOf(c.nights).findIndex((w) => w.includes(n));
  return weekDate(c.season, c.year, wi + 1, clock, n.kind === "match" ? 0 : 1);
}
/** "Sun Mar 21, 2004" */
export const longDate = (d: Date) => fmtDate(d, { weekday: "short", month: "short", day: "numeric", year: "numeric" });
export const shortDate = (d: Date) => fmtDate(d, { month: "short", day: "numeric" });
export const timeText = (d: Date) => fmtDate(d, { hour: "numeric", minute: "2-digit" });

/** a web address part from a name */
export const slugOf = (name: string) => name.toLowerCase().replace(/[^a-z0-9]+/g, "") || "clan";
/** a stable pick from a seed */
export const pickOf = <T,>(seed: string, list: readonly T[]) => list[hash(seed) % list.length];
