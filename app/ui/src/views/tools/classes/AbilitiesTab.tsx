// Abilities: up to three slots, each a power on one of the game's keys. A slot says what it is, its
// key and its cooldown, and plays it in the preview; opened, it has the few sliders that matter.
// What happens by itself (a trigger) and the exact numbers are under More.

import { useState } from "react";
import { ListField } from "../weapons/LayerForm";
import { SoundField } from "../weapons/WeaponForm";
import { entries, type LayerSchema } from "../weapons/weaponsApi";
import type { Act } from "../range/sim";
import { AbilityTimeline } from "./ClassCharts";
import type { Ability, Class, Limits, Problem } from "./classesApi";
import { Block, Gallery, More, Problems, Slide } from "./parts";
import { PowerIcon, PowerSliders } from "./powers";
import { ABILITIES, presetFor } from "./presets";
import { Chart } from "./StatsTab";
import type { TabProps } from "./Editor";
import { hasText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const word = (a: Ability) => entries(a.behaviors)[0]?.word ?? "";
const nameOf = (a: Ability) => a.name || (hasText(`bh.${word(a)}`, "weapons") ? tr(`weapons:bh.${word(a)}`) : word(a));

function PowerGallery({ c, i, schema, onPick, onClose }: { c: Class; i: number; schema: LayerSchema; onPick: (a: Ability, own: boolean) => void; onClose: () => void }) {
  const card = (id: string, pick: () => void, label?: string) => (
    <button key={id} type="button" className="cl-power" data-preset={id} aria-label={label} onClick={pick}>
      <PowerIcon of={id} />
      <strong>{tx(`preset.${id}`)}</strong>
      <span>{tx(`presetNote.${id}`)}</span>
    </button>
  );
  return (
    <Gallery title={tx("pickPower")} onClose={onClose}>
      <div className="cl-powers">
        {ABILITIES.filter((x) => schema.behaviors.some((b) => b.behavior === x.ability.behaviors.split(" ")[0])).map((x) => card(x.id, () => onPick(presetFor(x.id, tx(`preset.${x.id}`), c, i), false)))}
        {card("own", () => onPick({ ...c.abilities[i], name: "", behaviors: "knockback" }, true))}
      </div>
    </Gallery>
  );
}

function Slot({ i, a, c, limits, schema, weapons, problems, open, own, canPlay, readOnly, onOpen, onPlay, onSwap, onChange }: { i: number; a: Ability; c: Class; limits: Limits; schema: LayerSchema; weapons: string[]; problems: Problem[]; open: boolean; own: boolean; canPlay: boolean; readOnly?: boolean; onOpen: () => void; onPlay: () => void; onSwap: () => void; onChange: (a: Ability) => void }) {
  const set = <K extends keyof Ability>(k: K, v: Ability[K]) => onChange({ ...a, [k]: v });
  const p = (k: string) => problems.filter((x) => x.field === `ability${i + 1}${k && "_" + k}`);
  const r = (k: string) => limits.abilityRanges.find((x) => x.key === k) ?? { min: 0, max: 300, whole: false };
  const passive = a.key === "passive";
  const same = !passive && c.abilities.some((x, j) => j !== i && x.behaviors.trim() && x.key === a.key);
  const mine = problems.filter((x) => new RegExp(`^ability${i + 1}(_|$)`).test(x.field));
  return (
    <div className={`cl-slot${open ? " open" : ""}`} data-slot={i + 1} role="group" aria-label={tx("slotAria", { n: i + 1, name: nameOf(a) })}>
      <div className="cl-slot-head">
        <button type="button" className="cl-slot-btn" aria-expanded={open} onClick={onOpen}>
          <PowerIcon of={word(a)} />
          <span>
            <strong>{nameOf(a)}</strong>
            <small>
              {tx(`keyPlain.${a.key}`)}
              {!passive && Number.isFinite(a.cd) && ` · ${tx("everySecs", { secs: a.cd })}`}
            </small>
          </span>
          {mine.some((x) => x.error) && <span className="cs-dot err" title={tx("somethingToFix")} />}
          <svg className="cl-chev" viewBox="0 0 24 24" aria-hidden="true">
            <path d="M8 5l8 7-8 7z" fill="currentColor" />
          </svg>
        </button>
        {canPlay && (
          <button type="button" className="btn small cl-play" aria-label={tx("playNamed", { name: nameOf(a) })} title={tx("playHere")} onClick={onPlay}>
            <svg viewBox="0 0 24 24" fill="currentColor" aria-hidden="true">
              <path d="M6 3.5v17l14-8.5z" />
            </svg>
          </button>
        )}
      </div>
      {open && (
        <fieldset className="cl-slot-in" disabled={readOnly}>
          <PowerSliders value={a.behaviors} onChange={(v) => set("behaviors", v)} />
          {!passive && <Slide label={tx("ab.cd")} value={a.cd} min={r("cd").min} max={r("cd").max} top={60} step={0.5} unit={tx("seconds")} problems={p("cd")} onChange={(v) => set("cd", v)} />}
          <label className="cl-field">
            <span>{tx("ab.key")}</span>
            <select value={a.key} aria-label={tx("ab.keyFor", { n: i + 1 })} onChange={(e) => set("key", e.target.value)}>
              {limits.abilityKeys.map((k) => (
                <option key={k} value={k}>
                  {tx(`keyPlain.${k}`)}
                </option>
              ))}
            </select>
          </label>
          {same && <p className="cs-warning">{tx("ab.sameKey")}</p>}
          <Problems list={p("key")} />
          <label className="cl-field">
            <span>{tx("ab.name")}</span>
            <input className="search" value={a.name} maxLength={limits.maxDisplay} aria-label={tx("ab.nameFor", { n: i + 1 })} placeholder={nameOf({ ...a, name: "" })} onChange={(e) => set("name", e.target.value)} />
          </label>
          <Problems list={p("name")} />
          <More open={own || ["", "uses", "snd", "fx", "bot"].some((k) => p(k).length > 0)} hint={tx("moreHints.ability")}>
            {!passive && <Slide label={tx("ab.uses")} value={a.uses} min={r("uses").min} max={r("uses").max} top={20} says={a.uses > 0 ? "" : tx("noLimit")} problems={p("uses")} onChange={(v) => set("uses", v)} />}
            <Block title={tx("ab.snd")} problems={p("snd")}>
              <SoundField value={a.snd} max={2} label={tx("ab.sndFor", { n: i + 1 })} onChange={(v) => set("snd", v)} />
            </Block>
            <Block title={tx("ab.fx")} problems={p("fx")}>
              <ListField value={a.fx} kind="effects" schema={schema} weapons={weapons} label={tx("ab.addEffect", { n: i + 1 })} onChange={(v) => set("fx", v)} />
            </Block>
            <label className="cl-field">
              <span>{tx("ab.bot")}</span>
              <select value={a.bot} aria-label={tx("ab.botFor", { n: i + 1 })} onChange={(e) => set("bot", e.target.value)}>
                {limits.abilityBots.map((k) => (
                  <option key={k} value={k}>
                    {tx(`abBot.${k}`)}
                  </option>
                ))}
              </select>
            </label>
            <Problems list={p("bot")} />
            <Block title={tx("ab.behaviors")} note={tx("ab.behaviorsNote")} problems={p("")}>
              <ListField value={a.behaviors} kind="behaviors" schema={schema} weapons={weapons} label={tx("ab.addBehavior", { n: i + 1 })} onChange={(v) => set("behaviors", v)} />
            </Block>
          </More>
          {!readOnly && (
            <div className="cl-under">
              <button type="button" className="btn small" onClick={onSwap}>
                {tx("ab.swap")}
              </button>
              <button type="button" className="btn small danger" onClick={() => onChange({ ...a, behaviors: "", name: "", snd: "", fx: "" })}>
                {tx("ab.takeOut")}
              </button>
            </div>
          )}
        </fieldset>
      )}
    </div>
  );
}

/** What happens by itself: pick the moment, then what it does. */
function Moments({ c, set, p, limits, schema, weapons, canPlay, onPlay }: TabProps & { schema: LayerSchema; weapons: string[]; canPlay: boolean; onPlay: (a: Act) => void }) {
  const used = (t: string) => entries(c.triggers[`on_${t}`]).length;
  const [at, setAt] = useState(limits.triggers.find((t) => used(t)) ?? limits.triggers[0] ?? "spawn");
  const put = (k: string, v: string) => {
    const next = { ...c.triggers };
    if (v === "") delete next[k];
    else next[k] = v;
    set("triggers", next);
  };
  const num = (k: "low_health" | "timer", unit?: string) => {
    const r = limits.ranges.find((x) => x.key === k) ?? { min: 1, max: 100, whole: true };
    return <Slide label={tx(`key.${k}`)} value={c[k]} min={r.min} max={r.max} top={k === "timer" ? 60 : undefined} step={r.whole ? 1 : 0.5} unit={unit} problems={p(k)} onChange={(v) => set(k, v)} />;
  };
  return (
    <>
      <label className="cl-field">
        <span>{tx("trg.label")}</span>
        <select value={at} aria-label={tx("trg.label")} onChange={(e) => setAt(e.target.value)}>
          {limits.triggers.map((t) => (
            <option key={t} value={t}>
              {tx(`trg.${t}`)}
              {used(t) ? " ●" : ""}
            </option>
          ))}
        </select>
      </label>
      {at === "low_health" && num("low_health")}
      {at === "timer" && num("timer", tx("seconds"))}
      <ListField key={at} value={c.triggers[`on_${at}`] ?? ""} kind="behaviors" schema={schema} weapons={weapons} label={tx("trg.addBehavior")} onChange={(v) => put(`on_${at}`, v)} />
      <Problems list={p(`on_${at}`)} />
      {used(at) > 0 && (
        <Block title={tx("ab.fx")} problems={p(`fx_${at}`)}>
          <ListField key={at} value={c.triggers[`fx_${at}`] ?? ""} kind="effects" schema={schema} weapons={weapons} label={tx("trg.addEffect")} onChange={(v) => put(`fx_${at}`, v)} />
        </Block>
      )}
      {used(at) > 0 && canPlay && (
        <div className="cl-under">
          <button type="button" className="btn small" onClick={() => onPlay(`trigger_${at}`)}>
            {tx("playHere")}
          </button>
        </div>
      )}
    </>
  );
}

export function AbilitiesTab(t: TabProps & { weapons: string[]; canPlay: boolean; onPlay: (a: Act) => void }) {
  const { c, set, p, limits, problems, readOnly, weapons, canPlay, onPlay } = t;
  const schema = limits.layer;
  const broken = c.abilities.findIndex((_, i) => problems.some((x) => x.error && x.field.startsWith(`ability${i + 1}`)));
  const [open, setOpen] = useState(broken);
  const [picking, setPicking] = useState<number | null>(null);
  const [own, setOwn] = useState(-1);
  if (!schema) return null;
  const on = (i: number) => c.abilities[i].behaviors.trim() !== "";
  const put = (i: number, a: Ability) => set("abilities", c.abilities.map((x, j) => (j === i ? a : x)));
  const free = c.abilities.findIndex((_, i) => !on(i));
  const reacts = limits.triggers.filter((x) => entries(c.triggers[`on_${x}`]).length > 0);
  const triggerFields = [...limits.triggers.flatMap((x) => [`on_${x}`, `fx_${x}`]), "low_health", "timer"];
  return (
    <>
      <div className="cl-slots">
        {c.abilities.map((a, i) =>
          on(i) ? (
            <Slot
              key={i} i={i} a={a} c={c} limits={limits} schema={schema} weapons={weapons} problems={problems} readOnly={readOnly} canPlay={canPlay}
              open={open === i} own={own === i}
              onOpen={() => setOpen(open === i ? -1 : i)}
              onPlay={() => onPlay(`ability${i + 1}`)}
              onSwap={() => setPicking(i)}
              onChange={(x) => put(i, x)}
            />
          ) : (
            <button key={i} type="button" className={`cl-slot cl-slot-empty${i === free ? " next" : ""}`} data-slot={i + 1} disabled={readOnly} onClick={() => setPicking(i)}>
              {tx("plusAbility")}
            </button>
          ),
        )}
      </div>
      <More label={tx("moreHints.moments")} hint={reacts.map((x) => tx(`trgWhen.${x}`)).join(", ") || tx("moreHints.momentsHint")} open={triggerFields.some((f) => p(f).length > 0)}>
        <fieldset className="cl-plain" disabled={readOnly}>
          <Moments {...t} schema={schema} />
        </fieldset>
      </More>
      <More label={tx("moreHints.timing")} hint={tx("moreHints.timingHint")}>
        <Chart c={c} of={AbilityTimeline} />
      </More>
      {picking !== null && (
        <PowerGallery
          c={c} i={picking} schema={schema}
          onClose={() => setPicking(null)}
          onPick={(a, build) => {
            put(picking, a);
            setOwn(build ? picking : -1);
            setOpen(picking);
            setPicking(null);
            // (seen at once: that's what it does)
            const n = picking + 1;
            setTimeout(() => onPlay(`ability${n}`), 350);
          }}
        />
      )}
    </>
  );
}
