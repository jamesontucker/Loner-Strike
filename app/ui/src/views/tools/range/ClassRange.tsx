// Class Studio's test range: the class's player model beside a stock player. Run and Jump compare
// the two; each ability has a button that plays it (its movement, effects, what it does to the one
// it's aimed at) and shows its cooldown. What can't be shown is said under the picture.

import { useEffect, useMemo, useRef, useState } from "react";
import type { Class } from "../classes/classesApi";
import { classEdit } from "./edited";
import { useEditPlay } from "./useEditPlay";
import { RangeView, type Handle, type Note } from "./RangeView";
import type { Act, RangeSim, Setup } from "./sim";
import { tr, type Vars } from "../../../i18n";
import { STOCK } from "../weapons/stock";
const tx = (k: string, v?: Vars) => tr(k, v, "range");
const cx = (k: string, v?: Vars) => tr(k, v, "classes");

const DIST = 420;
/** (a number being typed may be empty or out of range) */
const within = (v: number, lo: number, hi: number, none: number) => (Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : none);

export function ClassRange({ c, path, onFail }: { c: Class; /** the player model on show */ path: string; onFail: () => void }) {
  const ref = useRef<Handle>(null);
  const [slow, setSlow] = useState(false);
  const [notes, setNotes] = useState<Note[]>([]);
  const setup: Setup = useMemo(
    () => ({
      w: null,
      all: [],
      dist: DIST,
      stance: "still",
      aim: "target",
      seed: 7,
      cls: { speed: within(c.speed, 0.3, 2, 1), jump: within(c.jump, 0.5, 3, 1), gravity: within(c.gravity, 0.1, 3, 1), knockback: within(c.knockback, 0, 5, 1), health: within(c.health, 1, 10000, 100), armor: within(c.armor, 0, 255, 0), helmet: c.helmet >= 1, abilities: c.abilities.map((a) => ({ behaviors: a.behaviors, fx: a.fx, key: a.key, cd: a.cd || 0, snd: a.snd })), triggers: c.triggers },
    }),
    [c],
  );
  const gun = c.weapons.split(/\s+/).find((x) => STOCK.some((g) => g.id === x));
  const paths = useMemo(() => ({ me: path, gun: gun ? `models/p_${gun === "mp5navy" ? "mp5" : gun}.mdl` : undefined, stock: /\/gign\.mdl$/.test(path) ? undefined : "models/player/gign/gign.mdl", target: "models/player/leet/leet.mdl", projs: [] }), [path, gun]);
  // a spent ability cools down for as long as the game has it; Reset makes every one ready
  const used = useRef<number[]>([]);
  // (a replay spends nothing)
  const again = useRef(false);
  const [ready, setReady] = useState<number[]>([]);
  const [now, setNow] = useState(0);
  const tick = (s: RangeSim) => {
    const spent = c.abilities.map((a, i) => (s.used[i] ?? 0) > (used.current[i] ?? 0) && a.key !== "passive" && a.cd > 0);
    used.current = [...s.used];
    if (again.current || !spent.some(Boolean)) return;
    const t = Date.now();
    setNow(t);
    setReady((o) => c.abilities.map((a, i) => (spent[i] ? t + a.cd * 1000 : (o[i] ?? 0))));
  };
  const cooling = ready.some((r) => r > now);
  useEffect(() => {
    if (!cooling) return;
    const id = setInterval(() => setNow(Date.now()), 250);
    return () => clearInterval(id);
  }, [cooling]);
  const left = (i: number) => Math.max(0, Math.ceil(((ready[i] ?? 0) - now) / 1000));
  const go = (a: Act) => {
    again.current = false;
    ref.current?.act(a);
  };
  const cue = useEditPlay(c, classEdit, (a) => {
    again.current = true;
    ref.current?.act(a, "edit");
  });
  const abilities = c.abilities.map((a, i) => ({ a, i })).filter(({ a }) => a.behaviors.trim());
  const triggers = Object.keys(c.triggers).filter((k) => k.startsWith("on_") && c.triggers[k].trim()).map((k) => k.slice(3));
  return (
    <div className="rg" data-testid="range">
      <div className={`rg-frame${cue ? " rg-edited" : ""}`}>
        <RangeView ref={ref} setup={setup} paths={paths} view="side" speed={slow ? 0.2 : 1} inset={false} label={tx("labelClass", { name: c.display || c.name })} onTick={tick} onNotes={setNotes} onFail={onFail} />
        {!notes.length && <p className="rg-who" aria-hidden="true">{tx("whoIsWho")}</p>}
        <div className="rg-notes" role="status">
          {notes.map((n) => (
            <p key={n.id} className="rg-note">
              {n.text}
            </p>
          ))}
        </div>
      </div>
      <div className="rg-buttons" role="group" aria-label={tx("doIt")}>
        {abilities.map(({ a, i }) => (
          <button key={i} type="button" className="btn rg-ability" disabled={left(i) > 0} title={a.cd > 0 && a.key !== "passive" ? tx("cooldown", { secs: a.cd }) : undefined} onClick={() => go(`ability${i + 1}`)}>
            {tx("playAbility", { name: a.name || tx("abilityN", { n: i + 1 }) })}
            <span className="rg-key">
              {cx(`abKeyShort.${a.key}`)}
              {a.cd > 0 && a.key !== "passive" ? ` · ${left(i) > 0 ? tx("readyIn", { secs: left(i) }) : tx("secs", { n: a.cd })}` : ""}
            </span>
          </button>
        ))}
        {triggers.map((t) => (
          <button key={t} type="button" className="btn" onClick={() => go(`trigger_${t}`)}>
            {tx("playTrigger", { name: cx(`trg.${t}`) })}
          </button>
        ))}
        <button type="button" className="btn" onClick={() => go("race")}>
          {tx("race")}
        </button>
        <button type="button" className="btn" onClick={() => go("jump")}>
          {tx("jump")}
        </button>
        <button type="button" className="btn" title={tx("getShotNote")} onClick={() => go("shot")}>
          {tx("getShot")}
        </button>
        <span className="rg-play">
        <button type="button" className="btn" onClick={() => ((again.current = true), ref.current?.replay())}>
          {tx("replay")}
        </button>
        <button type="button" className="btn" aria-pressed={slow} onClick={() => setSlow(!slow)}>
          {tx("slow")}
        </button>
        <button type="button" className="btn" onClick={() => (ref.current?.reset(), setReady([]))}>
          {tx("reset")}
        </button>
        </span>
      </div>
    </div>
  );
}
