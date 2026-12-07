// One class's traits: a control for every key gm_classes reads from classes.ini, with the game's
// ranges, plain help and the server's problems under the control they're about. Built from Weapon
// Studio's parts: the same rows and folding sections, its sound field, and its behavior and effect
// list editor (LayerForm's ListField) for abilities and passive triggers, driven by the one
// weaponlayer schema.

import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { Segmented } from "../../../ui";
import { customName, customValue, useCustomWeapons, WeaponPicker } from "../common/WeaponPicker";
import { ModelPicker } from "../creatures/Pickers";
import { listModels } from "../creatures/creaturesApi";
import { ListField } from "../weapons/LayerForm";
import { Field, Num, Section, SoundField, useOpen } from "../weapons/WeaponForm";
import { entries, type LayerSchema } from "../weapons/weaponsApi";
import { STOCK } from "../weapons/stock";
import { modelName, modelPath, type Ability, type Class, type Limits, type Problem } from "./classesApi";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

/** The stock weapons and items a class can be given or named with. */
export const STOCK_GIVE: [string, string][] = [["knife", "Knife"], ...STOCK.map((s) => [s.id, s.label] as [string, string]), ["hegrenade", "HE grenade"], ["flashbang", "Flashbang"], ["smokegrenade", "Smoke grenade"], ["c4", "C4"]];
const words = (v: string) => v.split(/\s+/).filter(Boolean);

/** Game (everyone has it) or Custom (players download it), from the game's model list. */
function ModelSource({ name }: { name: string }) {
  const models = useQuery({ queryKey: ["tools", "creatures", "models"], queryFn: ({ signal }) => listModels(signal).then((r) => r.models), staleTime: 60_000, enabled: !!name });
  if (!name) return null;
  const m = models.data?.find((x) => x.path.toLowerCase() === modelPath(name).toLowerCase());
  if (!m) return models.isFetching ? <span className="spinner" aria-hidden="true" /> : null;
  const custom = m.kind === "custom";
  return <span className={custom ? "ws-badge custom" : "ws-badge game"}>{custom ? tr("weapons:file.custom") : tr("weapons:file.game")}</span>;
}

/** A player model field: the shared picker (Game / Custom, Import…), stored as the model's name. */
function PlayerModel({ value, empty, label, onChange }: { value: string; empty: string; label: string; onChange: (v: string) => void }) {
  return (
    <div className="cl-model" aria-label={label} role="group">
      <ModelPicker single emptyLabel={empty} clearLabel={tx("model.clear")} value={modelPath(value)} onChange={(p) => onChange(modelName(p))} />
      <ModelSource name={value} />
    </div>
  );
}

/** Words picked from the weapon classes, stock weapons and your custom ones (allow / forbid). */
function WordsField({ value, classes, label, onChange }: { value: string; classes: string[]; label: string; onChange: (v: string) => void }) {
  const custom = useCustomWeapons();
  const list = words(value);
  const nameOf = (w: string) => (classes.includes(w) ? tx(`wclass.${w}`) : customName(w) ? custom.find((c) => customValue(c.name) === w)?.display || customName(w)! : STOCK_GIVE.find(([v]) => v === w)?.[1] ?? w);
  return (
    <div className="ws-sounds">
      {list.map((w) => (
        <span key={w} className="ws-chip">
          <span>{nameOf(w)}</span>
          <button type="button" className="link inline" aria-label={tx("removeWord", { w: nameOf(w) })} onClick={() => onChange(list.filter((x) => x !== w).join(" "))}>
            ×
          </button>
        </span>
      ))}
      <select
        value=""
        aria-label={label}
        onChange={(e) => {
          if (e.target.value && !list.includes(e.target.value)) onChange([...list, e.target.value].join(" "));
        }}
      >
        <option value="">{tx("addWord")}</option>
        <optgroup label={tx("weaponKinds")}>
          {classes.map((c) => (
            <option key={c} value={c}>
              {tx(`wclass.${c}`)}
            </option>
          ))}
        </optgroup>
        <optgroup label={tr("toolsCommon:weaponPicker.stock")}>
          {STOCK_GIVE.map(([v, l]) => (
            <option key={v} value={v}>
              {l}
            </option>
          ))}
        </optgroup>
        {custom.length > 0 && (
          <optgroup label={tr("toolsCommon:weaponPicker.yours")}>
            {custom.map((c) => (
              <option key={c.name} value={customValue(c.name)}>
                {c.display || c.name}
              </option>
            ))}
          </optgroup>
        )}
      </select>
    </div>
  );
}

