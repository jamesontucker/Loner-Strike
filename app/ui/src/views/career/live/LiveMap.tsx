// The live match page's map (mockup v5 11-match): the map from above (the radar maker's picture,
// tools/overview.rs), everyone on it with the way they look, the dead of this round where they
// fell, the bomb once it's planted, and the kill feed in the corner. The dots glide from one
// second's spot to the next (a CSS move: nothing redrawn in between).
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { useT } from "../../../i18n";
import type { Frame, LiveFeed, LiveKill, LivePlayer, Side } from "./useLive";
import "./live.css";

const W = 1024, H = 768;

/** Picture pixels of a world point (overview.rs Frame::to_pixel) */
export function toPixel(f: Frame, x: number, y: number): [number, number] {
  const z = f.zoom, u = 8192 / (z * W), [ox, oy] = f.origin;
  return f.rotated ? [(x - ox + 4096 / z) / u, (oy + 3072 / z - y) / u] : [(oy + 4096 / z - y) / u, (ox + 3072 / z - x) / u];
}

/** The pictures fetched this session, by map (the bytes: each page makes its own URL) */
const pictures = new Map<string, Promise<Blob | null>>();
function picture(career: string, map: string): Promise<Blob | null> {
  let p = pictures.get(map);
  if (!p) {
    p = fetch(`/api/career/${encodeURIComponent(career)}/live/map/${encodeURIComponent(map)}`, { credentials: "same-origin", headers: { "X-Panel": "1" } })
      .then((r) => (r.status === 200 ? r.blob() : null))
      .catch(() => null);
    pictures.set(map, p);
    // (not drawn yet: asked again next time)
    void p.then((b) => b || pictures.delete(map));
  }
  return p;
}

function usePicture(career: string, map: string | undefined, ready: boolean) {
  const [url, setUrl] = useState<string | null>(null);
  useEffect(() => {
    if (!map || !ready) return;
    let gone = false;
    let made: string | null = null;
    void picture(career, map).then((b) => {
      if (gone || !b) return;
      made = URL.createObjectURL(b);
      setUrl(made);
    });
    return () => {
      gone = true;
      if (made) URL.revokeObjectURL(made);
      setUrl(null);
    };
  }, [career, map, ready]);
  return url;
}

/** The guns as the game's kill feed names them (lsw_<name>: a Weapon Studio gun by its own name) */
const GUNS: Record<string, string> = {
  ak47: "AK-47", m4a1: "M4A1", awp: "AWP", deagle: "Deagle", usp: "USP", glock18: "Glock", knife: "Knife", grenade: "HE", famas: "FAMAS", galil: "Galil",
  mp5navy: "MP5", p90: "P90", m3: "M3", xm1014: "XM1014", sg552: "SG 552", aug: "AUG", scout: "Scout", g3sg1: "G3SG1", sg550: "SG 550", m249: "M249",
  elite: "Elites", fiveseven: "Five-seveN", p228: "P228", mac10: "MAC-10", tmp: "TMP", ump45: "UMP45",
};
export const gunName = (w: string) => GUNS[w] ?? (w.startsWith("lsw_") ? w.slice(4).replace(/_/g, " ") : w);

const sideClass = (s: Side | undefined) => (s === "T" ? "T" : s === "CT" ? "CT" : "x");

/** A player on the map: the dot, the way he looks, his name */
function Dot({ p, f, you }: { p: LivePlayer; f: Frame; you: string }) {
  const [px, py] = toPixel(f, p.x!, p.y!);
  // the way he looks: the world direction turned into the picture's
  const a = ((p.yaw ?? 0) * Math.PI) / 180;
  const [qx, qy] = toPixel(f, p.x! + Math.cos(a) * 64, p.y! + Math.sin(a) * 64);
  const turn = (Math.atan2(qy - py, qx - px) * 180) / Math.PI;
  const label = p.id === "you" ? you : p.name;
  return (
    <g className={`lv-dot ${sideClass(p.side)}${p.id === "you" ? " you" : ""}`} style={{ transform: `translate(${px}px, ${py}px)` }} data-name={p.name}>
      <g className="lv-look" style={{ transform: `rotate(${turn}deg)` }}>
        <path d="M0 0 L46 -20 A50 50 0 0 1 46 20 Z" />
      </g>
      <circle r="11" />
      <text y="-18">{label}</text>
    </g>
  );
}

