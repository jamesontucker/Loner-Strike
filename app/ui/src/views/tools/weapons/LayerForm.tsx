// The creative layer (docs/WEAPONS.md §7): kind and role, effects on events, projectile physics,
// hitscan extras, behaviors on triggers, items and power-ups. Every field comes from the server's
// schema (weaponlayer.rs), so the studio, MCP and the plugin read the same keys and ranges.

import { useRef, useState } from "react";
import { Segmented } from "../../../ui";
import { hasText, tr, type Vars } from "../../../i18n";
import { ModelPicker } from "../creatures/Pickers";
import { behaviorDefault, parseBehaviors } from "../range/rules";
import { CreaturePicker } from "../common/CreaturePicker";
import { FilePick } from "../common/FilePick";
import { FxPreview } from "./FxPreview";
import { Field, Num, Section, SoundField, useOpen } from "./WeaponForm";
import { pairNote } from "./pairs";
import { entries, getKv, joinEntries, more, setKv, type Entry, type LayerKey, type LayerSchema, type Problem, type Weapon } from "./weaponsApi";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

/** what a behavior's number is in (bh.unit.*) */
const UNITS: Record<string, string> = { time: "secs", arm: "secs", force: "speed", up: "speed", speed: "speed", radius: "units", dps: "hps", hps: "hps", max: "hp", amount: "none", damage: "hp", factor: "times", mult: "times", spread: "deg", cone: "deg" };
const whoDefault = (word: string) => (parseBehaviors(word)[0]?.flag ? "self" : "target");
const unitOf = (k: string) => UNITS[k] ?? "none";