function AbilitySlot({ i, a, limits, schema, weapons, problems, onChange }: { i: number; a: Ability; limits: Limits; schema: LayerSchema; weapons: string[]; problems: Problem[]; onChange: (a: Ability) => void }) {
  const set = <K extends keyof Ability>(k: K, v: Ability[K]) => onChange({ ...a, [k]: v });
  const f = (k: string) => `ability${i + 1}${k === "behaviors" ? "" : "_" + k}`;
  const p = (k: string) => problems.filter((x) => x.field === f(k));
  const r = (k: string) => limits.abilityRanges.find((x) => x.key === k) ?? { min: 0, max: 300, whole: false };
  const on = a.behaviors.trim() !== "";
  const passive = a.key === "passive";
  return (
    <div className="cl-ability">
      <Field wide name={tx("ab.behaviors")} note={tx("ab.behaviorsNote")} problems={p("behaviors")}>
        <ListField value={a.behaviors} kind="behaviors" schema={schema} weapons={weapons} label={tx("ab.addBehavior", { n: i + 1 })} onChange={(v) => set("behaviors", v)} />
      </Field>
      {on && (
        <>
          <Field name={tx("ab.name")} note={tx("ab.nameNote")} problems={p("name")}>
            <input className="search" value={a.name} maxLength={limits.maxDisplay} aria-label={tx("ab.nameFor", { n: i + 1 })} placeholder={entries(a.behaviors)[0]?.word ?? ""} onChange={(e) => set("name", e.target.value)} />
          </Field>
          <Field name={tx("ab.key")} note={tx(`abKeyNote.${a.key}`)} problems={p("key")}>
            <select value={a.key} aria-label={tx("ab.keyFor", { n: i + 1 })} onChange={(e) => set("key", e.target.value)}>
              {limits.abilityKeys.map((k) => (
                <option key={k} value={k}>
                  {tx(`abKey.${k}`)}
                </option>
              ))}
            </select>
          </Field>
          {!passive && (
            <>
              <Field name={tx("ab.cd")} note={tx("ab.cdNote", { min: limits.minCd ?? 0.5 })} problems={p("cd")}>
                <Num value={a.cd} min={r("cd").min} max={r("cd").max} step={0.5} sliderMax={120} unit={tx("seconds")} label={tx("ab.cdFor", { n: i + 1 })} onChange={(v) => set("cd", v)} />
              </Field>
              <Field name={tx("ab.uses")} note={tx("ab.usesNote")} problems={p("uses")}>
                <Num value={a.uses} min={r("uses").min} max={r("uses").max} step={1} sliderMax={20} label={tx("ab.usesFor", { n: i + 1 })} onChange={(v) => set("uses", v)} />
              </Field>
            </>
          )}
          <Field name={tx("ab.snd")} problems={p("snd")}>
            <SoundField value={a.snd} max={2} label={tx("ab.sndFor", { n: i + 1 })} onChange={(v) => set("snd", v)} />
          </Field>
          <Field wide name={tx("ab.fx")} note={tx("ab.fxNote")} problems={p("fx")}>
            <ListField value={a.fx} kind="effects" schema={schema} weapons={weapons} label={tx("ab.addEffect", { n: i + 1 })} onChange={(v) => set("fx", v)} />
          </Field>
          <Field name={tx("ab.bot")} note={tx(`abBotNote.${a.bot}`)} problems={p("bot")}>
            <select value={a.bot} aria-label={tx("ab.botFor", { n: i + 1 })} onChange={(e) => set("bot", e.target.value)}>
              {limits.abilityBots.map((k) => (
                <option key={k} value={k}>
                  {tx(`abBot.${k}`)}
                </option>
              ))}
            </select>
          </Field>
        </>
      )}
    </div>
  );
}

