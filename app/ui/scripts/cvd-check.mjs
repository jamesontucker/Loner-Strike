// Color vision modes (src/cvd.css, src/cvd.ts): each mode's colors checked as that eye sees them.
//   node scripts/cvd-check.mjs
// - text tokens (--ok, --warn, --weak, --danger, --t, --ct, --cvd-bad) reach WCAG AA 4.5:1 on
//   --bg, --panel and --panel-2; fills (--cvd-win, --cvd-loss, the 3D palette) 3:1 on --bg
// - the pairs that mean opposite things stay apart under Machado 2009 simulation of that mode
//   (CIE76 ΔE: 30 for good/bad, won/lost and T/CT; 12 for the "careful" pairs, which also get
//   a shape). The usual colors are checked for contrast only.
import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";

const here = (p) => fileURLToPath(new URL(p, import.meta.url));
const css = readFileSync(here("../src/cvd.css"), "utf8");
const ts = readFileSync(here("../src/cvd.ts"), "utf8");
const BGS = { "--bg": "#3e4637", "--panel": "#475240", "--panel-2": "#4e5b45" };
const M = {
  protanopia: [[0.152286, 1.052583, -0.204868], [0.114503, 0.786281, 0.099216], [-0.003882, -0.048116, 1.051998]],
  deuteranopia: [[0.367322, 0.860646, -0.227968], [0.280085, 0.672501, 0.047413], [-0.01182, 0.04294, 0.968881]],
  tritanopia: [[1.255528, -0.076749, -0.178779], [-0.078411, 0.930809, 0.147602], [0.004733, 0.691367, 0.3039]],
};
const hex = (h) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16) / 255);
const lin = (c) => (c <= 0.04045 ? c / 12.92 : ((c + 0.055) / 1.055) ** 2.4);
const lum = (l) => 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2];
const contrast = (a, b) => {
  const x = lum(hex(a).map(lin)), y = lum(hex(b).map(lin));
  return (Math.max(x, y) + 0.05) / (Math.min(x, y) + 0.05);
};
const sim = (h, m) => M[m].map((r) => { const l = hex(h).map(lin); return Math.min(1, Math.max(0, r[0] * l[0] + r[1] * l[1] + r[2] * l[2])); });
const lab = (l) => {
  const f = (t) => (t > 0.008856 ? Math.cbrt(t) : 7.787 * t + 16 / 116);
  const X = (0.4124 * l[0] + 0.3576 * l[1] + 0.1805 * l[2]) / 0.95047, Y = 0.2126 * l[0] + 0.7152 * l[1] + 0.0722 * l[2], Z = (0.0193 * l[0] + 0.1192 * l[1] + 0.9505 * l[2]) / 1.08883;
  return [116 * f(Y) - 16, 500 * (f(X) - f(Y)), 200 * (f(Y) - f(Z))];
};
const dE = (a, b, m) => { const p = lab(sim(a, m)), q = lab(sim(b, m)); return Math.hypot(p[0] - q[0], p[1] - q[1], p[2] - q[2]); };

/** a mode's custom properties from its html[data-cvd="..."] block */
function tokens(mode) {
  const m = css.match(new RegExp(`html\\[data-cvd="${mode}"\\]\\s*\\{([^}]*)\\}`));
  if (!m) throw new Error(`no block for ${mode} in cvd.css`);
  return Object.fromEntries([...m[1].matchAll(/(--[\w-]+):\s*(#[0-9a-f]{6})/gi)].map((x) => [x[1], x[2].toLowerCase()]));
}
/** a mode's palette for pictures drawn in code (cvd.ts) */
function palette(mode) {
  const block = (name) => {
    const at = ts.indexOf(name);
    if (at < 0) return {};
    const body = ts.slice(ts.indexOf("{", at), ts.indexOf("}", at) + 1);
    return Object.fromEntries([...body.matchAll(/(\w+): "(#[0-9a-f]{6})"/gi)].map((x) => [x[1], x[2].toLowerCase()]));
  };
  const base = block("const BLUE_ORANGE");
  if (mode === "deuteranopia") return base;
  if (mode === "protanopia") return { ...base, ...block("protanopia: {") };
  return block("tritanopia: {");
}

const TEXT = ["--ok", "--warn", "--weak", "--danger", "--t", "--ct", "--cvd-bad"];
const FILL = ["--cvd-win", "--cvd-loss", "--cvd-good-fill", "--cvd-bad-fill"];
const FAR = [["--ok", "--weak"], ["--ok", "--danger"], ["--ok", "--cvd-bad"], ["--t", "--ct"], ["--cvd-win", "--cvd-loss"], ["--cvd-good-fill", "--cvd-bad-fill"], ["--nf-ok", "--nf-never"]];
const NEAR = [["--ok", "--warn"], ["--warn", "--weak"], ["--warn", "--danger"], ["--nf-never", "--nf-falls"], ["--nf-trap", "--nf-never"]];
const PAL_FAR = [["good", "bad"], ["t", "ct"], ["win", "loss"], ["kill", "fall"], ["heal", "hurt"]];
const PAL_NEAR = [["good", "warn"], ["bad", "warn"], ["trap", "bad"]];

let bad = 0;
const say = (ok, line) => {
  if (!ok) bad++;
  console.log(`${ok ? "  ok  " : "  FAIL"} ${line}`);
};
for (const mode of Object.keys(M)) {
  const t = tokens(mode), p = palette(mode);
  console.log(`== ${mode}`);
  for (const k of TEXT) for (const [bn, bg] of Object.entries(BGS)) say(contrast(t[k], bg) >= 4.5, `${k} ${t[k]} on ${bn}: ${contrast(t[k], bg).toFixed(2)}:1`);
  for (const k of FILL) say(contrast(t[k], BGS["--bg"]) >= 3, `${k} ${t[k]} fill on --bg: ${contrast(t[k], BGS["--bg"]).toFixed(2)}:1`);
  for (const [k, v] of Object.entries(p)) if (k !== "draw") say(contrast(v, BGS["--bg"]) >= 3, `picture ${k} ${v} on --bg: ${contrast(v, BGS["--bg"]).toFixed(2)}:1`);
  for (const [a, b] of FAR) say(dE(t[a], t[b], mode) >= 30, `${a} / ${b} as seen: ΔE ${dE(t[a], t[b], mode).toFixed(0)}`);
  for (const [a, b] of NEAR) say(dE(t[a], t[b], mode) >= 12, `${a} / ${b} as seen: ΔE ${dE(t[a], t[b], mode).toFixed(0)} (with a shape)`);
  for (const [a, b] of PAL_FAR) say(dE(p[a], p[b], mode) >= 30, `picture ${a} / ${b} as seen: ΔE ${dE(p[a], p[b], mode).toFixed(0)}`);
  for (const [a, b] of PAL_NEAR) say(dE(p[a], p[b], mode) >= 12, `picture ${a} / ${b} as seen: ΔE ${dE(p[a], p[b], mode).toFixed(0)} (with a shape)`);
}
console.log(bad ? `${bad} problems` : "all modes pass");
process.exit(bad ? 1 : 0);