/** "r,g,b" or "#rrggbb" as the color input's "#rrggbb". */
const hexOf = (v: string) => {
  if (/^#[0-9a-f]{6}$/i.test(v)) return v;
  const m = v.split(",").map((x) => Number(x));
  if (m.length === 3 && m.every((x) => Number.isFinite(x))) return "#" + m.map((x) => Math.max(0, Math.min(255, Math.round(x))).toString(16).padStart(2, "0")).join("");
  return "#ffc878";
};
const rgbOfHex = (h: string) => [1, 3, 5].map((i) => parseInt(h.slice(i, i + 2), 16)).join(",");

/** the game's own bullet holes, burns and blood */
const DECALS = ["{shot1", "{shot2", "{shot3", "{bigshot1", "{bigshot2", "{scorch1", "{scorch2", "{scorch3", "{smscorch1", "{smscorch2", "{blood1", "{blood2", "{blood3", "{yblood1", "{yblood2", "{spit1", "{break1", "{break2"];
/** how it flies, what it does when it lands (bounces, then sticks), when it goes off, splits */
const ORDER = "proj_accel proj_drag proj_spin proj_size proj_homing proj_home_cone proj_retarget proj_return proj_orbit proj_orbit_speed proj_bounces proj_sticky proj_elastic proj_friction proj_pierce proj_fuse proj_life proj_arm proj_mine proj_remote proj_max proj_split proj_split_count proj_split_on proj_split_spread proj_split_time".split(" ");
const BURSTS = new Set(["smoke", "sparks", "firework", "implosion", "tar", "teleport", "lava"]);
const TINTED = new Set(["light", "beam", "trail", "ring", "fade", "sprite", "firework", "mark"]);

/** A color. (Safari's engine never stops at a color field with Tab: what's around it does.) */
function ColorWell({ value, label, onChange }: { value: string; label: string; onChange: (v: string) => void }) {
  const input = useRef<HTMLInputElement>(null);
  return (
    <span
      className="ws-color"
      role="button"
      tabIndex={0}
      aria-label={`${label}: ${value}`}
      onKeyDown={(e) => {
        if (e.key !== "Enter" && e.key !== " ") return;
        e.preventDefault();
        input.current?.click();
      }}
    >
      <input ref={input} type="color" tabIndex={-1} value={value} aria-label={label} onChange={(e) => onChange(e.target.value)} />
    </span>
  );
}

function EffectRow({ e, schema, onChange, onRemove }: { e: Entry; schema: LayerSchema; onChange: (e: Entry) => void; onRemove: () => void }) {
  const kind = e.word;
  const title = schema.fxKinds.find((k) => k.kind === kind)?.title ?? kind;
  const label = tx(`fx.kind.${kind}`);
  return (
    <div className="ws-entry">
      <FxPreview kind={kind} color={getKv(e, "color")} size={Number(getKv(e, "size")) || undefined} label={label} />
      <div className="ws-entry-fields">
        <span className="ws-entry-head">
          <select value={kind} aria-label={tx("fx.kindLabel")} title={tx("fx.gmsName", { name: title })} onChange={(x) => onChange({ word: x.target.value, kv: [] })}>
            {schema.fxKinds.map((k) => (
              <option key={k.kind} value={k.kind}>
                {tx(`fx.kind.${k.kind}`)}
              </option>
            ))}
          </select>
          <button type="button" className="link inline" aria-label={tx("remove")} onClick={onRemove}>
            ×
          </button>
        </span>
        <span className="ws-entry-kv">
          {TINTED.has(kind) && (
            <label>
              {tx("fx.key.color")}
              <ColorWell label={tx("fx.key.color")} value={hexOf(getKv(e, "color"))} onChange={(v) => onChange(setKv(e, "color", rgbOfHex(v)))} />
            </label>
          )}
          <label>
            {tx("fx.key.size")}
            <input className="search ws-small" type="number" min={1} max={4096} value={getKv(e, "size")} placeholder={tx("default")} onChange={(x) => onChange(setKv(e, "size", x.target.value))} />
          </label>
          {kind !== "decal" && kind !== "tracer" && (
            <label>
              {tx("fx.key.life")}
              <input className="search ws-small" type="number" min={0.1} max={25} step={0.1} value={getKv(e, "life")} placeholder={tx("default")} onChange={(x) => onChange(setKv(e, "life", x.target.value))} />
            </label>
          )}
          {BURSTS.has(kind) && (
            <label>
              {tx("fx.key.count")}
              <input className="search ws-small" type="number" min={1} max={10} value={getKv(e, "count")} placeholder="1" onChange={(x) => onChange(setKv(e, "count", x.target.value))} />
            </label>
          )}
          {(kind === "shake" || kind === "fade") && (
            <label>
              {tx("fx.key.who")}
              <select value={getKv(e, "who") || "target"} onChange={(x) => onChange(setKv(e, "who", x.target.value === "target" ? "" : x.target.value))}>
                {["target", "self", "near"].map((w) => (
                  <option key={w} value={w}>
                    {tx(`fx.who.${w}`)}
                  </option>
                ))}
              </select>
            </label>
          )}
          {(kind === "sprite" || kind === "explosion" || kind === "beam" || kind === "trail" || kind === "ring") && (
            <div className="ws-entry-wide ws-entry-file">
              {tx("fx.key.sprite")}
              <FilePick kind="sprite" value={getKv(e, "sprite")} label={tx("fx.key.sprite")} empty={tx("fx.stockSprite")} onChange={(v) => onChange(setKv(e, "sprite", v.trim().replace(/\s+/g, "")))} />
            </div>
          )}
          {kind === "decal" && (
            <label className="ws-entry-wide">
              {tx("fx.key.decal")}
              <input className="search mono" value={getKv(e, "decal")} list="ws-decals" placeholder="{shot1" onChange={(x) => onChange(setKv(e, "decal", x.target.value.trim()))} />
              <datalist id="ws-decals">
                {DECALS.map((d) => (
                  <option key={d} value={d} />
                ))}
              </datalist>
            </label>
          )}
        </span>
      </div>
    </div>
  );
}

function BehaviorRow({ e, schema, weapons, onChange, onRemove }: { e: Entry; schema: LayerSchema; weapons: string[]; onChange: (e: Entry) => void; onRemove: () => void }) {
  const keys = schema.behaviors.find((b) => b.behavior === e.word)?.keys ?? [];
  const input = (k: string) => {
    const v = getKv(e, k);
    const set = (nv: string) => onChange(setKv(e, k, nv));
    if (k === "telefrag" || k === "deflect")
      return <input type="checkbox" checked={v === "1"} onChange={(x) => set(x.target.checked ? "1" : "")} />;
    if (k === "who" && e.word === "aura")
      return (
        <select value={v || "team"} onChange={(x) => set(x.target.value === "team" ? "" : x.target.value)}>
          <option value="team">{tx("bh.who.team")}</option>
          <option value="enemy">{tx("bh.who.enemy")}</option>
        </select>
      );
    if (k === "who")
      return (
        // (what's left out means: you, for speed, armor, a pull...; the one hit, for the rest)
        <select value={v || whoDefault(e.word)} onChange={(x) => set(x.target.value === whoDefault(e.word) ? "" : x.target.value)}>
          <option value="target">{tx("bh.who.target")}</option>
          <option value="self">{tx("bh.who.self")}</option>
        </select>
      );
    if (k === "to" && e.word === "teleport")
      return (
        <select value={v || "proj"} onChange={(x) => set(x.target.value === "proj" ? "" : x.target.value)}>
          {["proj", "hit", "aim"].map((t) => (
            <option key={t} value={t}>
              {tx(`bh.to.${t}`)}
            </option>
          ))}
        </select>
      );
    if ((k === "to" && e.word === "mode") || k === "proj")
      return (
        <select value={v} onChange={(x) => set(x.target.value)}>
          <option value="">{tx("pickWeapon")}</option>
          {weapons.map((n) => (
            <option key={n} value={n}>
              {n}
            </option>
          ))}
        </select>
      );
    if (k === "color") return <ColorWell label={tx("fx.key.color")} value={hexOf(v)} onChange={(x) => set(rgbOfHex(x))} />;
    if (k === "type") return <CreaturePicker value={v} placeholder={tx("bh.creaturePh")} onChange={(x) => set(x.trim().toLowerCase())} />;
    const unit = tx(`bh.unit.${e.word === "gravity" && k === "value" ? "times" : unitOf(k)}`);
    const d = behaviorDefault(e.word, k);
    return (
      <>
        <input className="search ws-small" type="number" step="any" value={v} placeholder={d == null ? tx("default") : String(d)} onChange={(x) => set(x.target.value)} />
        {unit && <span className="cs-unit">{unit}</span>}
      </>
    );
  };
  return (
    <div className="ws-entry ws-entry-bh">
      <div className="ws-entry-fields">
        <span className="ws-entry-head">
          <select value={e.word} aria-label={tx("bh.label")} onChange={(x) => onChange({ word: x.target.value, kv: [] })}>
            {schema.behaviors.map((b) => (
              <option key={b.behavior} value={b.behavior}>
                {tx(`bh.${b.behavior}`)}
              </option>
            ))}
          </select>
          {hasText(`bh.note.${e.word}`, "weapons") && <span className="cs-label-note">{tx(`bh.note.${e.word}`)}</span>}
          <button type="button" className="link inline" aria-label={tx("remove")} onClick={onRemove}>
            ×
          </button>
        </span>
        {keys.length > 0 && (
          <span className="ws-entry-kv">
            {keys.map((k) => (
              <label key={k}>
                {tx(`bh.key.${k}`)}
                {input(k)}
              </label>
            ))}
          </span>
        )}
      </div>
    </div>
  );
}

/** One event's effects or one trigger's behaviors: rows, "Add", up to the per-event cap (Class
 *  Studio's abilities and passive triggers use it too: one behavior list editor). */
export function ListField({ value, kind, schema, weapons, onChange, label }: { value: string; kind: "effects" | "behaviors"; schema: LayerSchema; weapons: string[]; onChange: (v: string) => void; label?: string }) {
  const list = entries(value);
  const max = schema.caps.perEvent ?? 4;
  const put = (l: Entry[]) => onChange(joinEntries(l));
  return (
    <div className="ws-list">
      {list.map((e, i) =>
        kind === "effects" ? (
          <EffectRow key={i} e={e} schema={schema} onChange={(n) => put(list.map((x, j) => (j === i ? n : x)))} onRemove={() => put(list.filter((_, j) => j !== i))} />
        ) : (
          <BehaviorRow key={i} e={e} schema={schema} weapons={weapons} onChange={(n) => put(list.map((x, j) => (j === i ? n : x)))} onRemove={() => put(list.filter((_, j) => j !== i))} />
        ),
      )}
      {list.length < max && (
        <button type="button" className="btn small ws-add" aria-label={label} onClick={() => put([...list, { word: kind === "effects" ? "sparks" : "knockback", kv: [] }])}>
          {kind === "effects" ? tx("fx.add") : tx("bh.add")}
        </button>
      )}
    </div>
  );
}

/** A number, choice, weapon or file key of the schema. */
function KeyField({ k, w, weapons, problems, onSet }: { k: LayerKey; w: Weapon; weapons: string[]; problems: Problem[]; onSet: (v: string) => void }) {
  const v = more(w, k.key);
  const name = tx(`layer.key.${k.key}`);
  // (what another setting makes of it, with the numbers; else what it does)
  const pair = pairNote(w, k.key);
  const note = pair ? tx(`pair.${pair.k}`, pair.vars) : hasText(`layer.note.${k.key}`, "weapons") ? tx(`layer.note.${k.key}`) : "";
  const p = problems.filter((x) => x.field === k.key);
  let ctl;
  if (k.type === "num") {
    if (k.min === 0 && k.max === 1 && k.whole) ctl = <input type="checkbox" aria-label={name} checked={v === "1"} onChange={(e) => onSet(e.target.checked ? "1" : "")} />;
    else ctl = <Num value={v === "" ? k.default : Number(v)} min={k.min} max={k.max} step={k.whole ? 1 : (k.max - k.min) / 200 > 1 ? 1 : 0.05} label={name} onChange={(n) => onSet(Number.isFinite(n) ? String(n) : "")} />;
  } else if (k.type === "choice")
    ctl = <Segmented label={name} values={k.words.join(" ")} labels={k.words.map((x) => tx(`layer.word.${x}`)).join("|")} current={v || k.words[0]} onPick={(x) => onSet(x === k.words[0] ? "" : x)} />;
  else if (k.type === "weapon")
    ctl = (
      <select value={v} aria-label={name} onChange={(e) => onSet(e.target.value)}>
        <option value="">{tx("noneSplit")}</option>
        {weapons.filter((n) => n !== w.name).map((n) => (
          <option key={n} value={n}>
            {n}
          </option>
        ))}
      </select>
    );
  else if (k.type === "file" && k.dir === "sound") ctl = <SoundField value={v} max={1} label={name} onChange={(x) => onSet(x)} />;
  else if (k.type === "file" && k.dir === "models") ctl = <ModelPicker single emptyLabel={tx("none")} clearLabel={tx("clear")} value={v} onChange={(x) => onSet(x)} />;
  else ctl = <input className="search mono" aria-label={name} value={v} onChange={(e) => onSet(e.target.value.trim())} />;
  return (
    <Field name={name} note={note || undefined} problems={p}>
      {ctl}
    </Field>
  );
}

export function LayerForm({ w, schema, weapons, problems, onChange, readOnly }: { w: Weapon; schema: LayerSchema; weapons: string[]; problems: Problem[]; onChange: (w: Weapon) => void; readOnly?: boolean }) {
  const { isOpen, toggle } = useOpen();
  const [trigger, setTrigger] = useState("primary");
  const setMore = (k: string, v: string) => {
    const next = { ...(w.more ?? {}) };
    if (v === "") delete next[k];
    else next[k] = v;
    onChange({ ...w, more: next });
  };
  const group = (g: string) => schema.keys.filter((k) => k.group === g);
  const count = (keys: string[]) => problems.filter((x) => keys.includes(x.field)).length;
  const item = more(w, "kind") === "item";
  /** a folding section: open once it has something in it, and while something needs fixing */
  const fold = (id: string, keys: string[], first?: boolean) => {
    const n = count(keys), set = keys.filter((k) => more(w, k) !== "").length;
    return { id, problems: n, hint: set ? tx("setCount", { count: set }) : tx(`section.hint.${id}`), open: isOpen(id, first ?? (set > 0 || n > 0)), onToggle: (o: boolean) => toggle(id, o) };
  };
  const proj = w.projectile !== "none" || more(w, "part") === "1";
  const field = (k: LayerKey) => <KeyField key={k.key} k={k} w={w} weapons={weapons} problems={problems} onSet={(v) => setMore(k.key, v)} />;
  const fxKeys = schema.fxEvents.map((e) => `fx_${e}`);
  const bhKeys = schema.triggers.map((t) => `on_${t}`);
  const used = (t: string) => entries(more(w, `on_${t}`)).length;
  // the triggers that make sense for this weapon or item
  const triggers = schema.triggers.filter((t) => (item ? ["use", "pickup", "timer"].includes(t) : !["use", "pickup"].includes(t)) && (proj || !["bounce", "stick", "pierce", "split", "return", "expire", "proj_hit", "impact"].includes(t) || used(t) > 0));
  const shownTrigger = triggers.includes(trigger) ? trigger : triggers[0];
  return (
    <fieldset className="ws-form" disabled={readOnly}>
      <Section {...fold("kind", group("other").map((k) => k.key))} title={tx("section.kind")}>
        {group("other").filter((k) => !item || k.key === "kind").map(field)}
      </Section>

      {item && (
        <Section {...fold("item", group("item").map((k) => k.key), true)} title={tx("section.item")}>
          {group("item").map(field)}
          <p className="cs-note">{tx("itemNote")}</p>
        </Section>
      )}

      <Section {...fold("effects", fxKeys)} title={tx("section.effects")}>
        {schema.fxEvents.filter((ev) => !item || ev === "fire").map((ev) => (
          <Field key={ev} wide name={item ? tx("fx.event.use") : tx(`fx.event.${ev}`)} note={item ? tx("fx.eventNote.use") : tx(`fx.eventNote.${ev}`)} problems={problems.filter((x) => x.field === `fx_${ev}`)}>
            <ListField value={more(w, `fx_${ev}`)} kind="effects" schema={schema} weapons={weapons} onChange={(v) => setMore(`fx_${ev}`, v)} />
          </Field>
        ))}
        <p className="cs-note">{tx("fx.caps", { shot: schema.caps.fxShot, second: schema.caps.fxSecond, frame: schema.caps.fxFrame })}</p>
      </Section>

      {!item && proj && (
        <Section {...fold("physics", group("projectile").map((k) => k.key))} title={tx("section.physics")}>
          {[...group("projectile")]
            // (what happens when it lands, together)
            .sort((a, b) => ORDER.indexOf(a.key) - ORDER.indexOf(b.key))
            .filter((k) => !k.key.startsWith("proj_split_") || more(w, "proj_split") !== "")
            .filter((k) => k.key !== "proj_orbit_speed" || more(w, "proj_orbit") !== "")
            .filter((k) => !["proj_home_cone", "proj_retarget"].includes(k.key) || more(w, "proj_homing") !== "")
            .map(field)}
          <p className="cs-note">{tx("physicsCaps", { player: schema.caps.projPlayer, server: schema.caps.projServer, children: schema.caps.splitChildren, depth: schema.caps.splitDepth })}</p>
        </Section>
      )}

      {!item && !proj && (
        <Section {...fold("hitscan", group("hitscan").map((k) => k.key))} title={tx("section.hitscan")}>
          {group("hitscan").map(field)}
        </Section>
      )}

      <Section {...fold("behaviors", bhKeys, item || undefined)} title={tx("section.behaviors")}>
        <div className="ws-triggers" role="tablist" aria-label={tx("bh.triggers")}>
          {triggers.map((t) => (
            <button key={t} type="button" role="tab" aria-selected={t === shownTrigger} className={t === shownTrigger ? "ws-trg on" : "ws-trg"} onClick={() => setTrigger(t)}>
              {tx(`trg.${t}`)}
              {used(t) > 0 && <span className="ws-trg-n">{used(t)}</span>}
              {problems.some((x) => x.field === `on_${t}`) && <span className="cs-dot err" />}
            </button>
          ))}
        </div>
        <Field wide name={tx(`trg.${shownTrigger}`)} note={tx(`trgNote.${shownTrigger}`)} problems={problems.filter((x) => x.field === `on_${shownTrigger}`)}>
          <ListField value={more(w, `on_${shownTrigger}`)} kind="behaviors" schema={schema} weapons={weapons} onChange={(v) => setMore(`on_${shownTrigger}`, v)} />
        </Field>
        <p className="cs-note">{tx("bh.limits")}</p>
      </Section>
    </fieldset>
  );
}
