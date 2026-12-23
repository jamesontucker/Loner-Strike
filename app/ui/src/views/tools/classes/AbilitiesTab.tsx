// Abilities: powers on the game's keys, as many as the game takes (limits.maxAbilities). Three places
// wait for the first ones, then "Add an ability" comes after the last. A row says what it is, its key
// and its cooldown, and plays it in the preview; one at a time opens, with the few settings that matter.
// What happens by itself (a trigger) and the exact numbers are under More.

import { useEffect, useRef, useState, type KeyboardEvent } from "react";
import { ListField } from "../weapons/LayerForm";
import { SoundField } from "../weapons/WeaponForm";
import { entries, type LayerSchema } from "../weapons/weaponsApi";
import type { Act } from "../range/sim";
import { AbilityTimeline } from "./ClassCharts";
import type { Ability, Class, Limits, Problem } from "./classesApi";
import { Block, Gallery, More, Problems, Slide } from "./parts";
import { PowerIcon, PowerSliders } from "./powers";
import { ABILITIES, emptyAbility, freeKey, presetFor, resolveKeys } from "./presets";
import { Chart } from "./StatsTab";
import type { TabProps } from "./Editor";
import { gameNameText, hasText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

const word = (a: Ability) => entries(a.behaviors)[0]?.word ?? "";
const nameOf = (a: Ability) => a.name || (hasText(`bh.${word(a)}`, "weapons") ? tr(`weapons:bh.${word(a)}`) : word(a));

function PowerGallery({ c, i, limits, schema, onPick, onClose }: { c: Class; i: number; limits: Limits; schema: LayerSchema; onPick: (a: Ability, own: boolean) => void; onClose: () => void }) {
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
        {ABILITIES.filter((x) => schema.behaviors.some((b) => b.behavior === x.ability.behaviors.split(" ")[0])).map((x) => card(x.id, () => onPick(presetFor(x.id, gameNameText(`classes:preset.${x.id}`), c, i, limits.abilityKeys), false)))}
        {card("own", () => onPick({ ...emptyAbility(freeKey(c, i, limits.abilityKeys)), ...c.abilities[i], key: freeKey(c, i, limits.abilityKeys), name: tx("myAbility"), behaviors: "knockback" }, true))}
      </div>
    </Gallery>
  );
}

/** the key itself, short: F, hold E */
const keyShort = (k: string) => tx(`abKeyShort.${k}`);
const keyName = (k: string) => (hasText(`keyPlain.${k}`, "classes") ? tx(`keyPlain.${k}`) : k);
/** ability<n>'s problems (not ability<n>0's) */
const ofSlot = (i: number) => new RegExp(`^ability${i + 1}(_|$)`);

type SlotProps = {
  i: number;
  a: Ability;
  c: Class;
  limits: Limits;
  schema: LayerSchema;
  weapons: string[];
  problems: Problem[];
  open: boolean;
  /** just made from scratch: its name is ready to be typed */
  own: boolean;
  /** the key it really ends up on, and the one that opens the ability menu */
  lands: string;
  opens: string;
  canPlay: boolean;
  readOnly?: boolean;
  onOpen: () => void;
  onPlay: () => void;
  onSwap: () => void;
  onChange: (a: Ability) => void;
  /** (none: it's first, or last, or there's no room) */
  onUp?: () => void;
  onDown?: () => void;
  onCopy?: () => void;
  onRemove: () => void;
};

