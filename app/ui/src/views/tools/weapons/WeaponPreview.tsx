// A custom weapon on show. The 3D test range (range/WeaponRange) comes first: the weapon fired, its
// effects, the target hit. Under it the charts, and the view model by itself. Without 3D or the
// player models it's the older preview: the view model and a flat target (FlatFire). Community's
// picture (compact) is the view model only.

import { useQuery } from "@tanstack/react-query";
import { useEffect, useMemo, useRef, useState, type ReactNode } from "react";
import { Segmented } from "../../../ui";
import { getAnimation, getModel, type Animation, type ModelBundle } from "../assets/assetsApi";
import { ModelView } from "../assets/ModelView";
import { lookModel, soundUrl } from "../creatures/creaturesApi";
import "../creatures/creatures.css";
import "./weapons.css";
import { ArcChart, DamageChart, Economy, PathChart, SprayChart, Timeline } from "./WeaponCharts";
import { STOCK, stockOf } from "./stock";
import { isMuted } from "../range/sounds";
import { WeaponRange } from "../range/WeaponRange";
import { AREAS, areaAt, DISTANCES, shotAngles, shotsAPull, STANCE, type Stance } from "./shots";
import { damageAt, HIT_MULT, isItem, pelletsFired, type Weapon } from "./weaponsApi";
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
type Hit = { x: number; y: number; part: string | null; dmg: number };

type Chart = "fire" | "damage" | "timeline" | "spray" | "arc" | "path" | "money" | "model";

export default function WeaponPreview({ w, baseName, compact = false, all }: { w: Weapon; baseName: string; /** the model only (Community's picture) */ compact?: boolean; /** every weapon (a split's children) */ all?: Weapon[] }) {
  // (the range couldn't draw here: no 3D, or no player model)
  const [flat, setFlat] = useState(false);
  if (compact) return <Model w={w} baseName={baseName} />;
  if (flat) return <FlatFire w={w} baseName={baseName} all={all} />;
  const range = <WeaponRange w={w} baseName={baseName} all={all ?? [w]} onFail={() => setFlat(true)} />;
  return <div className="ws-preview">{isItem(w) ? range : <Charts w={w} baseName={baseName} all={all} range={range} />}</div>;
}

/** A shot's damage and how long a kill takes (100 health, no armor, every bullet in the chest, 15 m). */
function ShotStats({ w }: { w: Weapon }) {
  const perShot = damageAt(w, DISTANCES[1]) * pelletsFired(w);
  if (w.projectile !== "none" || perShot <= 0) return null;
  const toKill = Math.ceil(100 / Math.max(perShot, 0.01));
  return (
    <dl className="ws-stats">
      <div>
        <dt>{tx("stat.perShot")}</dt>
        <dd>{Math.round(perShot)}</dd>
      </div>
      <div>
        <dt>{tx("stat.toKill")}</dt>
        <dd>{tx("stat.toKillValue", { count: toKill, secs: ((toKill - 1) * w.rate).toFixed(2) })}</dd>
      </div>
    </dl>
  );
}

/** The range (or the flat target in its place), the charts and the view model, a tab each. */
function Charts({ w, baseName, all, range, flat }: { w: Weapon; baseName: string; all?: Weapon[]; range: ReactNode; /** the range can't be drawn: no model tab either (it's above) */ flat?: boolean }) {
  const [picked, setView] = useState<Chart>("fire");
  const [vs, setVs] = useState<string>("");
  const list: Chart[] = ["fire", "damage", "timeline", "spray", ...(w.projectile !== "none" ? (["arc", "path"] as Chart[]) : []), "money", ...(flat ? [] : (["model"] as Chart[]))];
  const view = list.includes(picked) ? picked : "fire";
  const vsId = vs || (STOCK.some((x) => x.id === baseName) ? baseName : "ak47");
  return (
    <div className="ws-range">
      <div className="ws-range-head">
        <Segmented label={tx("viz.view")} values={list.join(" ")} labels={list.map((t) => tx(`viz.tab.${t}`)).join("|")} current={view} onPick={(v) => setView(v as Chart)} />
        {["damage", "timeline", "spray", "money"].includes(view) && (
          <label className="ws-vs">
            <span className="sr-only">{tx("viz.compare")}</span>
            <select value={vsId} aria-label={tx("viz.compare")} onChange={(e) => setVs(e.target.value)}>
              {STOCK.map((x) => (
                <option key={x.id} value={x.id}>
                  {x.label}
                </option>
              ))}
            </select>
          </label>
        )}
      </div>
      {view === "fire" && range}
      {view === "damage" && (
        <>
          <DamageChart w={w} stock={stockOf(vsId)} base={stockOf(baseName)} />
          <ShotStats w={w} />
        </>
      )}
      {view === "timeline" && <Timeline w={w} stock={stockOf(vsId)} base={stockOf(baseName)} />}
      {view === "spray" && <SprayChart w={w} stock={stockOf(vsId)} />}
      {view === "arc" && <ArcChart w={w} />}
      {view === "path" && <PathChart w={w} all={all ?? [w]} />}
      {view === "money" && <Economy w={w} stock={stockOf(vsId)} />}
      {view === "model" && <Model w={w} baseName={baseName} pick />}
    </div>
  );
}

