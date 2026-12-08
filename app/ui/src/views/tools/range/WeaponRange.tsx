// Weapon Studio's test range: the weapon in the hands or from the side, a player to shoot, and a
// button for each thing the weapon does (fire, alt fire, its other triggers; an item's pickup and
// use). Slow motion and replay. What it can't show honestly it says in a line under the picture.

import { useEffect, useMemo, useRef, useState, type KeyboardEvent, type PointerEvent } from "react";
import { Segmented } from "../../../ui";
import { RANGES, type Stance } from "../weapons/shots";
import { isItem, more, type Weapon } from "../weapons/weaponsApi";
import { parseBehaviors } from "./rules";
import { weaponEdit } from "./edited";
import { caption } from "./caption";
import { useKept } from "./kept";
import { RangeInfo } from "./RangeInfo";
import { isOn, layers, layersFor, type Layer } from "./layers";
import { MuteButton } from "./MuteButton";
import { ViewMenu } from "./ViewMenu";
import { useEditPlay } from "./useEditPlay";
import { RangeView, type Handle, type Note } from "./RangeView";
import { autoDoes, TARGETS, type Act, type Aim, type RangeSim, type Setup, type Staged, type Target } from "./sim";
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

type Seen = { shots: number; bullets: number; landed: number; dealt: number; killedIn: number | null; carrying: number; taken: boolean; busy: boolean; };