/** Passive triggers: a tab each (spawn, kill, hurt...), its behaviors and its effects. */
function Triggers({ c, limits, schema, weapons, problems, onChange, num }: { c: Class; limits: Limits; schema: LayerSchema; weapons: string[]; problems: Problem[]; onChange: (t: Record<string, string>) => void; num: (k: "low_health" | "timer", unit?: string) => JSX.Element }) {
  const [trigger, setTrigger] = useState(limits.triggers[0] ?? "spawn");
  const used = (t: string) => entries(c.triggers[`on_${t}`]).length;
  const set = (k: string, v: string) => {
    const next = { ...c.triggers };
    if (v === "") delete next[k];
    else next[k] = v;
    onChange(next);
  };
  const count = limits.triggers.filter((t) => used(t) > 0).length;
  return (
    <>
      <div className="ws-triggers" role="tablist" aria-label={tx("trg.label")}>
        {limits.triggers.map((t) => (
          <button key={t} type="button" role="tab" aria-selected={t === trigger} className={t === trigger ? "ws-trg on" : "ws-trg"} onClick={() => setTrigger(t)}>
            {tx(`trg.${t}`)}
            {used(t) > 0 && <span className="ws-trg-n">{used(t)}</span>}
            {problems.some((x) => x.field === `on_${t}` || x.field === `fx_${t}`) && <span className="cs-dot err" />}
          </button>
        ))}
      </div>
      <Field wide name={tx(`trg.${trigger}`)} note={tx(`trgNote.${trigger}`)} problems={problems.filter((x) => x.field === `on_${trigger}`)}>
        <ListField value={c.triggers[`on_${trigger}`] ?? ""} kind="behaviors" schema={schema} weapons={weapons} label={tx("trg.addBehavior")} onChange={(v) => set(`on_${trigger}`, v)} />
      </Field>
      {trigger === "low_health" && (
        <Field name={tx("key.low_health")} note={tx("note.low_health")} problems={problems.filter((x) => x.field === "low_health")}>
          {num("low_health")}
        </Field>
      )}
      {trigger === "timer" && (
        <Field name={tx("key.timer")} problems={problems.filter((x) => x.field === "timer")}>
          {num("timer", tx("seconds"))}
        </Field>
      )}
      {used(trigger) > 0 && (
        <Field wide name={tx("trg.fx")} problems={problems.filter((x) => x.field === `fx_${trigger}`)}>
          <ListField value={c.triggers[`fx_${trigger}`] ?? ""} kind="effects" schema={schema} weapons={weapons} label={tx("trg.addEffect")} onChange={(v) => set(`fx_${trigger}`, v)} />
        </Field>
      )}
      <p className="cs-note">{tx("trg.count", { count, max: limits.maxTriggers })}</p>
    </>
  );
}

