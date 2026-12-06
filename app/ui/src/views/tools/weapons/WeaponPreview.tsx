// A custom weapon on show: its view model in the asset browser's 3D viewer (the base's own when
// it has none), playing what the game plays (draw, idle, shoot, reload), and Test fire: shots at
// the weapon's pace with its sound, landing on a player-sized target at a distance the way
// gm_customweapons spreads them (laser, cone or pattern; wider moving or in the air), with the
// damage each would do by hit area and distance, and how long a kill takes.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState } from "react";
import { Segmented } from "../../../ui";
import { getAnimation, getModel, type Animation, type ModelBundle } from "../assets/assetsApi";
import { ModelView } from "../assets/ModelView";
import { lookModel, soundUrl } from "../creatures/creaturesApi";
import "../creatures/creatures.css";
import "./weapons.css";
import { ArcChart, DamageChart, Economy, PathChart, SprayChart, Timeline } from "./WeaponCharts";
import { STOCK, stockOf } from "./stock";
import { damageAt, HIT_MULT, patternPoints, pelletsFired, type Weapon } from "./weaponsApi";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

type Move = "idle" | "draw" | "shoot" | "reload";
const MOVES: Move[] = ["idle", "draw", "shoot", "reload"];
/** a sequence for each move, by the names view models use */
const NAMES: Record<Move, RegExp> = {
  idle: /^idle/i,
  draw: /^draw|deploy/i,
  shoot: /^shoot|^fire/i,
  reload: /^reload|start_reload/i,
};
/** distances, in game units (about 2.5 cm each): 5, 15 and 30 m */
const DISTANCES = [200, 600, 1200];
/** the plugin's spread on the move (spread_now) */
const STANCE = { still: 1, moving: 1.6, air: 3, ducking: 0.8 } as const;
type Stance = keyof typeof STANCE;
/** a standing player's hit areas, in units from the feet (72 tall, 32 wide) */
const AREAS: { part: keyof ReturnType<typeof HIT_MULT>; y0: number; y1: number; half: number }[] = [
  { part: "head", y0: 60, y1: 72, half: 6 },
  { part: "chest", y0: 42, y1: 60, half: 10 },
  { part: "arm", y0: 30, y1: 60, half: 16 },
  { part: "stomach", y0: 32, y1: 42, half: 9 },
  { part: "leg", y0: 0, y1: 32, half: 9 },
];

type Hit = { x: number; y: number; part: string | null; dmg: number };

function areaAt(x: number, y: number) {
  for (const a of AREAS) if (y >= a.y0 && y < a.y1 && Math.abs(x) <= a.half) return a.part;
  return null;
}

/** One shot's bullets, as the plugin fires them: (yaw, pitch) in degrees from the aim. */
function shotAngles(w: Weapon, stance: Stance): [number, number][] {
  const s = w.spread === "laser" ? 0 : w.spread_deg * STANCE[stance];
  if (w.spread === "pattern") {
    const pts = patternPoints(w.pattern);
    const scale = w.spread_deg > 0 ? s / w.spread_deg : 1;
    return (pts.length ? pts : [[0, 0] as [number, number]]).map(([y, p]) => [y * scale, p * scale]);
  }
  return Array.from({ length: pelletsFired(w) }, () => {
    const r = s * Math.sqrt(Math.random());
    const a = Math.random() * Math.PI * 2;
    return [r * Math.cos(a), r * Math.sin(a)] as [number, number];
  });
}

