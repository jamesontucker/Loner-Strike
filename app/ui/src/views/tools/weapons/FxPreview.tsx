// A small moving picture of one effect kind (ls_fx.inc), drawn as the game draws it: a light's
// glow, a burst's sparks, a beam, a ring growing, a decal... in the effect's own color and size.
// Pictures, not the game: they say what the effect is at a glance.

import type { CSSProperties } from "react";

const rgbOf = (color: string | undefined, fallback: string) => {
  if (!color) return fallback;
  if (/^#[0-9a-f]{6}$/i.test(color)) return color;
  const m = color.split(",").map((x) => Number(x.trim()));
  if (m.length === 3 && m.every((x) => Number.isFinite(x))) return `rgb(${m.map((x) => Math.max(0, Math.min(255, x))).join(",")})`;
  return fallback;
};

/** The kinds drawn with the color the player sets; the rest keep the game's own colors. */
const TINTED = new Set(["light", "beam", "trail", "ring", "fade", "sprite", "firework"]);

export function FxPreview({ kind, color, size, label }: { kind: string; color?: string; size?: number; label: string }) {
  const c = TINTED.has(kind) ? rgbOf(color, "#ffc878") : kind === "blood" ? "#a01818" : kind === "tar" ? "#3a2a18" : kind === "lava" ? "#ff6a10" : kind === "teleport" ? "#9fd0ff" : "#ffd27a";
  const s = Math.max(0.5, Math.min(1.6, (size ?? 10) / (kind === "light" || kind === "ring" ? 150 : 10)));
  const style = { "--fx": c, "--fx-s": s } as CSSProperties;
  return (
    <svg className={`ws-fx ws-fx-${kind}`} viewBox="0 0 64 40" role="img" aria-label={label} style={style}>
      <title>{label}</title>
      <rect className="ws-fx-bg" x="0" y="0" width="64" height="40" rx="4" />
      <line className="ws-fx-floor" x1="0" y1="34" x2="64" y2="34" />
      {kind === "light" && <circle className="ws-fx-glow" cx="32" cy="20" r={14 * s} />}
      {(kind === "sparks" || kind === "streak") &&
        [0, 1, 2, 3, 4, 5].map((i) => <line key={i} className="ws-fx-spark" x1="32" y1="30" x2={32 + Math.cos((i * Math.PI) / 5 + Math.PI) * 14 * s} y2={30 - Math.abs(Math.sin((i * Math.PI) / 5)) * 16 * s} style={{ animationDelay: `${i * 60}ms` }} />)}
      {kind === "smoke" && [0, 1, 2].map((i) => <circle key={i} className="ws-fx-puff" cx={28 + i * 4} cy={26 - i * 6} r={6 * s} style={{ animationDelay: `${i * 300}ms` }} />)}
      {kind === "tracer" && <line className="ws-fx-tracer" x1="4" y1="22" x2="60" y2="18" />}
      {(kind === "beam" || kind === "trail") && <path className={kind === "beam" ? "ws-fx-beam" : "ws-fx-trailpath"} d={kind === "beam" ? "M4 22 L16 18 L26 24 L38 16 L48 22 L60 18" : "M4 30 Q24 6 60 20"} strokeWidth={Math.max(1, 3 * s)} />}
      {kind === "decal" && <circle className="ws-fx-decal" cx="32" cy="20" r="4" />}
      {kind === "blood" && [0, 1, 2, 3].map((i) => <circle key={i} className="ws-fx-drop" cx={26 + i * 4} cy={18 + (i % 2) * 4} r={2.4 * s} style={{ animationDelay: `${i * 80}ms` }} />)}
      {kind === "explosion" && <circle className="ws-fx-boom" cx="32" cy="22" r={13 * s} />}
      {kind === "ring" && <ellipse className="ws-fx-ring" cx="32" cy="30" rx={26 * s} ry={6 * s} />}
      {kind === "sprite" && <circle className="ws-fx-glow" cx="32" cy="20" r={8 * s} />}
      {kind === "firework" && [0, 1, 2, 3, 4, 5, 6, 7].map((i) => <circle key={i} className="ws-fx-star" cx={32 + Math.cos((i * Math.PI) / 4) * 14 * s} cy={18 + Math.sin((i * Math.PI) / 4) * 12 * s} r="1.6" />)}
      {kind === "implosion" && [0, 1, 2, 3, 4, 5].map((i) => <line key={i} className="ws-fx-in" x1={32 + Math.cos((i * Math.PI) / 3) * 18} y1={20 + Math.sin((i * Math.PI) / 3) * 14} x2="32" y2="20" />)}
      {(kind === "tar" || kind === "lava" || kind === "teleport") && [0, 1, 2, 3, 4].map((i) => <circle key={i} className="ws-fx-drop" cx={22 + i * 5} cy={30 - (i % 3) * 7} r={2.6 * s} style={{ animationDelay: `${i * 90}ms` }} />)}
      {kind === "shake" && <rect className="ws-fx-shake" x="14" y="8" width="36" height="22" rx="2" />}
      {kind === "fade" && <rect className="ws-fx-fade" x="0" y="0" width="64" height="40" rx="4" />}
    </svg>
  );
}