export function ClassForm({ c, limits, weapons, problems, onChange, readOnly }: { c: Class; limits: Limits; weapons: string[]; problems: Problem[]; onChange: (c: Class) => void; readOnly?: boolean }) {
  const { isOpen, toggle } = useOpen();
  const set = <K extends keyof Class>(k: K, v: Class[K]) => onChange({ ...c, [k]: v });
  const r = (k: string) => limits.ranges.find((x) => x.key === k) ?? { min: 0, max: 100, whole: false };
  const p = (k: string) => problems.filter((x) => x.field === k);
  const count = (keys: string[]) => problems.filter((x) => keys.includes(x.field)).length;
  const num = (k: "health" | "armor" | "speed" | "gravity" | "jump" | "knockback" | "low_health" | "timer" | "limit", unit?: string, sliderMax?: number) => {
    const lim = r(k);
    return <Num value={c[k]} onChange={(v) => set(k, v)} min={lim.min} max={lim.max} step={lim.whole ? 1 : 0.05} unit={unit} sliderMax={sliderMax} label={tx(`key.${k}`)} />;
  };
  const seg = (k: "team" | "side" | "role" | "bot", list: string[]) => <Segmented label={tx(`key.${k}`)} values={list.join(" ")} labels={list.map((x) => tx(`${k}.${x}`)).join("|")} current={c[k]} onPick={(v) => set(k, v)} />;
  const given = words(c.weapons);
  const rows = given.length < limits.maxWeapons ? [...given, ""] : given;
  const schema = limits.layer;
  const abilityKeys = (i: number) => ["", "_name", "_key", "_cd", "_uses", "_snd", "_fx", "_bot"].map((s) => `ability${i + 1}${s}`);
  const setAbility = (i: number, a: Ability) => set("abilities", c.abilities.map((x, j) => (j === i ? a : x)));
  return (
    <fieldset className="ws-form" disabled={readOnly}>
      <Section id="cl-identity" title={tx("section.identity")} open={isOpen("cl-identity")} onToggle={(o) => toggle("cl-identity", o)} problems={count(["display", "desc", "team", "side", "role"])}>
        <Field name={tx("key.display")} note={tx("note.display")} problems={p("display")}>
          <input className="search" value={c.display} maxLength={limits.maxDisplay} aria-label={tx("key.display")} onChange={(e) => set("display", e.target.value)} />
        </Field>
        <Field name={tx("key.desc")} note={tx("note.desc")} problems={p("desc")}>
          <input className="search" value={c.desc} maxLength={limits.maxDesc} aria-label={tx("key.desc")} onChange={(e) => set("desc", e.target.value)} />
        </Field>
        <Field name={tx("key.team")} problems={p("team")}>
          {seg("team", limits.teams)}
        </Field>
        <Field name={tx("key.side")} note={tx("note.side")} problems={p("side")}>
          {seg("side", limits.sides)}
        </Field>
        <Field name={tx("key.role")} note={tx("note.role")} problems={p("role")}>
          {seg("role", limits.roles)}
        </Field>
      </Section>

      <Section id="cl-model" title={tx("section.model")} open={isOpen("cl-model")} onToggle={(o) => toggle("cl-model", o)} problems={count(["model", "model_t", "model_ct", "snd_pick"])}>
        <Field name={tx("key.model")} note={tx("note.model")} problems={p("model")}>
          <PlayerModel value={c.model} empty={tx("model.teamOwn")} label={tx("key.model")} onChange={(v) => set("model", v)} />
        </Field>
        <Field name={tx("key.model_t")} note={tx("note.model_team")} problems={p("model_t")}>
          <PlayerModel value={c.model_t} empty={tx("model.same")} label={tx("key.model_t")} onChange={(v) => set("model_t", v)} />
        </Field>
        <Field name={tx("key.model_ct")} problems={p("model_ct")}>
          <PlayerModel value={c.model_ct} empty={tx("model.same")} label={tx("key.model_ct")} onChange={(v) => set("model_ct", v)} />
        </Field>
        <Field name={tx("key.snd_pick")} note={tx("note.snd_pick")} problems={p("snd_pick")}>
          <SoundField value={c.snd_pick} max={1} label={tx("key.snd_pick")} onChange={(v) => set("snd_pick", v)} />
        </Field>
      </Section>

      <Section id="cl-stats" title={tx("section.stats")} open={isOpen("cl-stats")} onToggle={(o) => toggle("cl-stats", o)} problems={count(["health", "armor", "helmet", "speed", "gravity", "jump", "knockback"])}>
        <Field name={tx("key.health")} note={tx("note.health")} problems={p("health")}>
          {num("health", undefined, 500)}
        </Field>
        <Field name={tx("key.armor")} note={tx("note.armor")} problems={p("armor")}>
          {num("armor")}
        </Field>
        <Field name={tx("key.helmet")} problems={p("helmet")}>
          <label className="tl-check">
            <input type="checkbox" checked={c.helmet >= 1} onChange={(e) => set("helmet", e.target.checked ? 1 : 0)} /> {tx("note.helmet")}
          </label>
        </Field>
        <Field name={tx("key.speed")} note={tx("note.speed", { knife: Math.round(250 * (c.speed || 0)), rifle: Math.round(221 * (c.speed || 0)) })} problems={p("speed")}>
          {num("speed", "×")}
        </Field>
        <Field name={tx("key.gravity")} note={tx("note.gravity")} problems={p("gravity")}>
          {num("gravity", "×")}
        </Field>
        <Field name={tx("key.jump")} note={tx("note.jump", { u: Math.round((45 * (c.jump || 0)) / Math.max(0.1, c.gravity || 1)) })} problems={p("jump")}>
          {num("jump", "×")}
        </Field>
        <Field name={tx("key.knockback")} note={tx("note.knockback")} problems={p("knockback")}>
          {num("knockback", "×")}
        </Field>
      </Section>

      <Section id="cl-weapons" title={tx("section.weapons")} open={isOpen("cl-weapons")} onToggle={(o) => toggle("cl-weapons", o)} problems={count(["weapons", "strip", "allow", "forbid"])}>
        <Field name={tx("key.weapons")} note={tx("note.weapons", { max: limits.maxWeapons })} problems={p("weapons")}>
          <div className="cl-given">
            {rows.map((w, i) => (
              <span key={i} className="cl-given-row">
                <WeaponPicker
                  className="cl-pick"
                  label={tx("givenN", { n: i + 1 })}
                  value={w}
                  stock={[["", w ? tx("noWeapon") : tx("addWeapon")], ...STOCK_GIVE]}
                  onChange={(v) => set("weapons", (v ? rows.map((x, j) => (j === i ? v : x)) : rows.filter((_, j) => j !== i)).filter(Boolean).join(" "))}
                />
              </span>
            ))}
          </div>
        </Field>
        <Field name={tx("key.strip")} problems={p("strip")}>
          <label className="tl-check">
            <input type="checkbox" checked={c.strip >= 1} onChange={(e) => set("strip", e.target.checked ? 1 : 0)} /> {tx("note.strip")}
          </label>
        </Field>
        <Field name={tx("key.allow")} note={tx("note.allow")} problems={p("allow")}>
          <WordsField value={c.allow} classes={limits.weaponClasses} label={tx("key.allow")} onChange={(v) => set("allow", v)} />
        </Field>
        <Field name={tx("key.forbid")} note={tx("note.forbid")} problems={p("forbid")}>
          <WordsField value={c.forbid} classes={limits.weaponClasses} label={tx("key.forbid")} onChange={(v) => set("forbid", v)} />
        </Field>
      </Section>

      {schema &&
        c.abilities.map((a, i) => (
          <Section key={i} id={`cl-ability${i + 1}`} title={a.behaviors.trim() ? tx("section.abilityNamed", { n: i + 1, name: a.name || entries(a.behaviors)[0]?.word || "" }) : tx("section.ability", { n: i + 1 })} open={isOpen(`cl-ability${i + 1}`)} onToggle={(o) => toggle(`cl-ability${i + 1}`, o)} problems={count(abilityKeys(i))}>
            <AbilitySlot i={i} a={a} limits={limits} schema={schema} weapons={weapons} problems={problems} onChange={(x) => setAbility(i, x)} />
          </Section>
        ))}
      {schema && (
        <Section id="cl-passive" title={tx("section.passive")} open={isOpen("cl-passive")} onToggle={(o) => toggle("cl-passive", o)} problems={count([...limits.triggers.flatMap((t) => [`on_${t}`, `fx_${t}`]), "low_health", "timer"])}>
          <Triggers c={c} limits={limits} schema={schema} weapons={weapons} problems={problems} onChange={(t) => set("triggers", t)} num={(k, unit) => num(k, unit)} />
        </Section>
      )}

      <Section id="cl-play" title={tx("section.play")} open={isOpen("cl-play")} onToggle={(o) => toggle("cl-play", o)} problems={count(["limit", "bot", "modes"])}>
        <Field name={tx("key.limit")} note={tx("note.limit")} problems={p("limit")}>
          {num("limit")}
        </Field>
        <Field name={tx("key.bot")} note={tx(`botNote.${c.bot}`)} problems={p("bot")}>
          {seg("bot", limits.bots)}
        </Field>
        <Field name={tx("key.modes")} note={tx("note.modes")} problems={p("modes")}>
          <input className="search mono" value={c.modes} aria-label={tx("key.modes")} placeholder={tx("modesAll")} onChange={(e) => set("modes", e.target.value)} />
        </Field>
      </Section>
    </fieldset>
  );
}