/** The kill feed's rows (newest last), each gone after a while */
function Feed({ kills, you, died }: { kills: LiveKill[]; you: string; died: string }) {
  const [now, setNow] = useState(() => Date.now());
  // (when each came in, to let it go after 10 s)
  const seen = useRef(new Map<number, number>()).current;
  useEffect(() => {
    const t = window.setInterval(() => setNow(Date.now()), 1000);
    return () => window.clearInterval(t);
  }, []);
  for (const k of kills) if (!seen.has(k.n)) seen.set(k.n, Date.now());
  const shown = kills.filter((k) => now - (seen.get(k.n) ?? now) < 10_000).slice(-5);
  const nm = (id: string, name: string) => (id === "you" ? you : name);
  return (
    <ol className="lv-feed" aria-live="polite" aria-relevant="additions">
      {shown.map((k) => (
        <li key={k.n}>
          {k.by ? <b className={sideClass(k.bySide)}>{nm(k.byId, k.by)}</b> : null}
          <span className="lv-gun">{k.by ? gunName(k.weapon) : died}</span>
          {k.hs && <span className="lv-hs">HS</span>}
          <b className={sideClass(k.ofSide)}>{nm(k.ofId, k.of)}</b>
        </li>
      ))}
    </ol>
  );
}

/** The map with everyone on it, the label in the top left, the kill feed top right */
export function LiveMap({ career, feed, kills, label, children }: { career: string; feed: LiveFeed; kills: LiveKill[]; label: ReactNode; children?: ReactNode }) {
  const { t } = useT("career");
  const pic = feed.picture;
  const url = usePicture(career, pic?.map, pic?.state === "ready");
  const f = pic?.state === "ready" ? pic.frame : undefined;
  const on = (feed.players ?? []).filter((p) => p.alive && p.x !== null && p.y !== null);
  const fallen = feed.fallen ?? [];
  const bomb = feed.bomb;
  const you = t("lineup.you");
  const reduce = useMemo(() => typeof window !== "undefined" && window.matchMedia?.("(prefers-reduced-motion: reduce)").matches, []);
  return (
    <div className="lv-map" data-testid="live-map">
      {f && url ? (
        <svg viewBox={`0 0 ${W} ${H}`} preserveAspectRatio="xMidYMid meet" role="img" aria-label={t("live.mapLabel", { map: pic?.map ?? "" })} className={reduce ? "still" : ""}>
          <image href={url} width={W} height={H} />
          {fallen.map((d, i) => {
            const [x, y] = toPixel(f, d.at[0], d.at[1]);
            return (
              <g key={i} className={`lv-fallen ${sideClass(d.side)}`} transform={`translate(${x} ${y})`}>
                <path d="M-8 -8 L8 8 M8 -8 L-8 8" />
              </g>
            );
          })}
          {bomb && (
            <g className="lv-bomb" transform={`translate(${toPixel(f, bomb[0], bomb[1]).join(" ")})`}>
              <rect x="-9" y="-7" width="18" height="14" rx="2" />
              <text y="4">C4</text>
            </g>
          )}
          {on.map((p) => (
            <Dot key={p.n ?? p.name} p={p} f={f} you={you} />
          ))}
        </svg>
      ) : (
        <div className="lv-wait">
          <p>{pic?.state === "none" ? t("live.noPicture", { map: pic?.map ?? feed.map ?? "" }) : t("live.drawing")}</p>
          <ul className="lv-list">
            {on.map((p) => (
              <li key={p.n ?? p.name} className={sideClass(p.side)}>{p.id === "you" ? you : p.name}</li>
            ))}
          </ul>
        </div>
      )}
      <div className="wk-hltv lv-label">{label}</div>
      <Feed kills={kills} you={you} died={t("live.died")} />
      {children}
    </div>
  );
}

/** Kills big, deaths small (mockup: "6 9"); a dash before the match is live */
export function KD({ p }: { p?: LivePlayer }) {
  const { t } = useT("career");
  if (!p || p.k === null || p.d === null) return null;
  return (
    <span className="lv-kd" aria-label={t("live.kd", { k: p.k, d: p.d })}>
      <b>{p.k}</b>
      <small>{p.d}</small>
    </span>
  );
}