export function WeaponRange({ w, baseName, all, onFail }: { w: Weapon; baseName: string; all: Weapon[]; onFail: () => void }) {
  const item = isItem(w);
  // (moving, in the air or ducking only changes the spread)
  const spreads = w.spread !== "laser" && w.spread_deg > 0;
  const ref = useRef<Handle>(null);
  const [view, setView] = useState<View>("fp");
  const [dist, setDist] = useKept("dist", RANGES[1], (v) => RANGES.includes(v as number));
  const [target, setTarget] = useKept<Target>("target", "auto", (v) => TARGETS.includes(v as Target));
  const [staged, setStaged] = useKept<Partial<Record<Staged, boolean>>>("staged", {}, (v) => !!v && typeof v === "object");
  const [said, setSaid] = useState("");
  useEffect(() => {
    if (!said) return;
    const id = setTimeout(() => setSaid(""), 2200);
    return () => clearTimeout(id);
  }, [said]);
  const [stance, setStance] = useState<Stance>("still");
  const [aim, setAim] = useState<Aim>("target");
  const [slow, setSlow] = useState(false);
  const [notes, setNotes] = useState<Note[]>([]);
  const [seen, setSeen] = useState<Seen | null>(null);
  const setup: Setup = useMemo(() => ({ w, all: all.some((x) => x.name === w.name) ? all.map((x) => (x.name === w.name ? w : x)) : [w, ...all], dist: item ? 200 : dist, stance: spreads ? stance : "still", aim, seed: 7, target: item ? "auto" : target, staged }), [w, all, dist, stance, aim, item, spreads, target, staged]);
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
  const cue = useEditPlay(w, (a, b) => {
    const e = weaponEdit(a, b);
    return e && { ...e, text: caption(a, b) };
  }, (e) => {
    for (let i = 0; i < e.times; i++) ref.current?.act(e.act, "edit");
    if (item && more(w, "item_use") === "carry") setTimeout(() => ref.current?.act("use", "edit"), 1600);
  }, 450, (e) => setSaid(e.text));
  useEffect(() => setSaid(""), [w.name]);
  const trigger = useTrigger(go);
  useHint();
  const trg = (t: string) => parseBehaviors(more(w, `on_${t}`)).length > 0;
  const carry = more(w, "item_use") === "carry";
  const buttons: { act: Act; label: string; off?: boolean }[] = item
    ? [{ act: "pickup", label: tx(seen?.taken ? "pickupAgain" : "pickup") }, ...(carry ? [{ act: "use" as Act, label: tx("use"), off: !seen?.carrying }] : [])]
    : [
        { act: "fire", label: tx("fire") },
        ...(trg("secondary") || more(w, "proj_remote") === "1" || w.zoom > 0 ? [{ act: "alt" as Act, label: tx("alt") }] : []),
        ...(trg("reload") ? [{ act: "reloadkey" as Act, label: tx("reloadKey") }] : []),
        ...(trg("held") ? [{ act: "held" as Act, label: tx("held") }] : []),
        ...(trg("timer") ? [{ act: "timer" as Act, label: tx("timer") }] : []),
        { act: "reload", label: wx("move.reload") },
        { act: "draw", label: wx("move.draw") },
      ];
  const result = item || !seen?.shots ? "" : [seen.bullets ? tx("result", { hits: seen.landed, of: Math.max(seen.bullets, seen.landed), dmg: seen.dealt }) : seen.dealt ? tx("dealt", { dmg: seen.dealt }) : seen.busy ? "…" : tx("noDamage"), seen.killedIn != null ? tx(seen.killedIn < 0.01 ? "killedOne" : "killed", { secs: seen.killedIn.toFixed(2) }) : ""].filter(Boolean).join(" ");
  const does = autoDoes(setup);
  const overlays = layersFor(setup);
  return (
    <div className="rg" data-testid="range">
      <div className={`rg-frame${cue ? " rg-edited" : ""}`}>
        <RangeView ref={ref} setup={setup} paths={paths} view={item ? "side" : view} speed={slow ? 0.2 : 1} inset={!item && dist >= 400} baseSound={BASE_SOUND[baseName] ? `weapons/${BASE_SOUND[baseName]}.wav` : undefined} label={tx(item ? "labelItem" : "label", { name: w.display || w.name })} onTick={tick} onNotes={setNotes} onFail={onFail} />
        <div className="rg-top">
          {!item && (
            <Segmented label={tx("view")} values="fp side" labels={[tx("viewFp"), tx("viewSide")].join("|")} current={view} onPick={(v) => setView(v as View)} />
          )}
          <ViewMenu place="weapon" layers={overlays.layers.filter((l) => l !== "wait" || view === "fp")} measures={overlays.measures} />
          <MuteButton />
        </div>
        <p className="rg-caption" role="status">
          {isOn("weapon", "caption") ? said : ""}
        </p>
        <div className="rg-notes" role="status">
          <p>{result}</p>
          {notes.map((n) => (
            <p key={n.id} className="rg-note">
              {n.text}
            </p>
          ))}
        </div>
      </div>
      <div className="rg-buttons" role="group" aria-label={tx("doIt")}>
        {buttons.map((b) => (
          <button key={b.act} type="button" className={`btn${b.act === "fire" ? " rg-fire" : ""}`} disabled={b.off} {...(b.act === "fire" ? { ...trigger, title: w.fire_mode === "auto" ? tx("holdToFire") : undefined } : { onClick: () => go(b.act) })}>
            {b.label}
          </button>
        ))}
        <span className="rg-play">
        <button type="button" className="btn" onClick={() => ref.current?.replay()}>
          {tx("replay")}
        </button>
        <button type="button" className="btn" aria-pressed={slow} onClick={() => setSlow(!slow)}>
          {tx("slow")}
        </button>
        <button type="button" className="btn" onClick={() => ref.current?.reset()}>
          {tx("reset")}
        </button>
        </span>
      </div>
      <div className="rg-set">
        {!item && (
          <>
          <Pick label={wx("distance")} value={String(dist)} options={RANGES.map((d) => [String(d), d === RANGES[0] ? tx("pointBlank") : wx("meters", { n: Math.round(d * 0.0254) })])} onPick={(v) => setDist(Number(v))} />
          <Pick label={tx("aim")} value={aim} options={[["target", tx("aimTarget")], ["head", tx("aimHead")], ["floor", tx("aimFloor")], ["wall", tx("aimWall")]]} onPick={(v) => setAim(v as Aim)} />
          {spreads && <Pick label={wx("stanceLabel")} value={stance} options={(["still", "moving", "air", "ducking"] as Stance[]).map((x) => [x, wx(`stance.${x}`)])} onPick={(v) => setStance(v as Stance)} />}
          <Pick label={tx("target")} value={target} options={TARGETS.map((t) => [t, t === "auto" ? tx("targetAuto", { does: tx(`does.${does}`) }) : tx(`targets.${t}`)])} onPick={(v) => setTarget(v as Target)} />
          </>
        )}
        <RangeInfo setup={setup} onStaged={(k, on) => setStaged({ ...staged, [k]: on })} doing={target === "auto" ? tx(`doing.${does}`) : undefined} />
      </div>
    </div>
  );
}

