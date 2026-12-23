// Color vision (Settings › Accessibility): palettes for deuteranopia, protanopia and tritanopia.
// The mode is an attribute on <html> (data-cvd); cvd.css redefines the color tokens under it and
// adds a shape or a word wherever color alone said something. Pictures drawn in code (3D views,
// SVG charts) ask cvdColor() for their colors. Saved in the app's preferences
// (/api/app/prefs color_vision), so it's the same on this computer and the phone; a copy in
// localStorage puts it on before the first paint.
import { useSyncExternalStore } from "react";
import { tr } from "./i18n";

export const CVD_MODES = ["normal", "deuteranopia", "protanopia", "tritanopia"] as const;
export type Cvd = (typeof CVD_MODES)[number];

/** What a color means, for pictures drawn in code. Text colors live in cvd.css. */
export type CvdKey = "good" | "bad" | "warn" | "info" | "trap" | "t" | "ct" | "win" | "loss" | "draw" | "kill" | "fall" | "heal" | "hurt";

// Each mode's colors (checked with Machado 2009 simulation: the pairs that mean opposite things
// are far apart as that eye sees them; scripts/cvd-check.mjs). Fills on the dark panels
// reach 3:1; text tokens in cvd.css reach 4.5:1 on every panel.
const BLUE_ORANGE: Record<CvdKey, string> = {
  good: "#56b4e9", bad: "#e69f00", warn: "#f0e442", info: "#d8ded3", trap: "#cc79a7",
  t: "#e8a33a", ct: "#56b4e9", win: "#6fb0f0", loss: "#d98a2b", draw: "#9aa48c",
  kill: "#e69f00", fall: "#cc79a7", heal: "#56b4e9", hurt: "#e69f00",
};
const PAL: Record<Exclude<Cvd, "normal">, Record<CvdKey, string>> = {
  deuteranopia: BLUE_ORANGE,
  protanopia: { ...BLUE_ORANGE, bad: "#e8a400", t: "#e8ab3a", loss: "#d9962b", kill: "#e8a400", hurt: "#e8a400" },
  tritanopia: {
    good: "#2ec4b6", bad: "#f06060", warn: "#f2f0c0", info: "#d8ded3", trap: "#c9a0ff",
    t: "#f08a7a", ct: "#2ec4b6", win: "#3fbfb0", loss: "#f07068", draw: "#9aa48c",
    kill: "#f06060", fall: "#d8ded3", heal: "#2ec4b6", hurt: "#f06060",
  },
};
/** Each mode's colors, for legends that name them: common:cvdColor.<word> in the app's language */
const WORDS: Record<Exclude<Cvd, "normal">, Record<"good" | "bad" | "mid" | "trap" | "t" | "ct" | "kill" | "fall", string>> = {
  deuteranopia: { good: "blue", bad: "orange", mid: "yellow", trap: "purple", t: "orange", ct: "blue", kill: "orange", fall: "purple" },
  protanopia: { good: "blue", bad: "orange", mid: "yellow", trap: "purple", t: "orange", ct: "blue", kill: "orange", fall: "purple" },
  tritanopia: { good: "teal", bad: "red", mid: "pale", trap: "violet", t: "red", ct: "teal", kill: "red", fall: "white" },
};
/** A legend that names colors: its "_cvd" text in a color vision mode, which names that mode's */
export const cvdKey = (key: string, mode: Cvd = cvdMode()) => (mode === "normal" ? key : `${key}_cvd`);
/** The color words for a "_cvd" text ({{good}}, {{Good}}, {{bad}}, {{t}}, {{ct}}, {{kill}}, ...) */
export function cvdWords(mode: Cvd = cvdMode()): Record<string, string> {
  if (mode === "normal") return {};
  const w: Record<string, string> = {};
  for (const [k, v] of Object.entries(WORDS[mode])) {
    const word = tr(`common:cvdColor.${v}`);
    w[k] = word;
    w[k[0].toUpperCase() + k.slice(1)] = word.charAt(0).toLocaleUpperCase() + word.slice(1);
  }
  return w;
}

const KEY = "ls.cvd";
const listeners = new Set<() => void>();

function saved(): Cvd {
  try {
    const v = localStorage.getItem(KEY);
    return (CVD_MODES as readonly string[]).includes(v ?? "") ? (v as Cvd) : "normal";
  } catch {
    return "normal";
  }
}

/** The mode now (what <html> has) */
export function cvdMode(): Cvd {
  const v = typeof document === "undefined" ? null : document.documentElement.dataset.cvd;
  return (CVD_MODES as readonly string[]).includes(v ?? "") ? (v as Cvd) : "normal";
}

/** Puts a mode on (or "normal" off) and tells the pictures drawn in code to redraw. */
export function applyCvd(m: Cvd | string | null | undefined) {
  const mode: Cvd = (CVD_MODES as readonly string[]).includes(m ?? "") ? (m as Cvd) : "normal";
  const html = document.documentElement;
  if (mode === "normal") delete html.dataset.cvd;
  else html.dataset.cvd = mode;
  try {
    localStorage.setItem(KEY, mode);
  } catch {
    /* private window */
  }
  listeners.forEach((f) => f());
}

/** At start: the copy from last time, before the first paint */
export function applySavedCvd() {
  applyCvd(saved());
}

/** The mode, and a redraw when it changes */
export function useCvd(): Cvd {
  return useSyncExternalStore(
    (f) => (listeners.add(f), () => void listeners.delete(f)),
    cvdMode,
    () => "normal" as Cvd,
  );
}

/** A color for something drawn in code: this mode's, or the picture's own when the mode is off. */
export function cvdColor(key: CvdKey, normal: string, mode: Cvd = cvdMode()): string {
  return mode === "normal" ? normal : PAL[mode][key];
}

/** A scale from good (0) to bad (1) for heat and knowledge maps: the picture's own when the mode
 *  is off (null), else one that stays readable for that eye (lightness changes along it too). */
export function cvdRamp(t: number, mode: Cvd = cvdMode()): string | null {
  if (mode === "normal") return null;
  const x = Math.max(0, Math.min(1, t));
  // blue -> pale -> orange, or teal -> pale -> red
  const [a, m, b] = mode === "tritanopia" ? [[46, 196, 182], [236, 232, 214], [240, 96, 96]] : [[86, 180, 233], [240, 228, 180], [230, 140, 0]];
  const [p, q, k] = x < 0.5 ? [a, m, x * 2] : [m, b, (x - 0.5) * 2];
  const c = p.map((v, i) => Math.round(v + (q[i] - v) * k));
  return `#${c.map((v) => v.toString(16).padStart(2, "0")).join("")}`;
}

/** Whether a mode is on (shapes and words are added where color alone said something) */
export const cvdOn = (mode: Cvd = cvdMode()) => mode !== "normal";
