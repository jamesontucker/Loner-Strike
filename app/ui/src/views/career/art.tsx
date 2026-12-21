// Clan crests drawn as SVG (crestArt.ts has the shapes, patterns and symbols). Every clan
// has one: its saved logo (the Clan tab's editor) or one picked from its name.
import { useId } from "react";
import { PATN, PICKED, SHP, SYM, SYM_ORDER, type Logo } from "./crestArt";

export type { Logo };

/** the mockup's string hash (FNV-1a, mixed): the same name, the same crest */
export function hash(s: string) {
  let h = 2166136261;
  for (const c of s) h = Math.imul(h ^ c.charCodeAt(0), 16777619) >>> 0;
  h ^= h >>> 13;
  return Math.imul(h, 0x5bd1e995) >>> 0;
}

/** the palette the editor offers */
export const COLORS = ["#e9e6d8", "#d9cf8d", "#e3b02b", "#e0912e", "#c2452d", "#7c2a2a", "#8fae4f", "#2f6b4f", "#4b93b8", "#24395c", "#1a2740", "#6b4a86", "#1d1f19"];
/** color sets that read well together (field, pattern, symbol) */
export const COMBOS: [string, string, string][] = [["#7c2a2a", "#541d1d", "#e9e6d8"], ["#1d1f19", "#2d3126", "#c2452d"], ["#2f6b4f", "#22513b", "#e9e6d8"], ["#24395c", "#4b93b8", "#e9e6d8"], ["#6b4a86", "#4d3463", "#d9cf8d"], ["#c2452d", "#8f3020", "#1d1f19"], ["#e0912e", "#b5701f", "#1d1f19"], ["#4b93b8", "#357292", "#1d1f19"], ["#e9e6d8", "#c9c5b0", "#24395c"], ["#1d1f19", "#333828", "#8fae4f"], ["#24395c", "#1a2740", "#d9cf8d"]];

const HEX = /^#[0-9a-f]{6}$/i;
/** a saved logo, if it's a whole one */
export function asLogo(v: unknown): Logo | null {
  if (!v || typeof v !== "object") return null;
  const l = v as Record<string, unknown>;
  const n = (k: string, max: number) => Number.isInteger(l[k]) && (l[k] as number) >= 0 && (l[k] as number) < max;
  if (!n("sh", SHP.length) || !n("pat", PATN.length) || !n("sym", SYM.length)) return null;
  if (![l.c1, l.c2, l.c3].every((c) => typeof c === "string" && HEX.test(c))) return null;
  return { sh: l.sh as number, pat: l.pat as number, sym: l.sym as number, c1: l.c1 as string, c2: l.c2 as string, c3: l.c3 as string };
}

/** the crest a clan gets from its name (or id): shape, pattern, symbol and a color set */
export function logoFor(seed: string, colors?: string[]): Logo {
  const h = hash(seed);
  const c = colors && colors.length === 3 && colors.every((x) => HEX.test(x)) ? (colors as [string, string, string]) : COMBOS[(h >>> 3) % COMBOS.length];
  // (the letters symbol is the editor's choice only: the picked ones are pictures, the first PICKED
  // so a name keeps the crest it had before 2.0's symbols)
  return { sh: (h >>> 7) % SHP.length, pat: (h >>> 11) % PATN.length, sym: (h >>> 15) % PICKED, c1: c[0], c2: c[1], c3: c[2] };
}

/** a random logo (the editor's Surprise me) */
export function surprise(): Logo {
  const r = (n: number) => Math.floor(Math.random() * n);
  const c = COMBOS[r(COMBOS.length)];
  const pics = SYM_ORDER.filter((i) => SYM[i][0] !== "letters");
  return { sh: r(SHP.length), pat: r(PATN.length), sym: pics[r(pics.length)], c1: c[0], c2: c[1], c3: c[2] };
}

/** a clan's tag from its name, when it has none (the mockup's tagOf) */
export const tagOf = (name: string) => {
  const w = name.replace(/[^A-Za-z0-9 ]/g, "").split(" ").filter(Boolean);
  return w.length > 1 ? w.map((x) => x[0]).join("").slice(0, 3) : name.slice(0, 3);
};

/** a clan as the page has it: the saved logo, else one from its name */
export function clanLogo(clan: { id?: string; name: string; colors?: string[]; logo?: unknown }): Logo {
  return asLogo(clan.logo) ?? logoFor(clan.name || clan.id || "?", clan.colors);
}