/** The view model in the asset browser's viewer, playing what the game plays. `shoot` (a new number
 *  each shot) plays the shot. */
function Model({ w, baseName, shoot = 0, pick = false }: { w: Weapon; baseName: string; shoot?: number; /** the other two models too */ pick?: boolean }) {
  // what you hold, what others see you hold, what lies on the ground
  const [which, setWhich] = useState<"v" | "p" | "w">("v");
  const own = { v: w.model_v, p: w.model_p, w: w.model_w }[which].trim();
  const model = own || `models/${which}_${baseName === "mp5navy" ? "mp5" : baseName}.mdl`;
  const look = useQuery({ queryKey: ["tools", "weapons", "look", model], queryFn: ({ signal }) => lookModel(model, [], false, signal), staleTime: 60_000, retry: false });
  const item = look.data?.model;
  const key = item ? `${item.folder}/${item.path}` : "";
  // the model on show, with the item it came from: it stays up (dimmed) while the next one opens, in
  // the same 3D view (a view taken down for each weapon lost the angle it was turned to)
  const [bundle, setBundle] = useState<{ key: string; item: NonNullable<typeof item>; b: ModelBundle } | null>(null);
  const [modelError, setModelError] = useState<string | null>(null);
  const [move, setMove] = useState<Move>("idle");
  const [anim, setAnim] = useState<{ key: string; seq: number; a: Animation } | null>(null);
  const [round, setRound] = useState(0);
  useEffect(() => {
    if (!shoot) return;
    setMove("shoot");
    setRound((r) => r + 1);
  }, [shoot]);

  useEffect(() => {
    if (!item) return;
    const ac = new AbortController();
    setModelError(null);
    getModel(item, ac.signal).then(
      (b) => !ac.signal.aborted && setBundle({ key, item, b }),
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

  return (
    <div className="ws-preview">
      <div className="cs-preview-view ws-preview-view">
        {bundle ? (
          <ModelView item={bundle.item} bundle={bundle.b} skin={0} body={[]} anim={playAnim} playing={!!playAnim} wire={false} loop={move === "idle"} restart={round} onEnded={() => move !== "idle" && setMove("idle")} camera="weapon" />
        ) : null}
        {(look.isPending || (item && bundle?.key !== key)) && !modelError && (
          <p className={`muted cs-preview-wait${bundle ? " over" : ""}`}>
            <span className="spinner" aria-hidden="true" /> {tx("openingModel")}
          </p>
        )}
        {(modelError || look.isError || (look.data && !item)) && <p className={`muted cs-preview-wait${bundle ? " over" : ""}`}>{modelError ?? look.data?.modelError ?? tx("noModel")}</p>}
      </div>
      <div className="cs-moves" role="group" aria-label={tx("play")}>
        {MOVES.filter(() => which === "v").map((m) => (
          <button key={m} type="button" className="btn" aria-pressed={move === m} disabled={seqFor(m) == null} onClick={() => (setMove(m), setRound((r) => r + 1))}>
            {tx(`move.${m}`)}
          </button>
        ))}
        {pick && (
          <select className="ws-which" value={which} aria-label={tx("whichModel")} onChange={(e) => setWhich(e.target.value as "v" | "p" | "w")}>
            {(["v", "p", "w"] as const).map((k) => (
              <option key={k} value={k}>
                {tx(`key.model_${k}`)}
              </option>
            ))}
          </select>
        )}
      </div>
    </div>
  );
}

/** The older preview: the view model, and shots at the weapon's pace on a player-sized flat target. */
function FlatFire({ w, baseName, all }: { w: Weapon; baseName: string; all?: Weapon[] }) {
  const [dist, setDist] = useState(DISTANCES[1]);
  const [stance, setStance] = useState<Stance>("still");
  const [hits, setHits] = useState<Hit[]>([]);
  const [firing, setFiring] = useState(false);
  const [shots, setShots] = useState(0);
  const timers = useRef<number[]>([]);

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
    const n = shotsAPull(w);
    const sounds = w.snd_fire.split(/\s+/).filter(Boolean);
    for (let i = 0; i < n; i++) {
      timers.current.push(
        window.setTimeout(() => {
          setShots((s) => s + 1);
          const snd = sounds.length ? sounds[Math.floor(Math.random() * sounds.length)] : null;
          if (snd && !isMuted()) {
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
    timers.current.push(window.setTimeout(() => setFiring(false), n * w.rate * 1000 + 400));
  };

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

  if (isItem(w))
    return (
      <div className="ws-preview">
        <Model w={w} baseName={baseName} />
      </div>
    );
  return (
    <div className="ws-preview">
      <Model w={w} baseName={baseName} shoot={shots} />
      <Charts
        w={w}
        baseName={baseName}
        all={all}
        flat
        range={
          <>
        <button type="button" className="btn" onClick={firing ? stop : testFire}>
          {firing ? tx("stop") : tx("fire")}
        </button>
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
          </>
        }
      />
    </div>
  );
}
