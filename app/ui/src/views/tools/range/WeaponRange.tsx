// Weapon Studio's test range: the weapon in the hands or from the side, a player to shoot, and a
// button for each thing the weapon does (fire, alt fire, its other triggers; an item's pickup and
// use). Slow motion and replay. What it can't show honestly it says in a line under the picture.

import { useMemo, useRef, useState } from "react";
import { Segmented } from "../../../ui";
import { DISTANCES, type Stance } from "../weapons/shots";
import { isItem, more, type Weapon } from "../weapons/weaponsApi";
import { parseBehaviors } from "./rules";
import { RangeView, type Handle, type Note } from "./RangeView";
import type { Act, Aim, RangeSim, Setup } from "./sim";
import type { View } from "./stage";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "range");
const wx = (k: string, v?: Vars) => tr(k, v, "weapons");

/** play_base_sound: what a weapon without its own fire sound plays */
const BASE_SOUND: Record<string, string> = {
  ak47: "ak47-1", m4a1: "m4a1_unsil-1", galil: "galil-1", famas: "famas-1", aug: "aug-1", sg552: "sg552-1", mp5navy: "mp5-1", p90: "p90-1", ump45: "ump45-1", mac10: "mac10-1", tmp: "tmp-1", m249: "m249-1", m3: "m3-1", xm1014: "xm1014-1",
  awp: "awp1", scout: "scout_fire-1", g3sg1: "g3sg1-1", sg550: "sg550-1", deagle: "deagle-1", usp: "usp_unsil-1", glock18: "glock18-1", p228: "p228-1", fiveseven: "fiveseven-1", elite: "elite_fire",
};
const file = (b: string) => (b === "mp5navy" ? "mp5" : b);

type Seen = { shots: number; bullets: number; landed: number; dealt: number; killedIn: number | null; carrying: number; taken: boolean; busy: boolean };

