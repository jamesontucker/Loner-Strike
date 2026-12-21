// The badges of 2.0's leagues, cups and the World Cyber Gathering: crests made from the clan
// editor's own pieces (crestArt.ts), in colors that nod to the era's leagues and cups they parody
// (never a real logo's artwork). Found by the name the career shows; a name without one (a league
// of your own, a save from before 2.0's names) shows no badge.
import { crestFile, type Logo } from "./art";
import { symIndex } from "./crestArt";

type Badge = { logo: Logo; tag: string };

const L = (sh: number, pat: number, sym: string, c1: string, c2: string, c3: string): Logo => ({ sh, pat, sym: symIndex(sym), c1, c2, c3 });

/** each region's league by its short name (regions.rs `short`): its badge and its cup's */
const LEAGUES: Record<string, { full: string; badge: Badge; cup: Badge }> = {
  CXL: { full: "CXL – Cyberstrike Amateur League", badge: { logo: L(0, 3, "letters", "#24395c", "#c2452d", "#e9e6d8"), tag: "CXL" }, cup: { logo: L(0, 3, "trophy", "#24395c", "#c2452d", "#e9e6d8"), tag: "" } },
  EuroLeague: { full: "ClanHub EuroLeague", badge: { logo: L(1, 0, "star", "#24395c", "#1a2740", "#e3b02b"), tag: "" }, cup: { logo: L(1, 0, "trophy", "#24395c", "#1a2740", "#e3b02b"), tag: "" } },
  ECL: { full: "Eastern Cyber League", badge: { logo: L(5, 0, "letters", "#7c2a2a", "#541d1d", "#e9e6d8"), tag: "ECL" }, cup: { logo: L(5, 0, "trophy", "#7c2a2a", "#541d1d", "#e9e6d8"), tag: "" } },
  LLC: { full: "Liga Latina de Clanes", badge: { logo: L(2, 0, "sun", "#c2452d", "#8f3020", "#e3b02b"), tag: "" }, cup: { logo: L(2, 0, "trophy", "#c2452d", "#8f3020", "#e3b02b"), tag: "" } },
  "PC Bang": { full: "PC Bang Pro League", badge: { logo: L(3, 0, "monitor", "#6b4a86", "#4d3463", "#e9e6d8"), tag: "" }, cup: { logo: L(3, 0, "trophy", "#6b4a86", "#4d3463", "#e9e6d8"), tag: "" } },
  NetWeb: { full: "NetWeb Gaming League", badge: { logo: L(1, 0, "headset", "#e0912e", "#b5701f", "#1d1f19"), tag: "" }, cup: { logo: L(1, 0, "trophy", "#e0912e", "#b5701f", "#1d1f19"), tag: "" } },
  CFL: { full: "CyberFragger League", badge: { logo: L(4, 0, "letters", "#2f6b4f", "#22513b", "#e3b02b"), tag: "CFL" }, cup: { logo: L(4, 0, "trophy", "#2f6b4f", "#22513b", "#e3b02b"), tag: "" } },
};

/** the World Cyber Gathering and the weekend cups (cups.rs NAMES), by name */
const NAMED: Record<string, Badge> = {
  "World Cyber Gathering": { logo: L(6, 6, "globe", "#1a2740", "#24395c", "#e3b02b"), tag: "" },
  "Go4Frags Cup": { logo: L(6, 0, "four", "#e0912e", "#b5701f", "#1d1f19"), tag: "" },
  "ClanHub OpenCup": { logo: L(0, 0, "star", "#24395c", "#1a2740", "#e3b02b"), tag: "" },
  "QuackNet Sunday Cup": { logo: L(1, 0, "duck", "#4b93b8", "#357292", "#e3b02b"), tag: "" },
  "TeamFrag Ladder Cup": { logo: L(5, 0, "crosshair", "#1d1f19", "#2d3126", "#c2452d"), tag: "" },
  "LANfare Weekend": { logo: L(0, 0, "monitor", "#2f6b4f", "#22513b", "#e9e6d8"), tag: "" },
  "CXL Weekend Ladder": { logo: L(0, 3, "crosshair", "#24395c", "#c2452d", "#e9e6d8"), tag: "" },
  "DreamLAN Online Qualifier": { logo: L(1, 0, "moon", "#6b4a86", "#4d3463", "#e3b02b"), tag: "" },
  "ESWS Online Qualifier": { logo: L(6, 0, "bolt", "#c2452d", "#8f3020", "#e9e6d8"), tag: "" },
};

/** The badge for a league, division, cup or event name ("CXL Premier", "CXL Cup", "ClanHub
 *  EuroLeague", "World Cyber Gathering"), or null. */
export function badgeFor(name: string | undefined | null): Badge | null {
  const n = String(name ?? "").trim();
  if (!n) return null;
  if (NAMED[n]) return NAMED[n];
  for (const [short, l] of Object.entries(LEAGUES)) {
    if (n === l.full) return l.badge;
    if (n === `${short} Cup`) return l.cup;
    if (["Open", "Main", "Premier", "Invite"].some((d) => n === `${short} ${d}`)) return l.badge;
  }
  return null;
}

/** A league's, cup's or the World Cyber Gathering's badge, when the name has one. A picture (no
 *  text of its own beside the name it stands for: the name next to it says it). */
export function WorldBadge({ name, size = 28, className = "" }: { name: string | undefined | null; size?: number; className?: string }) {
  const b = badgeFor(name);
  if (!b) return null;
  const src = `data:image/svg+xml;charset=utf-8,${encodeURIComponent(crestFile(b.logo, b.tag, size * 2))}`;
  return <img className={`career-crest world-badge ${className}`} src={src} width={size} height={size} alt="" aria-hidden="true" data-badge={name ?? ""} />;
}

/** every badge, for the docs' and tests' sheet */
export const ALL_BADGES: [string, Badge][] = [...Object.entries(LEAGUES).flatMap(([short, l]): [string, Badge][] => [[l.full, l.badge], [`${short} Cup`, l.cup]]), ...Object.entries(NAMED)];