function Pick({ label, value, options, onPick }: { label: string; value: string; options: [string, string][]; onPick: (v: string) => void }) {
  return (
    <label>
      {label}
      <select value={value} aria-label={label} onChange={(e) => onPick(e.target.value)}>
        {options.map(([v, l]) => (
          <option key={v} value={v}>
            {l}
          </option>
        ))}
      </select>
    </label>
  );
}

/** A setting being adjusted shows its measurement while it's in hand, if it has one. */
const SHOWS: Record<string, Layer> = { spread_deg: "cones", spread_deg_pattern: "cones", recoil: "cones", range: "reach", range_mod: "reach", proj_speed: "flight", proj_gravity: "flight", effect_radius: "areas", effect_damage: "areas", headshot: "bodies" };
const SHOWS_MORE: Record<string, Layer> = { cone_area: "cones", cone_range: "cones", proj_accel: "flight", proj_drag: "flight", proj_bounces: "flight", proj_elastic: "flight", proj_friction: "flight", proj_life: "flight", proj_fuse: "flight", proj_split_count: "flight", proj_split_spread: "flight", proj_mine: "areas", chain: "areas", chain_range: "areas" };
function useHint() {
  useEffect(() => {
    const by = new Map([...Object.entries(SHOWS).map(([k, l]) => [wx(`key.${k}`), l] as const), ...Object.entries(SHOWS_MORE).map(([k, l]) => [wx(`layer.key.${k}`), l] as const)]);
    const numbered = new Map([...by].map(([k, l]) => [wx("number", { label: k }), l]));
    const focus = (e: FocusEvent) => {
      const el = e.target as Element, name = el instanceof HTMLInputElement ? el.getAttribute("aria-label") : null;
      layers.hint((name && (by.get(name) ?? numbered.get(name))) || null);
    };
    const blur = () => layers.hint(null);
    document.addEventListener("focusin", focus);
    document.addEventListener("focusout", blur);
    return () => {
      document.removeEventListener("focusin", focus);
      document.removeEventListener("focusout", blur);
      layers.hint(null);
    };
  }, []);
}

/** The Fire button is the trigger: down while the pointer or a key is, up when it's let go. A quick
 *  click is a tap. (What presses it without either, like a screen reader, fires once.) */
function useTrigger(go: (a: Act) => void) {
  const since = useRef(0), keyed = useRef(false);
  const down = () => {
    if (since.current) return;
    since.current = performance.now();
    go("press");
  };
  const up = () => {
    if (!since.current) return;
    go(performance.now() - since.current < 250 ? "tap" : "release");
    since.current = 0;
  };
  const latest = useRef(up);
  latest.current = up;
  // (let go of anywhere, or the window left)
  useEffect(() => {
    const f = () => latest.current();
    window.addEventListener("blur", f);
    return () => window.removeEventListener("blur", f);
  }, []);
  return {
    onPointerDown: (e: PointerEvent<HTMLButtonElement>) => {
      if (e.button !== 0) return;
      e.currentTarget.setPointerCapture?.(e.pointerId);
      down();
    },
    onPointerUp: up,
    onPointerCancel: up,
    onLostPointerCapture: up,
    onContextMenu: (e: { preventDefault: () => void }) => e.preventDefault(),
    onKeyDown: (e: KeyboardEvent) => {
      if (e.key !== " " && e.key !== "Enter") return;
      e.preventDefault();
      keyed.current = true;
      if (!e.repeat) down();
    },
    onKeyUp: (e: KeyboardEvent) => {
      if (e.key !== " " && e.key !== "Enter") return;
      e.preventDefault();
      up();
      keyed.current = false;
    },
    onBlur: up,
    onClick: (e: { detail: number }) => {
      if (e.detail === 0 && !keyed.current) go("fire");
    },
  };
}