export function WeaponRange({ w, baseName, all, onFail, modelNote }: { w: Weapon; baseName: string; all: Weapon[]; onFail: () => void; /** under the picture */ modelNote: string }) {
  const item = isItem(w);
  const ref = useRef<Handle>(null);
  const [view, setView] = useState<View>("fp");
  const [dist, setDist] = useState(DISTANCES[0]);
  const [stance, setStance] = useState<Stance>("still");
  const [aim, setAim] = useState<Aim>("target");
  const [slow, setSlow] = useState(false);
  const [notes, setNotes] = useState<Note[]>([]);
  const [seen, setSeen] = useState<Seen | null>(null);
  const setup: Setup = useMemo(() => ({ w, all: all.some((x) => x.name === w.name) ? all.map((x) => (x.name === w.name ? w : x)) : [w, ...all], dist: item ? 200 : dist, stance, aim, seed: 7 }), [w, all, dist, stance, aim, item]);
  const children = all.filter((x) => x.name === more(w, "proj_split") || Object.entries(w.more ?? {}).some(([k, v]) => k.startsWith("on_") && parseBehaviors(v).some((b) => b.kind === "spawn" && b.word === x.name)));
  const projs = [...new Set([w, ...children].filter((x) => x.projectile !== "none").map((x) => x.proj_model.trim() || "models/rpgrocket.mdl"))].filter((p) => /\.mdl$/i.test(p));
  const paths = useMemo(
    () => ({
      view: item ? undefined : w.model_v.trim() || `models/v_${file(baseName)}.mdl`,
      gun: item ? undefined : w.model_p.trim() || `models/p_${file(baseName)}.mdl`,
      me: "models/player/gign/gign.mdl",
      target: "models/player/leet/leet.mdl",
      projs,
      item: item ? more(w, "model_item").trim() || w.model_w.trim() || "models/w_medkit.mdl" : undefined,
    }),
    [item, w.model_v, w.model_p, w.model_w, w.more, baseName, projs.join()], // eslint-disable-line react-hooks/exhaustive-deps
  );
  const tick = (s: RangeSim) => {
    const n: Seen = { shots: s.shots, bullets: s.bullets, landed: s.landed, dealt: Math.round(s.dealt), killedIn: s.killedIn, carrying: s.carrying, taken: !!s.item && s.item.taken >= 0, busy: s.busy };
    setSeen((o) => (o && JSON.stringify(o) === JSON.stringify(n) ? o : n));
  };
  const go = (a: Act) => ref.current?.act(a);
  const trg = (t: string) => parseBehaviors(more(w, `on_${t}`)).length > 0;
  const carry = more(w, "item_use") === "carry";
  const buttons: { act: Act; label: string; primary?: boolean; off?: boolean }[] = item
    ? [{ act: "pickup", label: tx(seen?.taken ? "pickupAgain" : "pickup"), primary: !seen?.carrying }, ...(carry ? [{ act: "use" as Act, label: tx("use"), primary: !!seen?.carrying, off: !seen?.carrying }] : [])]
    : [
        { act: "fire", label: tx("fire"), primary: true },
        ...(trg("secondary") || more(w, "proj_remote") === "1" || w.zoom > 0 ? [{ act: "alt" as Act, label: tx("alt") }] : []),
        ...(trg("reload") ? [{ act: "reloadkey" as Act, label: tx("reloadKey") }] : []),
        ...(trg("held") ? [{ act: "held" as Act, label: tx("held") }] : []),
        ...(trg("timer") ? [{ act: "timer" as Act, label: tx("timer") }] : []),
        { act: "reload", label: wx("move.reload") },
        { act: "draw", label: wx("move.draw") },
      ];
  const result = item ? "" : !seen?.shots ? tx("pressFire") : [seen.bullets ? tx("result", { hits: seen.landed, of: Math.max(seen.bullets, seen.landed), dmg: seen.dealt }) : seen.dealt ? tx("dealt", { dmg: seen.dealt }) : seen.busy ? "…" : tx("noDamage"), seen.killedIn != null ? tx(seen.killedIn < 0.01 ? "killedOne" : "killed", { secs: seen.killedIn.toFixed(2) }) : ""].filter(Boolean).join(" ");
  return (
    <div className="rg" data-testid="range">
      <div className="rg-frame">
        <RangeView ref={ref} setup={setup} paths={paths} view={item ? "side" : view} speed={slow ? 0.2 : 1} inset={!item && dist >= 400} baseSound={BASE_SOUND[baseName] ? `weapons/${BASE_SOUND[baseName]}.wav` : undefined} label={tx(item ? "labelItem" : "label", { name: w.display || w.name })} onTick={tick} onNotes={setNotes} onFail={onFail} />
        {!item && (
          <div className="rg-top">
            <Segmented label={tx("view")} values="fp side" labels={[tx("viewFp"), tx("viewSide")].join("|")} current={view} onPick={(v) => setView(v as View)} />
          </div>
        )}
      </div>
      <div className="rg-buttons" role="group" aria-label={tx("doIt")}>
        {buttons.map((b) => (
          <button key={b.act} type="button" className={`btn${b.primary ? " primary" : ""}`} disabled={b.off} onClick={() => go(b.act)}>
            {b.label}
          </button>
        ))}
        <span className="rg-gap" />
        <button type="button" className="btn small" onClick={() => ref.current?.replay()}>
          {tx("replay")}
        </button>
        <button type="button" className={`btn small${slow ? " primary" : ""}`} aria-pressed={slow} onClick={() => setSlow(!slow)}>
          {tx("slow")}
        </button>
        <button type="button" className="btn small" onClick={() => ref.current?.reset()}>
          {tx("reset")}
        </button>
      </div>
      <div className="rg-notes" role="status">
        {result && <p>{result}</p>}
        {notes.map((n) => (
          <p key={n.id} className="rg-note">
            {n.text}
          </p>
        ))}
      </div>
      {!item && (
        <div className="rg-set">
          <Segmented label={wx("distance")} values={DISTANCES.join(" ")} labels={DISTANCES.map((d) => wx("meters", { n: Math.round(d * 0.0254) })).join("|")} current={String(dist)} onPick={(v) => setDist(Number(v))} />
          <Segmented label={tx("aim")} values="target floor wall" labels={[tx("aimTarget"), tx("aimFloor"), tx("aimWall")].join("|")} current={aim} onPick={(v) => setAim(v as Aim)} />
          <Segmented label={wx("stanceLabel")} values="still moving air ducking" labels={[wx("stance.still"), wx("stance.moving"), wx("stance.air"), wx("stance.ducking")].join("|")} current={stance} onPick={(v) => setStance(v as Stance)} />
        </div>
      )}
      <p className="cs-note muted">
        {modelNote} {tx(item ? "honestItem" : "honest")}
      </p>
    </div>
  );
}