/** A logo that's safe to put in markup: a whole, valid one (#rrggbb colors, indexes in range),
 *  else the stand-in crest. Every string-built crest goes through it (an imported career, roster
 *  or shared file could carry anything). */
export function safeLogo(L: unknown): Logo {
  return asLogo(L) ?? logoFor("?");
}

/** text for SVG/HTML markup: escaped, no control characters */
export const escMarkup = (s: string) => String(s ?? "").replace(/[\u0000-\u001f\u007f]/g, "").replace(/[&<>"']/g, (ch) => ({ "&": "&amp;", "<": "&lt;", ">": "&gt;", '"': "&quot;", "'": "&#39;" })[ch]!);

/** an id for markup (clip paths, filters): letters and digits only */
export const safeId = (s: string) => String(s ?? "").replace(/[^a-zA-Z0-9]/g, "") || "c";

/** The inner SVG markup of a crest (also for a picture file: the spray and the jersey patch). */
export function crestSvg(raw: Logo, tag: string, clipRaw: string): string {
  const L = safeLogo(raw);
  const clip = safeId(clipRaw);
  const sh = SHP[L.sh] ?? SHP[0];
  const sy = SYM[L.sym] ?? SYM[0];
  const esc = escMarkup;
  const t = [...String(tag ?? "").replace(/[\u0000-\u001f\u007f]/g, "")].slice(0, 4).join("");
  const sym =
    sy[0] === "letters"
      ? `<text x="50" y="${t.length > 2 ? 61 : 64}" text-anchor="middle" font-family="Big Shoulders Stencil Display,Impact,sans-serif" font-weight="800" font-size="${[46, 46, 42, 32, 26][t.length] ?? 26}"${t.length > 3 ? ' textLength="58"' : ""} fill="${L.c3}">${esc(t)}</text>`
      : sy[1].replace(/"N"/g, `"${L.c1}"`).replace(/"F"/g, `"${L.c3}"`);
  const y = L.sh === 4 ? 44 : L.sh === 0 || L.sh === 7 ? 47 : 50;
  return `<clipPath id="${clip}"><path d="${sh}"/></clipPath><g clip-path="url(#${clip})"><rect width="100" height="100" fill="${L.c1}"/><g fill="${L.c2}">${PATN[L.pat] ?? ""}</g></g><path d="${sh}" fill="none" stroke="#15180f" stroke-width="2.5"/><g transform="translate(50 49) scale(.91) translate(-50 -50)"><path d="${sh}" fill="none" stroke="${L.c3}" stroke-width="3.5"/></g><g fill="${L.c3}" transform="translate(50 ${y}) scale(${L.sh === 2 ? 0.62 : 0.76}) translate(-50 -50)">${sym}</g>`;
}

/** A whole SVG file of a crest (size x size, transparent around the shape). */
export function crestFile(L: Logo, tag: string, size = 512) {
  return `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 100 100" width="${size}" height="${size}">${crestSvg(L, tag, "c")}</svg>`;
}

/** A crest as a PNG (transparent background): the logo the Skin Studio puts on the players'
 *  models and the clan's spray picture. */
export async function crestPng(L: Logo, tag: string, size = 512): Promise<Blob> {
  const url = URL.createObjectURL(new Blob([crestFile(L, tag, size)], { type: "image/svg+xml" }));
  try {
    const img = new Image();
    img.src = url;
    await img.decode();
    const cv = document.createElement("canvas");
    cv.width = cv.height = size;
    cv.getContext("2d")!.drawImage(img, 0, 0, size, size);
    return await new Promise<Blob>((done, fail) => cv.toBlob((b) => (b ? done(b) : fail(new Error("png"))), "image/png"));
  } finally {
    URL.revokeObjectURL(url);
  }
}

/** A clan's crest. */
export function Crest({ clan, logo, tag, size = 46, className = "", title }: { clan?: { id?: string; name: string; tag?: string; colors?: string[]; logo?: unknown }; logo?: Logo; tag?: string; size?: number; className?: string; title?: string }) {
  const clip = `cr${useId().replace(/[^a-zA-Z0-9]/g, "")}`;
  const L = logo ?? (clan ? clanLogo(clan) : logoFor("?"));
  const t = tag ?? clan?.tag ?? tagOf(clan?.name ?? "");
  return (
    <svg className={`career-crest ${className}`} viewBox="0 0 100 100" width={size} height={size} role={title ? "img" : undefined} aria-label={title} aria-hidden={title ? undefined : true} dangerouslySetInnerHTML={{ __html: (title ? `<title>${escMarkup(title)}</title>` : "") + crestSvg(L, t, clip) }} />
  );
}