export default function WeaponPreview({ w, baseName, compact = false, all }: { w: Weapon; baseName: string; /** the model only (Community's picture) */ compact?: boolean; /** every weapon (a split's children) */ all?: Weapon[] }) {
  const model = w.model_v.trim() || `models/v_${baseName}.mdl`;
  const look = useQuery({ queryKey: ["tools", "weapons", "look", model], queryFn: ({ signal }) => lookModel(model, [], false, signal), staleTime: 60_000 });
  const item = look.data?.model;
  const key = item ? `${item.folder}/${item.path}` : "";
  const [bundle, setBundle] = useState<{ key: string; b: ModelBundle } | null>(null);
  const [modelError, setModelError] = useState<string | null>(null);
  const [move, setMove] = useState<Move>("idle");
  const [anim, setAnim] = useState<{ key: string; seq: number; a: Animation } | null>(null);
  const [lost, setLost] = useState(0);
  const [round, setRound] = useState(0);
  const [dist, setDist] = useState(DISTANCES[1]);
  const [stance, setStance] = useState<Stance>("still");
  const [hits, setHits] = useState<Hit[]>([]);
  const [firing, setFiring] = useState(false);
  const [shots, setShots] = useState(0);
  const [view, setViewTab] = useState<"fire" | "damage" | "timeline" | "spray" | "arc" | "path" | "money">("fire");
  const [vs, setVs] = useState<string>("");
  const timers = useRef<number[]>([]);

  useEffect(() => {
    if (!item) return;
    const ac = new AbortController();
    setModelError(null);
    getModel(item, ac.signal).then(
      (b) => !ac.signal.aborted && setBundle({ key, b }),
      () => !ac.signal.aborted && setModelError(tx("couldntReadModel")),
    );
    return () => ac.abort();
  }, [key]); // eslint-disable-line react-hooks/exhaustive-deps

  const seqs = look.data?.sequences ?? [];
  const seqFor = (m: Move) => {
    const i = seqs.findIndex((s) => NAMES[m].test(s.name));
    return i >= 0 ? seqs[i].index : m === "idle" && seqs.length ? seqs[0].index : null;
  };
  const seq = seqFor(move);
  useEffect(() => {
    if (seq == null || !bundle || bundle.key !== key || !item) return;
    const ac = new AbortController();
    getAnimation(item, seq, ac.signal).then(
      (a) => !ac.signal.aborted && setAnim({ key, seq, a }),
      () => undefined,
    );
    return () => ac.abort();
  }, [bundle, seq, key]); // eslint-disable-line react-hooks/exhaustive-deps
  const playAnim = anim && anim.key === key && anim.seq === seq ? anim.a : null;

  const stop = () => {
    timers.current.forEach((t) => clearTimeout(t));
    timers.current = [];
    setFiring(false);
  };
  useEffect(() => stop, []);

  // one trigger pull: semi/pump/bolt one shot, burst its burst, auto half a clip (at most 15)
  const testFire = () => {
    stop();
    setHits([]);
    setShots(0);
    setFiring(true);
    const n = w.fire_mode === "auto" ? Math.min(15, Math.max(1, Math.ceil(w.clip / 2))) : w.fire_mode === "burst" ? Math.min(w.burst, w.clip) : 1;
    const sounds = w.snd_fire.split(/\s+/).filter(Boolean);
    for (let i = 0; i < n; i++) {
      timers.current.push(
        window.setTimeout(() => {
          setMove("shoot");
          setRound((r) => r + 1);
          setShots((s) => s + 1);
          const snd = sounds.length ? sounds[Math.floor(Math.random() * sounds.length)] : null;
          if (snd) {
            const a = new Audio(soundUrl(snd));
            a.volume = 0.6;
            void a.play().catch(() => undefined);
          }
          if (w.projectile === "none") {
            const add = shotAngles(w, stance).map(([yaw, pitch]) => {
              // the aim at the chest; recoil kicks later shots up a little (the base's kick, scaled)
              const kick = w.fire_mode === "auto" || w.fire_mode === "burst" ? Math.min(i, 8) * 0.35 * w.recoil : 0;
              const x = Math.tan((yaw * Math.PI) / 180) * dist;
              const y = 50 + Math.tan(((pitch + kick) * Math.PI) / 180) * dist;
              const part = areaAt(x, y);
              return { x, y, part, dmg: part ? damageAt(w, dist) * HIT_MULT(w)[part as keyof ReturnType<typeof HIT_MULT>] : 0 };
            });
            setHits((h) => [...h, ...add]);
          }
        }, i * w.rate * 1000),
      );
    }
    timers.current.push(window.setTimeout(() => (setFiring(false), setMove("idle")), n * w.rate * 1000 + 400));
  };

  const vsId = vs || (STOCK.some((x) => x.id === baseName) ? baseName : "ak47");
  const landed = hits.filter((h) => h.part);
  const dealt = landed.reduce((s, h) => s + h.dmg, 0);
  // a kill (100 health, no armor) at this distance with every bullet in the chest
  const perShot = damageAt(w, dist) * pelletsFired(w);
  const toKill = Math.ceil(100 / Math.max(perShot, 0.01));
  const ttk = (toKill - 1) * w.rate;
  // the target: 1 unit = scale px, with room for the spread around it
  const box = useMemo(() => {
    const spreadPx = Math.max(40, Math.tan(((Math.max(w.spread_deg, 1) * STANCE[stance]) * Math.PI) / 180) * dist * 1.2);
    return { w: Math.max(36, spreadPx), top: 50 + Math.max(30, spreadPx), bottom: Math.min(-6, 50 - spreadPx) };
  }, [w.spread_deg, stance, dist]);

  return (
    <div className="ws-preview">
      <div className="cs-preview-view ws-preview-view">
        {bundle && item ? (
          <ModelView key={lost} item={item} bundle={bundle.b} skin={0} body={[]} anim={playAnim} playing={!!playAnim} wire={false} loop={move === "idle"} restart={round} onEnded={() => move !== "idle" && !firing && setMove("idle")} onLost={() => setTimeout(() => setLost((n) => n + 1), 500)} />
        ) : null}
        {(look.isFetching || (item && !bundle)) && !modelError && (
          <p className={`muted cs-preview-wait${bundle ? " over" : ""}`}>
            <span className="spinner" aria-hidden="true" /> {tx("openingModel")}
          </p>
        )}
        {(modelError || (look.data && !item)) && <p className="muted cs-preview-wait">{modelError ?? look.data?.modelError ?? tx("noModel")}</p>}
      </div>
      <div className="cs-moves" role="group" aria-label={tx("play")}>
        {MOVES.map((m) => (
          <button key={m} type="button" className={`btn small${move === m ? " primary" : ""}`} aria-pressed={move === m} disabled={seqFor(m) == null} onClick={() => (setMove(m), setRound((r) => r + 1))}>
            {tx(`move.${m}`)}
          </button>
        ))}
      </div>
      <p className="cs-note">{w.model_v.trim() ? model.replace(/^models\//, "") : tx("baseModel", { base: baseName })}</p>

      {!compact && <div className="ws-range">
        <div className="ws-range-head">
          <Segmented label={tx("viz.view")} values={["fire", "damage", "timeline", "spray", ...(w.projectile !== "none" ? ["arc", "path"] : []), "money"].join(" ")} labels={[tx("viz.tab.fire"), tx("viz.tab.damage"), tx("viz.tab.timeline"), tx("viz.tab.spray"), ...(w.projectile !== "none" ? [tx("viz.tab.arc"), tx("viz.tab.path")] : []), tx("viz.tab.money")].join("|")} current={(view === "arc" || view === "path") && w.projectile === "none" ? "fire" : view} onPick={(v) => setViewTab(v as typeof view)} />
          {view === "fire" && (
            <button type="button" className="btn primary" onClick={firing ? stop : testFire}>
              {firing ? tx("stop") : tx("fire")}
            </button>
          )}
        </div>
        {view !== "fire" && view !== "arc" && view !== "path" && (
          <label className="ws-vs">
            {tx("viz.compare")}
            <select value={vsId} aria-label={tx("viz.compare")} onChange={(e) => setVs(e.target.value)}>
              {STOCK.map((x) => (
                <option key={x.id} value={x.id}>
                  {x.label}
                </option>
              ))}
            </select>
          </label>
        )}
        {view === "damage" && <DamageChart w={w} stock={stockOf(vsId)} base={stockOf(baseName)} />}
        {view === "timeline" && <Timeline w={w} stock={stockOf(vsId)} base={stockOf(baseName)} />}
        {view === "spray" && <SprayChart w={w} stock={stockOf(vsId)} />}
        {view === "arc" && w.projectile !== "none" && <ArcChart w={w} />}
        {view === "path" && w.projectile !== "none" && <PathChart w={w} all={all ?? [w]} />}
        {view === "money" && <Economy w={w} stock={stockOf(vsId)} />}
        {view === "fire" && <>
        <Segmented label={tx("distance")} values={DISTANCES.join(" ")} labels={DISTANCES.map((d) => tx("meters", { n: Math.round(d * 0.0254) })).join("|")} current={String(dist)} onPick={(v) => (setDist(Number(v)), setHits([]))} />
        <Segmented label={tx("stanceLabel")} values="still moving air ducking" labels={[tx("stance.still"), tx("stance.moving"), tx("stance.air"), tx("stance.ducking")].join("|")} current={stance} onPick={(v) => (setStance(v as Stance), setHits([]))} />
        {w.projectile !== "none" ? (
          <p className="cs-note">{tx("projectileNote", { speed: Math.round(w.proj_speed), secs: (dist / Math.max(w.proj_speed, 1)).toFixed(2) })}</p>
        ) : (
          <svg className="ws-target" viewBox={`${-box.w} ${-box.top} ${box.w * 2} ${box.top - box.bottom}`} role="img" aria-label={tx("targetLabel", { hits: landed.length, shots: hits.length })}>
            <g transform="scale(1,-1)">
              {AREAS.slice().reverse().map((a) => (
                <rect key={a.part + a.y0} x={-a.half} y={a.y0} width={a.half * 2} height={a.y1 - a.y0} className={`ws-area ws-${a.part}`} />
              ))}
              <line x1={-box.w} x2={box.w} y1={0} y2={0} className="ws-floor" />
              {hits.map((h, i) => (
                <circle key={i} cx={h.x} cy={h.y} r={Math.max(0.9, box.w / 60)} className={h.part ? "ws-hit" : "ws-miss"} />
              ))}
            </g>
          </svg>
        )}
        <dl className="ws-stats">
          <div>
            <dt>{tx("stat.perShot")}</dt>
            <dd>{Math.round(perShot)}</dd>
          </div>
          <div>
            <dt>{tx("stat.toKill")}</dt>
            <dd>{tx("stat.toKillValue", { count: toKill, secs: ttk.toFixed(2) })}</dd>
          </div>
          <div>
            <dt>{tx("stat.landed")}</dt>
            <dd>{hits.length ? tx("stat.landedValue", { hits: landed.length, of: hits.length, dmg: Math.round(dealt) }) : shots ? "…" : "—"}</dd>
          </div>
        </dl>
        <p className="cs-note muted">{tx("previewHonest")}</p>
        </>}
      </div>}
    </div>
  );
}