function Slot({ i, a, c, limits, schema, weapons, problems, open, own, lands, opens, canPlay, readOnly, onOpen, onPlay, onSwap, onChange, onUp, onDown, onCopy, onRemove }: SlotProps) {
  const set = <K extends keyof Ability>(k: K, v: Ability[K]) => onChange({ ...a, [k]: v });
  const p = (k: string) => problems.filter((x) => x.field === `ability${i + 1}${k && "_" + k}`);
  const r = (k: string) => limits.abilityRanges.find((x) => x.key === k) ?? { min: 0, max: 300, whole: false };
  const passive = a.key === "passive";
  // (where the game sets the limits: its own keys; a move the server makes shows late with lag)
  const limitsNote = [passive || a.key === "menu" ? "" : tx("ab.keysNote", { n: i + 1 }), /\b(dash|double_jump|jetpack|wall_climb|speed)\b/.test(a.behaviors) ? tx("ab.lagNote") : ""].filter(Boolean).join(" ");
  // (always on, and the ability menu, can be shared)
  const menu = lands === "menu";
  const same = passive || a.key === "menu" || limits.menuKeys?.length ? undefined : c.abilities.find((x, j) => j !== i && x.behaviors.trim() && x.key === a.key);
  const mine = problems.filter((x) => ofSlot(i).test(x.field));
  const name = useRef<HTMLInputElement>(null);
  useEffect(() => {
    if (!own || !open) return;
    name.current?.focus({ preventScroll: true });
    name.current?.select();
  }, [own, open]);
  // (built from scratch: what it does comes first, for as long as it's open)
  const [built, setBuilt] = useState(own);
  useEffect(() => {
    if (own || !open) setBuilt(own);
  }, [own, open]);
  const does = (
    <Block title={tx(built ? "ab.does" : "ab.behaviors")} note={tx("ab.behaviorsNote")} problems={p("")}>
      <ListField value={a.behaviors} kind="behaviors" schema={schema} weapons={weapons} label={tx("ab.addBehavior", { n: i + 1 })} onChange={(v) => set("behaviors", v)} />
    </Block>
  );
  const keys = (e: KeyboardEvent) => {
    if (!e.altKey || readOnly) return;
    const go = e.key === "ArrowUp" ? onUp : e.key === "ArrowDown" ? onDown : undefined;
    if (!go) return;
    e.preventDefault();
    go();
  };
  return (
    <div className={`cl-slot${open ? " open" : ""}`} data-slot={i + 1} role="group" aria-label={tx("slotAria", { n: i + 1, name: nameOf(a) })}>
      <div className="cl-slot-head">
        <button type="button" className="cl-slot-btn" aria-expanded={open} title={readOnly ? undefined : tx("ab.moveKeys")} onClick={onOpen} onKeyDown={keys}>
          <PowerIcon of={word(a)} />
          <span>
            <strong>{nameOf(a)}</strong>
            <small className={same ? "clash" : undefined}>
              {menu && opens ? tx("inMenu", { key: keyShort(opens) }) : keyName(a.key)}
              {same ? ` · ${tx("ab.alsoOn", { name: nameOf(same) })}` : !passive && Number.isFinite(a.cd) ? ` · ${tx("everySecs", { secs: a.cd })}` : ""}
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
          <label className="cl-field">
            <span>{tx("ab.name")}</span>
            <input ref={name} className="search" value={a.name} maxLength={limits.maxDisplay} aria-label={tx("ab.nameFor", { n: i + 1 })} placeholder={nameOf({ ...a, name: "" })} onChange={(e) => set("name", e.target.value)} />
          </label>
          <Problems list={p("name")} />
          {built && does}
          <PowerSliders value={a.behaviors} onChange={(v) => set("behaviors", v)} />
          {!passive && <Slide label={tx("ab.cd")} value={a.cd} min={r("cd").min} max={r("cd").max} top={60} step={0.5} unit={tx("seconds")} problems={p("cd")} onChange={(v) => set("cd", v)} />}
          <label className="cl-field">
            <span>{tx("ab.key")}</span>
            <select value={a.key} aria-label={tx("ab.keyFor", { n: i + 1 })} onChange={(e) => set("key", e.target.value)}>
              {limits.abilityKeys.map((k) => (
                <option key={k} value={k}>
                  {keyName(k)}
                </option>
              ))}
            </select>
          </label>
          {limitsNote && <p className="cl-note">{limitsNote}</p>}
          {menu && a.key !== "menu" && <p className="cl-note">{a.key === opens ? tx("ab.opensMenu", { key: keyShort(a.key) }) : tx("ab.keyTaken", { key: keyShort(a.key) })}</p>}
          {same && <p className="cs-warning">{tx("ab.sameKey", { name: nameOf(same) })}</p>}
          <Problems list={p("key")} />
          <More open={["", "uses", "snd", "fx", "bot"].some((k) => p(k).length > 0)} hint={tx("moreHints.ability")}>
            {!built && does}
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
          </More>
          {!readOnly && (
            <div className="cl-under">
              <button type="button" className="btn small" onClick={onSwap}>
                {tx("ab.swap")}
              </button>
              <button type="button" className="btn small" disabled={!onCopy} onClick={onCopy}>
                {tx("duplicate")}
              </button>
              <button type="button" className="btn small icon" disabled={!onUp} aria-label={tx("ab.up")} title={tx("ab.up")} onClick={onUp}>
                ↑
              </button>
              <button type="button" className="btn small icon" disabled={!onDown} aria-label={tx("ab.down")} title={tx("ab.down")} onClick={onDown}>
                ↓
              </button>
              <button type="button" className="btn small danger cl-end" onClick={onRemove}>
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
  const broken = c.abilities.findIndex((_, i) => problems.some((x) => x.error && ofSlot(i).test(x.field)));
  const [open, setOpen] = useState(broken);
  const [picking, setPicking] = useState<number | null>(null);
  const [own, setOwn] = useState(-1);
  const rows = useRef<HTMLDivElement>(null);
  if (!schema) return null;
  // (the list has a place for every ability, or only for those there are: it grows as needed)
  const max = Math.max(limits.maxAbilities ?? 0, c.abilities.length);
  const on = (i: number) => !!c.abilities[i]?.behaviors.trim();
  const at = c.abilities.map((_, i) => i).filter(on);
  const free = Array.from({ length: max }, (_, i) => i).filter((i) => !on(i));
  const put = (change: Record<number, Ability>) => {
    const next = [...c.abilities];
    for (const [k, a] of Object.entries(change)) {
      // (a place past the end: the ones before it are there too)
      while (next.length < Number(k)) next.push(emptyAbility("passive"));
      next[Number(k)] = a;
    }
    set("abilities", next);
  };
  const swap = (i: number, j: number) => {
    put({ [i]: c.abilities[j], [j]: c.abilities[i] });
    if (open === i) setOpen(j);
    setOwn(-1);
    // (the one that moved keeps the focus)
    requestAnimationFrame(() => rows.current?.querySelector<HTMLButtonElement>(`[data-slot="${j + 1}"] .cl-slot-btn`)?.focus());
  };
  const reacts = limits.triggers.filter((x) => entries(c.triggers[`on_${x}`]).length > 0);
  const triggerFields = [...limits.triggers.flatMap((x) => [`on_${x}`, `fx_${x}`]), "low_health", "timer"];
  // three to begin with, then one more at a time
  const places = readOnly ? [] : free.slice(0, Math.max(1, (limits.shownAbilities ?? 3) - at.length));
  const menuKeys = limits.menuKeys ?? [];
  const keys = resolveKeys(c, menuKeys);
  return (
    <>
      <div className="cl-slots" ref={rows}>
        {at.map((i, n) => (
          <Slot
            key={i} i={i} a={c.abilities[i]} c={c} limits={limits} schema={schema} weapons={weapons} problems={problems} readOnly={readOnly} canPlay={canPlay}
            open={open === i} own={own === i} lands={keys.on[i] ?? ""} opens={keys.opens}
            onOpen={() => (setOpen(open === i ? -1 : i), setOwn(-1))}
            onPlay={() => onPlay(`ability${i + 1}`)}
            onSwap={() => setPicking(i)}
            onChange={(x) => put({ [i]: x })}
            onUp={n > 0 ? () => swap(i, at[n - 1]) : undefined}
            onDown={n < at.length - 1 ? () => swap(i, at[n + 1]) : undefined}
            onCopy={
              free.length
                ? () => {
                    put({ [free[0]]: { ...c.abilities[i], key: c.abilities[i].key === "passive" ? "passive" : freeKey(c, free[0], limits.abilityKeys), name: tx("copyOf", { name: nameOf(c.abilities[i]) }).slice(0, limits.maxDisplay) } });
                    setOpen(free[0]);
                    setOwn(-1);
                  }
                : undefined
            }
            onRemove={() => (put({ [i]: { ...c.abilities[i], behaviors: "", name: "", snd: "", fx: "" } }), setOpen(-1))}
          />
        ))}
        {places.map((i) => (
          <button key={`+${i}`} type="button" className="cl-slot cl-slot-empty" data-slot={i + 1} onClick={() => setPicking(i)}>
            {tx("plusAbility")}
          </button>
        ))}
      </div>
      {keys.opens && (
        <label className="cl-field">
          <span>{tx("menuKey")}</span>
          <select value={c.menu_key ?? ""} disabled={readOnly} onChange={(e) => set("menu_key", e.target.value)}>
            <option value="">{tx("menuKeyAuto", { key: keyShort(c.menu_key ? menuKeys[0] : keys.opens) })}</option>
            {menuKeys.map((k) => (
              <option key={k} value={k}>
                {keyName(k)}
              </option>
            ))}
          </select>
          <span className="cl-note">{tx("menuKeyNote", { key: keyShort(keys.opens) })}</span>
        </label>
      )}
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
          c={c} i={picking} limits={limits} schema={schema}
          onClose={() => setPicking(null)}
          onPick={(a, build) => {
            put({ [picking]: a });
            setOwn(build ? picking : -1);
            setOpen(picking);
            setPicking(null);
          }}
        />
      )}
    </>
  );
}
