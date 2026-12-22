// The side panel: the selected node's settings and help (or the mode's name and the problem
// list when nothing is selected).

import { CATEGORY_IDS, groupLabel } from "../../../modeGroups";
import { categoryLabel } from "./nodeLang";
import { useEffect, useState, type ReactNode } from "react";
import { ColorField } from "./ColorField";
import { addTable } from "./tables";
import { openTableEditor } from "./TableEditor";
import { useStudio } from "./store";
import { ENT_NAME_CHARS, KEYS_CHARS, KVPATH_CHARS, NAME_CHARS, PATH_CHARS, nodeDef, type ParamDef } from "./registry";
import { addEnum, addFunction, addStruct, freshMember, mapName, removeGraphPart, updateCustomEvent, removeMarker, updateMarker, removeType, setParam, clearParam, toggleBreakpoint, updateEnum, updateFunction, updateMacro, updateStruct, updateVariable } from "./graphOps";
import { allEnums, allStructs, isAssetType, LABEL_CHARS, type GMarker, type GMarkerKey, type GMember, type GNode, type GVariable, type Graph } from "./schema";
import { allVariables, itemTypeOk, nodeTitle, orphanValues, pinsOf, typeLabel } from "./pins";
import { shownVarName } from "./limits";
import { TypePicker } from "./TypePicker";
import { Requirements } from "./Requirements";
import { ModeExport, ModeTranslations } from "./Translations"; // 2.0
import { insertItem, newerInLibrary } from "./library";
import { useConfirm } from "../../../ui";
import { askDelete } from "./DeleteDialog";
import { useFreshFocus } from "./freshFocus";
import { splitList, tr, Trans } from "../../../i18n";
import { CreaturePicker } from "../common/CreaturePicker"; // shared creatures (CP-ui)
import { CustomWeaponPicker, WeaponPicker, useCustomWeapons } from "../common/WeaponPicker"; // Weapon Studio
import { ClassPicker, useClassNames } from "../common/ClassPicker"; // Class Studio
import { AssetField, assetKindOf } from "../common/AssetField"; // T1fix: asset pickers
import { AssetDefaultField } from "./AssetDefaultField"; // assets (X-fx)
import { ModelPointPicker } from "./ModelPointPicker"; // Y: Get Bone / Attachment Position
import { keyVars } from "../../../i18n/keys";
import { problemText } from "./problemText"; // 1.2
import { NumInput } from "../../../numInput";

/** Node params that name a creature type (tools/creatures.rs NODE_TYPE_PARAMS). */
/** Weapon Studio: settings that name a custom weapon (lsw:<name>) */
const CUSTOM_WEAPON_PARAMS = ["wpn.is_holding:weapon", "wpn.has:weapon", "wpn.take:weapon"];
/** Class Studio: settings that name one class (a picker of this game's classes) */
const CLASS_PARAMS = ["cls.set:class", "cls.on_chosen:name", "cls.on_ability:name"];
const CREATURE_PARAMS = ["creature.spawn:kind", "turret.setup:type", "creature.for_each:type", "creature.of_type:type", "creature.nearest:type"];

type PV = string | number | boolean;

function NumberField({ value, min, max, whole, onChange }: { value: number; min?: number; max?: number; /** a whole number: steps by 1 */ whole?: boolean; onChange: (v: number) => void }) {
  return (
    <NumInput
      className="st-field st-field-num"
      min={min ?? -100000}
      max={max ?? 100000}
      whole={whole}
      step={whole ? 1 : "any"}
      value={Number(value)}
      onChange={onChange}
    />
  );
}

/** A text box that only takes the characters `allowed` lets through (the app checks the same). */
function TextField({ value, max, allowed, onChange, fresh }: { value: string; max: number; allowed: RegExp; onChange: (v: string) => void; fresh?: string }) {
  // (fresh: the id of what it names; just added, it takes the focus)
  const ref = useFreshFocus<HTMLInputElement>(fresh);
  return (
    <input
      ref={ref}
      className="st-field"
      value={value}
      maxLength={max}
      onChange={(e) => {
        const v = e.target.value;
        if (allowed.test(v) && v.length <= max) onChange(v);
      }}
    />
  );
}

/** A list typed as text (splitList: ASCII or full-width/CJK commas and semicolons). Keeps what's
 *  typed while editing, so a separator just typed doesn't vanish; follows the value when it
 *  changes from outside (undo, another selection). */
const LIST_CHARS = /^[\p{L}\p{N} .,!?'()\-:;+&%#@=<>[\]_~$，、；]*$/u;
function ListField({ value, max, onChange }: { value: string[]; max: number; onChange: (v: string[]) => void }) {
  const joined = value.join(", ");
  const [text, setText] = useState(joined);
  useEffect(() => {
    setText((t) => (splitList(t).join(", ") === joined ? t : joined));
  }, [joined]);
  return (
    <input
      className="st-field"
      value={text}
      maxLength={max}
      onChange={(e) => {
        const v = e.target.value;
        if (!LIST_CHARS.test(v) || v.length > max) return;
        setText(v);
        onChange(splitList(v));
      }}
    />
  );
}

/** A value for a variable of this type. */
function ValueField({ type, value, onChange, graph }: { type: GVariable["type"]; value: PV | undefined; onChange: (v: PV) => void; graph?: Graph }) {
  if (type === "number") return <NumberField value={typeof value === "number" ? value : 0} onChange={onChange} />;
  if (type.startsWith("enum:")) {
    const e = allEnums(graph).find((x) => `enum:${x.id}` === type);
    return (
      <select className="st-field" value={String(typeof value === "number" ? value : 0)} onChange={(ev) => onChange(Number(ev.target.value))}>
        {(e?.values ?? []).map((v, i) => (
          <option key={i} value={i}>
            {v}
          </option>
        ))}
      </select>
    );
  }
  // assets (X-fx): a file variable starts as the file picked (or none)
  if (isAssetType(type) || type === "decal") return <AssetDefaultField kind={type} value={typeof value === "string" ? value : ""} onChange={onChange} />;
  if (type === "color") return <ColorField value={value} onChange={onChange} label={tr("studio:inspector.startValue")} />;
  if (type !== "bool" && type !== "text") return <em className="st-muted">{/^(array|map)</.test(type) ? tr("studio:inspector.startsEmpty") : type === "vector" ? tr("studio:inspector.startsAt00") : type.startsWith("struct:") ? tr("studio:inspector.startsWithEveryFieldEmpty") : tr("studio:inspector.startsAsNothing")}</em>;
  if (type === "bool")
    return (
      <select className="st-field" value={value === true ? "1" : "0"} onChange={(e) => onChange(e.target.value === "1")}>
        <option value="1">{tr("studio:inspector.yes")}</option>
        <option value="0">{tr("studio:inspector.no")}</option>
      </select>
    );
  return <TextField value={typeof value === "string" ? value : ""} max={60} allowed={LABEL_CHARS} onChange={onChange} />;
}

function ParamField({ p, value, vars, nodeVar, nodes, onChange, graph, node }: { p: ParamDef; value: PV; vars: GVariable[]; nodeVar?: GVariable; nodes: GNode[]; onChange: (v: PV) => void; graph: Graph; node: GNode }) {
  const pick = (list: [string, string][], empty: string) => (
    <select className="st-field" value={String(value)} onChange={(e) => onChange(e.target.value)}>
      {!list.some(([k]) => k === String(value)) && <option value={String(value)}>{list.length ? tr("studio:inspector.pickOne") : empty}</option>}
      {list.map(([k, l]) => (
        <option key={k} value={k}>
          {l}
        </option>
      ))}
    </select>
  );
  // (a picker of the mode's own parts gets a New button: it makes one, picks it on this node and
  // opens it to fill in; the same + is next to its section in the My mode panel on the left)
  const withNew = (select: ReactNode, what: "struct" | "enum" | "table" | "function") => {
    const label = { get struct() { return tr("studio:inspector.newStruct"); }, get enum() { return tr("studio:inspector.newEnum"); }, get table() { return tr("studio:inspector.newDataTable"); }, get function() { return tr("studio:inspector.newFunction"); } }[what];
    const make = () => {
      const { edit, selectPart, setRenameNew, openTab } = useStudio.getState();
      let id = "";
      edit((g) => {
        const r = what === "struct" ? addStruct(g) : what === "enum" ? addEnum(g) : what === "table" ? addTable(g) : addFunction(g, node.type === "fn.call_pure");
        id = r.id;
        return setParam(r.graph, node.id, p.id, r.id);
      });
      setRenameNew(id);
      if (what === "table") setTimeout(() => openTableEditor(id), 0);
      else if (what === "function") openTab(id);
      else selectPart(id);
    };
    return (
      <span className="st-pick-new">
        {select}
        <button type="button" className="btn small" onClick={make} title={tr(`studio:inspector.makeANewOne.${what}`)}>
          {label}
        </button>
      </span>
    );
  };
  if (p.kind === "fn") return withNew(pick((graph.functions ?? []).filter((f) => !!f.pure === (node.type === "fn.call_pure") && f.id !== node.graph).map((f) => [f.id, f.name]), tr("studio:inspector.noFunctionsYetNewFunction")), "function");
  if (p.kind === "table") return withNew(pick((graph.dataTables ?? []).map((t) => [t.id, t.name]), tr("studio:inspector.noDataTablesYetNew")), "table");
  if (p.kind === "column") {
    const t = graph.dataTables?.find((x) => x.id === node.params.table);
    return t ? pick(t.columns.map((c) => [c.id, c.name]), tr("studio:inspector.thisTableHasNoColumns")) : <em className="st-muted">{tr("studio:inspector.pickATableFirst")}</em>;
  }
  if (p.kind === "tline") return pick((graph.timelines ?? []).map((t) => [t.id, t.name]), tr("studio:inspector.noTimelinesYetTheNext"));
  if (p.kind === "cevent") return pick((graph.customEvents ?? []).filter((c) => node.type !== "timer.by_event" || c.inputs.length === 0).map((c) => [c.id, c.name]), node.type === "timer.by_event" ? tr("studio:inspector.noCustomEventWithoutInputs") : tr("studio:inspector.noCustomEventsYet"));
  if (p.kind === "macro") return pick((graph.macros ?? []).filter((m) => m.id !== node.graph).map((m) => [m.id, m.name]), tr("studio:inspector.noMacrosYetTheNext"));
  if (p.kind === "struct") return withNew(pick(allStructs(graph).map((x) => [x.id, x.name]), tr("studio:inspector.noStructsYetNewStruct")), "struct");
  if (p.kind === "enum") return withNew(pick(allEnums(graph).map((x) => [x.id, x.name]), tr("studio:inspector.noEnumsYetNewEnum")), "enum");
  if (p.kind === "marker") return pick((graph.markers ?? []).map((x) => [x.id, x.label]), tr("studio:inspector.noMapMarkersYet"));
  if (p.kind === "type") return <TypePicker graph={graph} value={itemTypeOk(graph, String(value), true) ? String(value) : "number"} onChange={onChange} containers={false} structs={!node.type.startsWith("map.")} label={p.label} />;
  if (p.kind === "field") {
    const st = allStructs(graph).find((x) => `struct:${x.id}` === nodeVar?.type);
    return st ? pick(st.fields.map((f) => [f.id, `${f.name} (${typeLabel(graph, f.type)})`]), "") : <em className="st-muted">{tr("studio:inspector.pickAStructVariableFirst")}</em>;
  }
  if (p.kind === "enumvalue") {
    const en = allEnums(graph).find((x) => x.id === node.params.enum);
    return en ? (
      <select className="st-field" value={String(value)} onChange={(e) => onChange(Number(e.target.value))}>
        {en.values.map((v, i) => (
          <option key={i} value={i}>
            {v}
          </option>
        ))}
      </select>
    ) : (
      <em className="st-muted">{tr("studio:inspector.pickAnEnumFirst")}</em>
    );
  }
  if (p.kind === "func" || p.kind === "timer") {
    const list = nodes.filter((n) => (p.kind === "func" ? n.type === "func.define" : ["timer.delay", "timer.repeat", "timer.countdown"].includes(n.type)));
    return (
      <select className="st-field" value={String(value)} onChange={(e) => onChange(e.target.value)}>
        <option value="">{list.length ? tr("studio:inspector.pickOne") : p.kind === "func" ? tr("studio:inspector.addAFunctionNodeFirst") : tr("studio:inspector.addATimerFirst")}</option>
        {list.map((n) => (
          <option key={n.id} value={n.id}>
            {p.kind === "func" ? String(n.params.name ?? n.id) : `${nodeDef(n.type)?.title ?? n.type} (${n.id})`}
          </option>
        ))}
      </select>
    );
  }
  if (p.kind === "bone" || p.kind === "attachment") return <ModelPointPicker kind={p.kind} model={String(node.params.model ?? "models/player.mdl")} value={value as string | number} onChange={onChange} />;
  // Weapon Studio: a weapon choice also lists this game's custom weapons (lsw:<name>)
  if (p.kind === "choice" && p.choices?.some(([k]) => k === "ak47")) return <WeaponPicker label={p.label} value={String(value)} stock={p.choices} onChange={onChange} />;
  if (p.kind === "choice")
    return (
      <select className="st-field" value={String(value)} onChange={(e) => onChange(e.target.value)}>
        {p.choices?.map(([k, l]) => (
          <option key={k} value={k}>
            {l}
          </option>
        ))}
      </select>
    );
  // (Multi Gate's Start index: up to its last output, as many as it has now)
  if (p.kind === "number" && node.type === "flow.multi_gate" && p.id === "start") {
    const last = Math.max(0, pinsOf(graph, node).outputs.filter((x) => x.type === "exec").length - 1);
    return <NumberField value={Number(value)} min={p.min} max={Math.min(p.max ?? last, last)} whole={(p as { whole?: boolean }).whole} onChange={onChange} />;
  }
  if (p.kind === "number") return <NumberField value={Number(value)} min={p.min} max={p.max} whole={(p as { whole?: boolean }).whole} onChange={onChange} />;
  if (p.kind === "color") return <ColorField value={value} onChange={onChange} label={p.label} />;
  if (p.kind === "bool")
    return (
      <select className="st-field" value={value ? "1" : "0"} onChange={(e) => onChange(e.target.value === "1")}>
        <option value="1">{tr("studio:inspector.yes")}</option>
        <option value="0">{tr("studio:inspector.no")}</option>
      </select>
    );
  // assets (X-fx): the typed file settings (Model / Sprite / Sound / Model or sprite)
  if (p.kind === "model" || p.kind === "sprite" || p.kind === "sound" || p.kind === "visual") return <AssetDefaultField kind={p.kind} value={String(value ?? "")} label={p.label} onChange={onChange} />;
  // T1fix (asset pickers): a model, sprite or sound path gets Choose… / Import… / your map projects
  if (p.kind === "path" && assetKindOf(String(p.default ?? value)))
    return <AssetField kind={assetKindOf(String(p.default ?? value))!} value={String(value)} max={64} allowed={PATH_CHARS} label={p.label} onChange={onChange} />;
  if (p.kind === "path") return <TextField value={String(value)} max={64} allowed={PATH_CHARS} onChange={onChange} />;
  // Weapon Studio: a custom weapon node's setting picks from this game's custom weapons
  if (CUSTOM_WEAPON_PARAMS.includes(`${node.type}:${p.id}`))
    return <CustomWeaponPicker value={String(value)} label={p.label} empty={tr(node.type === "wpn.is_holding" ? "toolsCommon:weaponPicker.any" : "toolsCommon:weaponPicker.pick")} onChange={onChange} />;
  // Class Studio: a class setting picks from this game's classes
  if (CLASS_PARAMS.includes(`${node.type}:${p.id}`))
    return <ClassPicker value={String(value)} label={p.label} empty={tr(node.type === "cls.set" ? "toolsCommon:classPicker.none" : "toolsCommon:classPicker.any")} onChange={(v) => /^[a-z0-9_]{0,24}$/.test(v) && onChange(v)} />;
  // shared creatures (CP-ui, for X): a creature type param picks from built-in, your own and installed types
  if (p.kind === "name" && CREATURE_PARAMS.includes(`${node.type}:${p.id}`))
    return <CreaturePicker className="st-field" value={String(value)} label={p.label} onChange={(v) => NAME_CHARS.test(v) && onChange(v)} />;
  if (p.kind === "name" || p.kind === "entname") return <TextField value={String(value)} max={32} allowed={p.kind === "name" ? NAME_CHARS : ENT_NAME_CHARS} onChange={onChange} />;
  if (p.kind === "keys") return <TextField value={String(value)} max={p.max ?? 120} allowed={KEYS_CHARS} onChange={onChange} />;
  if (p.kind === "kvpath") return <TextField value={String(value)} max={p.max ?? 400} allowed={KVPATH_CHARS} onChange={onChange} />;
  if (p.kind === "var") {
    const list = vars.filter((v) => !p.varType || v.type === p.varType || (p.varType === "struct" && v.type.startsWith("struct:")) || (p.varType === "array" && v.type.startsWith("array<")));
    return (
      <select className="st-field" value={String(value)} onChange={(e) => onChange(e.target.value)}>
        <option value="">{list.length ? tr("studio:inspector.pickOne") : tr("studio:inspector.addOneUnderMyMode")}</option>
        {list.map((v) => (
          <option key={v.id} value={v.id}>
            {shownVarName(v)} ({typeLabel(graph, v.type)}
            {v.scope === "player" ? tr("studio:inspector.perPlayer") : v.scope === "team" ? tr("studio:inspector.perTeam") : ""})
          </option>
        ))}
      </select>
    );
  }
  if (p.kind === "varvalue") return nodeVar ? <ValueField type={nodeVar.type} value={value === "" ? undefined : value} onChange={onChange} graph={graph} /> : <em className="st-muted">{tr("studio:inspector.pickAVariableFirst")}</em>;
  return <TextField value={String(value)} max={p.max ?? 100} allowed={LABEL_CHARS} onChange={onChange} />;
}

type Offer = { weapon: string; price: number | null; team: string | null; give: string };

/** The custom weapons (Weapon Studio) the mode offers: written to <mode>.weapons.ini on install. */
function ModeWeapons() {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const custom = useCustomWeapons();
  const list: Offer[] = (graph as { weapons?: Offer[] }).weapons ?? [];
  const put = (next: Offer[]) => edit((g) => ({ ...g, weapons: next }) as typeof g);
  const free = custom.filter((c) => !list.some((o) => o.weapon === c.name));
  return (
    <>
      <h4 className="st-side-sub">{tr("studio:inspector.weapons.title")}</h4>
      <p className="st-side-help">{list.length ? tr("studio:inspector.weapons.help") : tr("studio:inspector.weapons.noneOn")}</p>
      <ul className="st-vars-list">
        {list.map((o, k) => {
          const set = (patch: Partial<Offer>) => put(list.map((x, j) => (j === k ? { ...x, ...patch } : x)));
          const shown = custom.find((c) => c.name === o.weapon)?.display ?? o.weapon;
          return (
            <li key={o.weapon} className="st-var">
              <strong>{shown}</strong>
              <div className="st-var-row">
                <select className="st-field" value={o.give} aria-label={tr("studio:inspector.weapons.how", { name: shown })} onChange={(e) => set({ give: e.target.value })}>
                  <option value="buy">{tr("studio:inspector.weapons.buy")}</option>
                  <option value="spawn">{tr("studio:inspector.weapons.spawn")}</option>
                  <option value="off">{tr("studio:inspector.weapons.off")}</option>
                </select>
                <input className="st-field st-field-num" type="number" min={0} max={16000} step={50} placeholder={tr("studio:inspector.weapons.ownPrice")} aria-label={tr("studio:inspector.weapons.price", { name: shown })} value={o.price ?? ""} onChange={(e) => set({ price: e.target.value === "" ? null : Math.max(0, Math.min(16000, Math.round(Number(e.target.value)))) })} />
                <select className="st-field" value={o.team ?? ""} aria-label={tr("studio:inspector.weapons.side", { name: shown })} onChange={(e) => set({ team: e.target.value || null })}>
                  <option value="">{tr("studio:inspector.weapons.ownSide")}</option>
                  <option value="any">{tr("studio:inspector.weapons.both")}</option>
                  <option value="t">{tr("studio:inspector.weapons.t")}</option>
                  <option value="ct">{tr("studio:inspector.weapons.ct")}</option>
                </select>
              </div>
              <button type="button" className="btn small" onClick={() => put(list.filter((_, j) => j !== k))}>
                {tr("studio:inspector.remove")}
              </button>
            </li>
          );
        })}
      </ul>
      {free.length > 0 ? (
        <select className="st-field" value="" aria-label={tr("studio:inspector.weapons.add")} onChange={(e) => e.target.value && put([...list, { weapon: e.target.value, price: null, team: null, give: "buy" }])}>
          <option value="">{tr("studio:inspector.weapons.add")}</option>
          {free.map((c) => (
            <option key={c.name} value={c.name}>
              {c.display || c.name}
            </option>
          ))}
        </select>
      ) : (
        !custom.length && <p className="st-side-help">{tr("studio:inspector.weapons.makeFirst")}</p>
      )}
    </>
  );
}

type ModeClassList = { pick: "menu" | "team" | "random" | "forced"; when: "spawn" | "round"; change: "next" | "now"; classes: { class: string; team: "any" | "t" | "ct" }[] };
const PICKS = ["menu", "team", "random", "forced"] as const;
const WHENS = ["spawn", "round"] as const;
const CHANGES = ["next", "now"] as const;

/** The player classes (Class Studio) the mode offers and how players get one: written to
 *  <mode>.classes.ini on install. None listed: the mode offers no classes. */
function ModeClasses() {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const all = useClassNames();
  const cur: ModeClassList = (graph as { classes?: ModeClassList }).classes ?? { pick: "menu", when: "spawn", change: "next", classes: [] };
  const list = cur.classes;
  // (an empty list is no classes at all: the key goes, like the file)
  const put = (next: ModeClassList) => edit((g) => { const o = { ...g } as typeof g & { classes?: ModeClassList }; if (next.classes.length) o.classes = next; else delete o.classes; return o; });
  const free = all.filter((c) => !list.some((o) => o.class === c.name));
  const teamWord = cur.pick === "team" || cur.pick === "forced" ? "whoGets" : "whoMay";
  return (
    <>
      <h4 className="st-side-sub">{tr("studio:inspector.classes.title")}</h4>
      <p className="st-side-help">{list.length ? tr(`studio:inspector.classes.pickNote.${cur.pick}`) : tr("studio:inspector.classes.none")}</p>
      {list.length > 0 && (
        <div className="st-class-how">
          <label className="st-side-field">
            <span>{tr("studio:inspector.classes.pick")}</span>
            <select className="st-field" value={cur.pick} onChange={(e) => put({ ...cur, pick: e.target.value as ModeClassList["pick"] })}>
              {PICKS.map((x) => (
                <option key={x} value={x}>
                  {tr(`studio:inspector.classes.pickWord.${x}`)}
                </option>
              ))}
            </select>
          </label>
          <label className="st-side-field">
            <span>{tr("studio:inspector.classes.when")}</span>
            <select className="st-field" value={cur.when} onChange={(e) => put({ ...cur, when: e.target.value as ModeClassList["when"] })}>
              {WHENS.map((x) => (
                <option key={x} value={x}>
                  {tr(`studio:inspector.classes.whenWord.${x}`)}
                </option>
              ))}
            </select>
          </label>
          <label className="st-side-field">
            <span>{tr("studio:inspector.classes.change")}</span>
            <select className="st-field" value={cur.change} onChange={(e) => put({ ...cur, change: e.target.value as ModeClassList["change"] })}>
              {CHANGES.map((x) => (
                <option key={x} value={x}>
                  {tr(`studio:inspector.classes.changeWord.${x}`)}
                </option>
              ))}
            </select>
          </label>
        </div>
      )}
      <ul className="st-vars-list">
        {list.map((o, k) => {
          const shown = all.find((c) => c.name === o.class)?.display || o.class;
          const missing = all.length > 0 && !all.some((c) => c.name === o.class);
          return (
            <li key={o.class} className="st-var">
              <strong>{shown}</strong>
              {missing && <span className="st-muted"> {tr("studio:inspector.classes.missing")}</span>}
              <div className="st-var-row">
                <select className="st-field" value={o.team} aria-label={tr(`studio:inspector.classes.${teamWord}`, { name: shown })} onChange={(e) => put({ ...cur, classes: list.map((x, j) => (j === k ? { ...x, team: e.target.value as "any" | "t" | "ct" } : x)) })}>
                  <option value="any">{tr("studio:inspector.weapons.both")}</option>
                  <option value="t">{tr("studio:inspector.weapons.t")}</option>
                  <option value="ct">{tr("studio:inspector.weapons.ct")}</option>
                </select>
              </div>
              <button type="button" className="btn small" onClick={() => put({ ...cur, classes: list.filter((_, j) => j !== k) })}>
                {tr("studio:inspector.remove")}
              </button>
            </li>
          );
        })}
      </ul>
      {free.length > 0 && list.length < 32 ? (
        <select className="st-field" value="" aria-label={tr("studio:inspector.classes.add")} onChange={(e) => { const c = all.find((x) => x.name === e.target.value); if (c) put({ ...cur, classes: [...list, { class: c.name, team: c.team === "t" || c.team === "ct" ? c.team : "any" }] }); }}>
          <option value="">{tr("studio:inspector.classes.add")}</option>
          {free.map((c) => (
            <option key={c.name} value={c.name}>
              {c.display || c.name}
            </option>
          ))}
        </select>
      ) : (
        !all.length && <p className="st-side-help">{tr("studio:inspector.classes.makeFirst")}</p>
      )}
    </>
  );
}

/** The game settings the mode's cfg sets (each map, after base.cfg): Set Setting's choices. */
function ModeSettings() {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const choices = nodeDef("game.set_cvar")?.params.find((p) => p.id === "cvar")?.choices ?? [];
  const list = graph.mode.settings ?? [];
  const put = (next: { cvar: string; value: number }[]) => edit((g) => ({ ...g, mode: { ...g.mode, settings: next } }));
  return (
    <>
      <h4 className="st-side-sub">{tr("studio:inspector.gameSettings")}</h4>
      <p className="st-side-help">{tr("studio:inspector.setEveryMapAfter")}</p>
      <ul className="st-vars-list">
        {list.map((st, k) => (
          <li key={k} className="st-var">
            {(() => {
              // a yes/no setting is a switch, a number one shows its unit; the whole name shows
              // (UX review M9)
              const label = choices.find(([c]) => c === st.cvar)?.[1] ?? st.cvar;
              const yesNo = /\(1 on\b/.test(label);
              const unit = /\(([^)]*)\)/.exec(label)?.[1] ?? "";
              const set = (value: number) => put(list.map((x, j) => (j === k ? { ...x, value } : x)));
              return (
                <>
                  <select className="st-field st-setting-pick" value={st.cvar} title={label} onChange={(e) => put(list.map((x, j) => (j === k ? { ...x, cvar: e.target.value } : x)))} aria-label={tr("studio:inspector.setting")}>
                    {choices.map(([c, l]) => (
                      <option key={c} value={c}>
                        {l.replace(/ \(1 on\)$/, "")}
                      </option>
                    ))}
                  </select>
                  <div className="st-var-row">
                    {yesNo ? (
                      <label className="st-side-check">
                        <input type="checkbox" role="switch" checked={st.value !== 0} onChange={(e) => set(e.target.checked ? 1 : 0)} aria-label={label.replace(/ \(.*\)$/, "")} /> {st.value !== 0 ? tr("studio:inspector.on") : tr("studio:inspector.off")}
                      </label>
                    ) : (
                      <>
                        <NumberField value={st.value} min={0} max={100000} onChange={set} />
                        {unit && <span className="st-muted">{unit}</span>}
                      </>
                    )}
                  </div>
                </>
              );
            })()}
            <button type="button" className="btn small" onClick={() => put(list.filter((_, j) => j !== k))}>
              {tr("studio:inspector.remove")}
            </button>
          </li>
        ))}
      </ul>
      <button type="button" className="btn small" disabled={list.length >= 32 || !choices.length} title={list.length >= 32 ? tr("studio:inspector.aModeHasAtMost") : !choices.length ? tr("studio:inspector.everySettingIsAlready") : undefined} onClick={() => put([...list, { cvar: choices[0][0], value: 1 }])}>
        {tr("studio:inspector.addASetting")}
      </button>
    </>
  );
}

/** One variable's details (picked in the left panel). */
function VariableDetails({ id }: { id: string }) {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const selectVar = useStudio((s) => s.selectVar);
  const v = allVariables(graph).find((x) => x.id === id);
  if (!v) return null;
  const owner = graph.functions?.find((f) => f.locals?.some((x) => x.id === id));
  const complex = /^(array|map)<|^struct:/.test(v.type);
  const used = graph.nodes.filter((n) => n.params.var === id).length;
  return (
    <aside className="st-side" aria-label={tr("studio:inspector.details")}>
      <p className="st-side-kicker">{tr("studio:inspector.detailsKind", { kind: owner ? tr("studio:inspector.localVariable", { name: owner.name }) : tr("studio:inspector.variable") })}</p>
      <div className="st-side-fields">
        <label className="st-side-field">
          <span>{tr("studio:inspector.name")}</span>
          <TextField value={v.name} max={30} allowed={LABEL_CHARS} fresh={v.id} onChange={(name) => edit((g) => updateVariable(g, v.id, { name }))} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.type")}</span>
          <TypePicker graph={graph} value={v.type} onChange={(type) => edit((g) => updateVariable(g, v.id, { type }))} />
        </label>
        {!owner && (
          <>
            <label className="st-side-field">
              <span>{tr("studio:inspector.one")}</span>
              <select className="st-field" value={v.scope} disabled={complex} title={complex ? tr("studio:inspector.arraysMapsAndStructs") : undefined} onChange={(e) => edit((g) => updateVariable(g, v.id, { scope: e.target.value as GVariable["scope"] }))}>
                <option value="mode">{tr("studio:inspector.theWholeMode")}</option>
                <option value="player">{tr("studio:inspector.eachPlayerReset")}</option>
                <option value="team">{tr("studio:inspector.eachTeam")}</option>
              </select>
            </label>
            <label className="st-side-field">
              <span>{tr("studio:inspector.kept")}</span>
              <select className="st-field" value={v.reset ?? "never"} onChange={(e) => edit((g) => updateVariable(g, v.id, { reset: e.target.value as "never" | "round" }))}>
                <option value="never">{tr("studio:inspector.forTheMap")}</option>
                <option value="round">{tr("studio:inspector.startsAgainEachRound")}</option>
              </select>
            </label>
          </>
        )}
        <label className="st-side-field">
          <span>{tr("studio:inspector.starts")}</span>
          <ValueField type={v.type} value={v.default} graph={graph} onChange={(d) => edit((g) => updateVariable(g, v.id, { default: d }))} />
        </label>
      </div>
      {!owner && v.scope === "mode" && (v.type === "number" || v.type === "bool") && <SettingFields v={v} />}
      <p className="st-side-help">
        {tr("studio:inspector.usedByGetSet", { count: used })}
      </p>
      <button
        type="button"
        className="btn small"
        onClick={async () => {
          if (await askDelete({ kind: "var", id: v.id })) selectVar(null);
        }}
      >
        {tr("studio:inspector.removeThisVariable")}
      </button>
    </aside>
  );
}

/** Inputs, outputs or fields: a name and a type each, added and removed here. */
function Members({ graph, list, prefix, exec, containers = true, structs = true, max = 12, onChange, noun }: { graph: Graph; list: GMember[]; prefix: string; exec?: boolean; containers?: boolean; structs?: boolean; max?: number; onChange: (l: GMember[]) => void; noun: "input" | "output" | "field" }) {
  return (
    <>
      <ul className="st-vars-list">
        {list.map((m, k) => (
          <li key={m.id} className="st-var">
            <div className="st-var-row">
              <TextField value={m.name} max={30} allowed={LABEL_CHARS} onChange={(name) => onChange(list.map((x, j) => (j === k ? { ...x, name } : x)))} />
              <button type="button" className="btn small" aria-label={tr("studio:inspector.moveUp", { name: m.name })} disabled={k === 0} onClick={() => onChange(list.map((x, j) => (j === k - 1 ? list[k] : j === k ? list[k - 1] : x)))}>
                ↑
              </button>
              <button type="button" className="btn small" aria-label={tr("studio:a11y.removeName", { name: m.name })} onClick={() => onChange(list.filter((_, j) => j !== k))}>
                ×
              </button>
            </div>
            <TypePicker graph={graph} value={m.type} exec={exec} containers={containers} structs={structs} onChange={(type) => onChange(list.map((x, j) => (j === k ? { ...x, type } : x)))} />
          </li>
        ))}
      </ul>
      <button type="button" className="btn small" disabled={list.length >= max} title={list.length >= max ? tr("studio:inspector.most", { max }) : undefined} onClick={() => onChange([...list, { id: freshMember(list, prefix), name: tr(`studio:inspector.member.${noun}`, { number: list.length + 1 }), type: "number" }])}>
        {tr(`studio:inspector.addMember.${noun}`)}
      </button>
    </>
  );
}

/** A Function, Macro, struct or enum (picked in the left panel). */
function PartDetails({ id, embedded = false }: { id: string; embedded?: boolean }) {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const { selectPart, openTab } = useStudio.getState();
  const ask = useConfirm();
  const f = graph.functions?.find((x) => x.id === id);
  const m = graph.macros?.find((x) => x.id === id);
  const st = graph.structs?.find((x) => x.id === id);
  const en = allEnums(graph).find((x) => x.id === id);
  const calls = graph.nodes.filter((n) => n.params.func === id || n.params.macro === id).length;
  const library = useStudio((s) => s.library);
  const from = (f ?? m ?? st ?? en)?.from;
  const newer = newerInLibrary(library, from);
  const update = async () => {
    if (!newer || !from) return;
    if (!(await ask(tr("studio:inspector.updateToVersion", { name, version: newer.itemVersion }), { ok: tr("studio:inspector.update") }))) return;
    edit((g) => insertItem(g, newer, id).graph);
  };
  const name = f?.name ?? m?.name ?? st?.name ?? en?.name ?? "";
  const rename = (v: string) => edit((g) => (f ? updateFunction(g, id, { name: v }) : m ? updateMacro(g, id, { name: v }) : st ? updateStruct(g, id, { name: v }) : updateEnum(g, id, { name: v })));
  const drop = async () => {
    if (f) {
      if (await askDelete({ kind: "fn", id })) selectPart(null);
      return;
    }
    if (!(await ask(tr(m ? "studio:inspector.removeWithGraph" : "studio:inspector.removePart", { name }), { ok: tr("studio:inspector.remove"), danger: true }))) return;
    edit((g) => (m ? removeGraphPart(g, id) : removeType(g, id)));
    selectPart(null);
  };
  const Box = embedded ? "div" : "aside";
  return (
    <Box className={embedded ? "st-side-embed" : "st-side"} aria-label={embedded ? undefined : tr("studio:inspector.details")}>
      <p className="st-side-kicker">{((kind: string) => (embedded ? kind : tr("studio:inspector.detailsKind", { kind })))(f ? (f.pure ? tr("studio:inspector.pureFunction") : tr("studio:inspector.function")) : m ? tr("studio:inspector.macro") : st ? tr("studio:inspector.struct") : tr("studio:inspector.enum"))}</p>
      {from && (
        <div className={newer ? "st-update" : "st-side-help"}>
          {newer ? (
            <>
              <p className="st-side-help">
                {tr("studio:inspector.libraryNewer", { name: newer.name, version: newer.itemVersion, current: from.version })}
              </p>
              <button type="button" className="btn small" onClick={() => void update()}>
                {tr("studio:inspector.updateFromLibrary")}
              </button>
            </>
          ) : (
            <span className="st-muted">{tr("studio:inspector.yourLibrary")}{library.some((x) => x.id === from.lib) ? tr("studio:inspector.versionUpToDate", { version: from.version }) : tr("studio:inspector.noLonger")}.</span>
          )}
        </div>
      )}
      <div className="st-side-fields">
        <label className="st-side-field">
          <span>{tr("studio:inspector.name")}</span>
          <TextField value={name} max={30} allowed={LABEL_CHARS} fresh={id} onChange={rename} />
        </label>
        {f && (
          <label className="st-side-check">
            <input type="checkbox" checked={!!f.pure} onChange={() => edit((g) => ({ ...updateFunction(g, id, { pure: !f.pure || undefined }), nodes: g.nodes.map((n) => (n.params.func === id && (n.type === "fn.call" || n.type === "fn.call_pure") ? { ...n, type: f.pure ? "fn.call" : "fn.call_pure" } : n)) }))} />
            <span>{tr("studio:inspector.pureNoFlowPins")}</span>
          </label>
        )}
      </div>
      {(f || m) && (
        <>
          <h4 className="st-side-sub">{tr("studio:inspector.inputs")}</h4>
          <Members graph={graph} list={(f ?? m)!.inputs} prefix="a" exec={!!m} noun="input" onChange={(inputs) => edit((g) => (f ? updateFunction(g, id, { inputs }) : updateMacro(g, id, { inputs })))} />
          <h4 className="st-side-sub">{tr("studio:inspector.outputs")}</h4>
          <Members graph={graph} list={(f ?? m)!.outputs} prefix="r" exec={!!m} noun="output" onChange={(outputs) => edit((g) => (f ? updateFunction(g, id, { outputs }) : updateMacro(g, id, { outputs })))} />
          <p className="st-side-help">
            {tr("studio:inspector.calledFromPlaces", { count: calls })}{" "}
            <button type="button" className="btn small" onClick={() => openTab(id)}>
              {tr("studio:inspector.openItsGraph")}
            </button>
          </p>
        </>
      )}
      {st && (
        <>
          <h4 className="st-side-sub">{tr("studio:inspector.fields")}</h4>
          <Members graph={graph} list={st.fields} prefix="f" containers={false} structs={false} noun="field" onChange={(fields) => edit((g) => updateStruct(g, id, { fields }))} />
          <p className="st-side-help">{tr("studio:inspector.drag")}</p>
        </>
      )}
      {en && (
        <>
          <h4 className="st-side-sub">{tr("studio:inspector.values")}</h4>
          <ul className="st-vars-list">
            {en.values.map((v, k) => (
              <li key={k} className="st-var">
                <div className="st-var-row">
                  <TextField value={v} max={30} allowed={LABEL_CHARS} onChange={(x) => edit((g) => updateEnum(g, id, { values: en.values.map((y, j) => (j === k ? x : y)) }))} />
                  <button type="button" className="btn small" aria-label={tr("studio:a11y.removeName", { name: v })} disabled={en.values.length <= 1} title={en.values.length <= 1 ? tr("studio:inspector.anEnumNeedsAtLeast") : undefined} onClick={() => edit((g) => updateEnum(g, id, { values: en.values.filter((_, j) => j !== k) }))}>
                    ×
                  </button>
                </div>
              </li>
            ))}
          </ul>
          <button type="button" className="btn small" disabled={en.values.length >= 32} title={en.values.length >= 32 ? tr("studio:inspector.anEnumHasAtMost") : undefined} onClick={() => edit((g) => updateEnum(g, id, { values: [...en.values, tr("studio:defaults.valueN", { number: en.values.length + 1 })] }))}>
            {tr("studio:inspector.addValue")}
          </button>
        </>
      )}
      <p className="st-side-help">
        <button type="button" className="btn small" onClick={() => void drop()}>
          Remove “{name}”
        </button>
      </p>
    </Box>
  );
}

const COMMENT_COLOURS = ["#5b6a4b", "#4a5a6a", "#6a4a8a", "#2f6a4a", "#7a6a2b", "#7a2b2b", "#2f4f7a", "#555555"];

const cleanLabel = (v: string, max: number) => [...v].filter((c) => LABEL_CHARS.test(c)).join("").slice(0, max);

const MARKER_ID = /^[a-z0-9_]{0,24}$/;
const ICONS = ["flag", "skull", "star", "crate", "door", "person", "arrow", "circle", "bolt", "heart"];
const RESERVED = ["classname", "origin", "angles", "angle", "model", "targetname", "target", "mode", "kind", "order", "path", "size", "radius", "spawnflags"];

/** One key a marker carries in the map. */
function MarkerKeyRow({ k, onChange, onRemove }: { k: GMarkerKey; onChange: (k: GMarkerKey) => void; onRemove: () => void }) {
  const choicesText = (k.choices ?? []).map(([v, l]) => (v === l ? v : `${v}=${l}`)).join(", ");
  return (
    <li className="st-var">
      <div className="st-mk-key-row">
        <TextField value={k.name} max={24} allowed={MARKER_ID} onChange={(name) => onChange({ ...k, name })} />
        <select className="st-field" value={k.type} aria-label={tr("studio:inspector.keyType")} onChange={(e) => {
          const type = e.target.value as GMarkerKey["type"];
          onChange({ ...k, type, default: type === "number" ? 0 : type === "bool" ? false : type === "choice" ? k.choices?.[0]?.[0] ?? "" : "", choices: type === "choice" ? k.choices ?? [] : undefined });
        }}>
          <option value="number">{tr("studio:inspector.number")}</option>
          <option value="text">{tr("studio:inspector.text")}</option>
          <option value="bool">{tr("studio:inspector.yesNo")}</option>
          <option value="choice">{tr("studio:inspector.choice")}</option>
        </select>
        <button type="button" className="btn small" aria-label={tr("studio:inspector.removeTheKey", { name: k.name })} onClick={onRemove}>×</button>
      </div>
      {RESERVED.includes(k.name) && <p className="st-side-help bad">{tr("studio:inspector.mapsUseThemselvesPickAnother", { name: k.name })}</p>}
      <label className="st-side-field">
        <span>{tr("studio:inspector.default")}</span>
        {k.type === "number" ? (
          <NumberField value={Number(k.default ?? 0)} onChange={(v) => onChange({ ...k, default: v })} />
        ) : k.type === "bool" ? (
          <select className="st-field" value={k.default ? "1" : "0"} onChange={(e) => onChange({ ...k, default: e.target.value === "1" })}>
            <option value="1">{tr("studio:inspector.yes")}</option>
            <option value="0">{tr("studio:inspector.no")}</option>
          </select>
        ) : k.type === "choice" ? (
          <select className="st-field" value={String(k.default ?? "")} onChange={(e) => onChange({ ...k, default: e.target.value })}>
            {(k.choices ?? []).map(([v, l]) => (
              <option key={v} value={v}>{l}</option>
            ))}
          </select>
        ) : (
          <TextField value={String(k.default ?? "")} max={60} allowed={LABEL_CHARS} onChange={(v) => onChange({ ...k, default: v })} />
        )}
      </label>
      {k.type === "choice" && (
        <label className="st-side-field">
          <span>{tr("studio:inspector.choicesValueLabel")}</span>
          <input className="st-field" defaultValue={choicesText} placeholder={tr("studio:inspector.northNorthSouthSouth")} onBlur={(e) => {
            const choices = splitList(e.target.value).slice(0, 16).map((x) => {
              const [v, l] = x.split(/[=＝]/).map((y) => y.trim());
              return [v.toLowerCase().replace(/[^a-z0-9_]/g, "_").slice(0, 24), (l || v).slice(0, 30)] as [string, string];
            });
            onChange({ ...k, choices, default: choices.some(([v]) => v === k.default) ? k.default : choices[0]?.[0] ?? "" });
          }} />
        </label>
      )}
      <label className="st-side-field">
        <span>{tr("studio:inspector.help")}</span>
        <TextField value={k.help ?? ""} max={120} allowed={LABEL_CHARS} onChange={(help) => onChange({ ...k, help })} />
      </label>
    </li>
  );
}

/** A map marker (picked under Map markers): what a map for this mode places. */
function MarkerDetails({ id }: { id: string }) {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const { selectPart } = useStudio.getState();
  const ask = useConfirm();
  const m = graph.markers!.find((x) => x.id === id)!;
  const set = (patch: Partial<GMarker>) => {
    edit((g) => updateMarker(g, id, patch));
    if (patch.id && patch.id !== id) selectPart(`mk:${patch.id}`);
  };
  const used = graph.nodes.filter((n) => n.params.marker === id).length;
  const keys = m.keys ?? [];
  const setKey = (i: number, k: GMarkerKey) => set({ keys: keys.map((x, j) => (j === i ? k : x)) });
  return (
    <aside className="st-side" aria-label={tr("studio:inspector.details")}>
      <p className="st-side-kicker">{tr("studio:inspector.detailsMapMarker")}</p>
      <div className="st-side-fields">
        <label className="st-side-field">
          <span>{tr("studio:inspector.name")}</span>
          <TextField value={m.label} max={30} allowed={LABEL_CHARS} onChange={(label) => set({ label })} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.idInTheMapKind")}</span>
          <TextField value={m.id} max={24} allowed={MARKER_ID} onChange={(v) => v && !(graph.markers ?? []).some((x) => x.id === v && x.id !== id) && set({ id: v })} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.whatItsForMapMakers")}</span>
          <TextField value={m.description} max={200} allowed={LABEL_CHARS} onChange={(description) => set({ description })} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.shape")}</span>
          <select className="st-field" value={m.type} onChange={(e) => {
            const type = e.target.value as GMarker["type"];
            set({ type, size: type === "area" ? m.size ?? [256, 256, 128] : undefined, radius: type === "area" ? m.radius : undefined });
          }}>
            <option value="point">{tr("studio:inspector.aPointOneSpot")}</option>
            <option value="area">{tr("studio:inspector.anAreaABox")}</option>
            <option value="path">{tr("studio:inspector.aPathSpotsInOrder")}</option>
          </select>
        </label>
        {m.type === "area" && (
          <label className="st-side-field">
            <span>{m.radius != null ? tr("studio:inspector.radius") : tr("studio:inspector.boxXYZ")}</span>
            {m.radius != null ? (
              <NumberField value={m.radius} min={1} max={16384} onChange={(radius) => set({ radius })} />
            ) : (
              <span className="st-var-row st-num-row">
                {[0, 1, 2].map((i) => (
                  <NumberField key={i} value={(m.size ?? [256, 256, 128])[i]} min={1} max={16384} onChange={(v) => set({ size: (m.size ?? [256, 256, 128]).map((x, j) => (j === i ? v : x)) as [number, number, number] })} />
                ))}
              </span>
            )}
            <button type="button" className="btn small" onClick={() => set(m.radius != null ? { radius: undefined, size: [256, 256, 128] } : { radius: 256, size: undefined })}>
              {m.radius != null ? tr("studio:inspector.useABox") : tr("studio:inspector.useACircle")}
            </button>
          </label>
        )}
        <label className="st-side-field">
          <span>{m.type === "path" ? tr("studio:inspector.pathsAtLeast") : tr("studio:inspector.least")}</span>
          <NumberField value={m.min} min={0} max={64} onChange={(min) => set({ min: Math.round(min), max: m.max != null && m.max < min ? Math.round(min) || 1 : m.max })} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.atMostEmptyNoLimit")}</span>
          <input className="st-field st-field-num" type="number" min={1} max={64} value={m.max ?? ""} onChange={(e) => {
            const v = e.target.value === "" ? undefined : Math.max(1, Math.min(64, Math.round(Number(e.target.value))));
            if (v === undefined || Number.isFinite(v)) set({ max: v });
          }} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.colorInTheEditor")}</span>
          <input className="st-field" type="color" value={m.colour || "#d9c27a"} onChange={(e) => set({ colour: e.target.value })} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.icon")}</span>
          <select className="st-field" value={m.icon || "flag"} onChange={(e) => set({ icon: e.target.value })}>
            {ICONS.map((i) => (
              <option key={i} value={i}>{i[0].toUpperCase() + i.slice(1)}</option>
            ))}
          </select>
        </label>
      </div>
      <h4 className="st-side-sub">{tr("studio:inspector.keysMapMakersSet")}</h4>
      <ul className="st-vars-list">
        {keys.map((k, i) => (
          <MarkerKeyRow key={i} k={k} onChange={(x) => setKey(i, x)} onRemove={() => set({ keys: keys.filter((_, j) => j !== i) })} />
        ))}
      </ul>
      <button type="button" className="btn small" disabled={keys.length >= 8} title={keys.length >= 8 ? tr("studio:inspector.atMost8Keys") : undefined} onClick={() => {
        let n = keys.length + 1;
        while (keys.some((k) => k.name === `key_${n}`)) n++;
        set({ keys: [...keys, { name: `key_${n}`, type: "number", default: 0, help: "" }] });
      }}>
        {tr("studio:inspector.addKey")}
      </button>
      <p className="st-side-help">
        <Trans t={tr} k={m.type === "path" ? "studio:inspector.markerHelpPath" : "studio:inspector.markerHelp"} vars={{ id: m.id, count: used }} components={{ code: <code /> }} />
      </p>
      <p className="st-side-help">
        <button type="button" className="btn small" onClick={async () => {
          if (!(await ask(tr("studio:inspector.removeTheMapMarkerNodes", { label: m.label }), { ok: tr("studio:inspector.remove"), danger: true }))) return;
          edit((g) => removeMarker(g, id));
          selectPart(null);
        }}>
          Remove “{m.label}”
        </button>
      </p>
    </aside>
  );
}

/** The kit's advice for map makers: size, players, notes. */
function MapAdvice() {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const k = graph.mapKit ?? { size: "" as const, notes: "" };
  const set = (patch: Partial<NonNullable<Graph["mapKit"]>>) => edit((g) => ({ ...g, mapKit: { ...(g.mapKit ?? { size: "", notes: "" }), ...patch } }));
  return (
    <aside className="st-side" aria-label={tr("studio:inspector.details")}>
      <p className="st-side-kicker">{tr("studio:inspector.detailsMapAdvice")}</p>
      <p className="st-side-help">{tr("studio:inspector.goesInTheModesMap")}</p>
      <div className="st-side-fields">
        <label className="st-side-field">
          <span>{tr("studio:inspector.mapSize")}</span>
          <select className="st-field" value={k.size} onChange={(e) => set({ size: e.target.value as "" })}>
            <option value="">{tr("studio:inspector.any")}</option>
            <option value="small">{tr("studio:inspector.smallUpTo2048Across")}</option>
            <option value="medium">{tr("studio:inspector.mediumUpTo4096")}</option>
            <option value="large">{tr("studio:inspector.large")}</option>
          </select>
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.players")}</span>
          <NumberField value={k.playersMin ?? 1} min={1} max={32} onChange={(v) => set({ playersMin: Math.round(v) })} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.playersTo")}</span>
          <NumberField value={k.playersMax ?? 32} min={1} max={32} onChange={(v) => set({ playersMax: Math.round(v) })} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.notesForMapMakers")}</span>
          <textarea className="st-field" maxLength={600} rows={5} value={k.notes} onChange={(e) => set({ notes: [...e.target.value].filter((c) => LABEL_CHARS.test(c) || c === "\n").join("").replace(/\n/g, " ") })} />
        </label>
      </div>
    </aside>
  );
}

/** A Timeline's tab is open and nothing else is picked: what it is (UX review M8). */
function TimelineDetails({ id }: { id: string }) {
  const graph = useStudio((s) => s.graph)!;
  const tl = graph.timelines?.find((t) => t.id === id);
  if (!tl) return null;
  const plays = graph.nodes.filter((n) => n.type === "timeline.play" && n.params.timeline === id).length;
  const kinds: Record<string, string> = { float: "number", vector: "position", color: "color", event: "events" };
  return (
    <aside className="st-side" aria-label={tr("studio:inspector.details")}>
      <p className="st-side-kicker">{tr("studio:inspector.detailsTimeline")}</p>
      <h3 className="st-side-title">{tl.name}</h3>
      <p className="st-side-help">
        {[tr("studio:inspector.seconds", { seconds: tl.length }), tl.loop ? tr("studio:inspector.looping") : "", tl.autoplay ? tr("studio:inspector.autoplays") : ""].filter(Boolean).join(", ")}.{" "}
        {plays ? tr("studio:inspector.timelinePlays", { count: plays }) : tr("studio:inspector.noTimelinePlays", { name: tl.name })}
      </p>
      <h4 className="st-side-sub">{tr("studio:inspector.tracks")}</h4>
      {tl.tracks.length ? (
        <ul className="st-side-list">
          {tl.tracks.map((t) => (
            <li key={t.id}>
              {t.name} <span className="st-muted">({kinds[t.kind] ?? t.kind}, {tr("studio:count.keys", { count: t.keys.length })})</span>
            </li>
          ))}
        </ul>
      ) : (
        <p className="st-muted">{tr("studio:inspector.noneYetAddOne")}</p>
      )}
      <p className="st-side-help">{tr("studio:inspector.changeItsNameLengthTracks")}</p>
    </aside>
  );
}

export function Inspector() {
  const graph = useStudio((s) => s.graph);
  const selected = useStudio((s) => s.selected);
  const selectedVar = useStudio((s) => s.selectedVar);
  const part = useStudio((s) => s.part);
  const problems = useStudio((s) => s.problems);
  const runs = useStudio((s) => s.debug.runs);
  const edit = useStudio((s) => s.edit);
  const tab = useStudio((s) => s.tab);
  const modeShown = useStudio((s) => s.modeShown);
  if (!graph) return null;
  const tlTab = (graph.timelines ?? []).find((t) => t.id === tab);
  if (tlTab && !modeShown && !selected.length && !part && !selectedVar) return <TimelineDetails id={tlTab.id} />;
  if (selectedVar && allVariables(graph).some((x) => x.id === selectedVar)) return <VariableDetails id={selectedVar} />;
  if (part?.startsWith("mk:") && !selected.length) {
    const id = part.slice(3);
    if (!id) return <MapAdvice />;
    if ((graph.markers ?? []).some((m) => m.id === id)) return <MarkerDetails id={id} />;
  }
  if (part && !selected.length && (graph.customEvents ?? []).some((c) => c.id === part)) return <CustomEventDetails id={part} />;
  if (part && !selected.length) {
    const d = <PartDetails id={part} />;
    if ([...(graph.functions ?? []), ...(graph.macros ?? []), ...(graph.structs ?? []), ...(graph.enums ?? [])].some((x) => x.id === part)) return d;
  }
  const node = selected.length === 1 ? graph.nodes.find((n) => n.id === selected[0]) : undefined;
  const def = node && nodeDef(node.type);

  if (node && def) {
    const mine = problems.filter((p) => p.node === node.id);
    const run = runs[node.id];
    return (
      <aside className="st-side" aria-label={tr("studio:inspector.details")}>
        <p className="st-side-kicker">{tr("studio:inspector.detailsKind", { kind: categoryLabel(def.category) })}</p>
        <h3 className="st-side-title">{nodeTitle(graph, node)}</h3>
        <p className="st-side-help">{def.help}</p>
        {def.needs && <p className="st-side-help st-needs">{def.needs === "components" ? tr("studio:inspector.needsTheGameModeComponents") : tr("studio:inspector.needsLonerStrikesBotBrain")}</p>}
        {orphanValues(node).length > 0 && (
          <div className="st-side-fields" aria-label={tr("studio:inspector.removedSettings")}>
            {orphanValues(node).map((k) => (
              <div key={k} className="st-orphan-value" title={tr("studio:inspector.thisSettingWasRemoved")}>
                <span>Orphaned: {k} = {String(node.params?.[k])}</span>
                <button type="button" className="btn small" onClick={() => edit((g) => clearParam(g, node.id, k))}>{tr("studio:inspector.clear")}</button>
              </div>
            ))}
          </div>
        )}
        {def.params.length > 0 && (
          <div className="st-side-fields">
            {def.params.map((p) => {
              const wiredInstead = def.inputs.some((i) => i.param === p.id && graph.edges.some((e) => e.to.node === node.id && e.to.pin === i.id));
              return (
                <label key={p.id} className="st-side-field">
                  <span>{p.label}</span>
                  {wiredInstead ? (
                    <em className="st-muted">{tr("studio:inspector.fromItsWire")}</em>
                  ) : (
                    <ParamField
                      p={p}
                      value={node.params[p.id] ?? p.default}
                      vars={[...graph.variables, ...(graph.functions?.find((f) => f.id === node.graph)?.locals ?? [])]}
                      nodeVar={allVariables(graph).find((x) => x.id === node.params.var)}
                      nodes={graph.nodes}
                      graph={graph}
                      node={node}
                      onChange={(v) => edit((g) => setParam(g, node.id, p.id, v))}
                    />
                  )}
                </label>
              );
            })}
          </div>
        )}
        {["fn.entry", "fn.return", "macro.entry", "macro.exit"].includes(node.type) && node.graph && <PartDetails id={node.graph} embedded />}
        {!def.reroute && (
          <label className="st-side-check">
            <input type="checkbox" checked={!!node.breakpoint} onChange={() => edit((g) => toggleBreakpoint(g, node.id))} />
            <span>{tr("studio:inspector.breakpointPauseTheWorld")}</span>
          </label>
        )}
        {mine.length > 0 && (
          <ul className="st-problems">
            {mine.map((p, i) => (
              <li key={i} className={p.level}>
                {problemText(p)}
              </li>
            ))}
          </ul>
        )}
        {run && (
          <div className="st-side-run">
            <h4>{tr("studio:inspector.lastTimeItRan")}</h4>
            <div>
              {run.count}× · {run.error ? <span className="st-bad-text">{run.error}</span> : run.result ?? "ran"}
            </div>
            {run.inputs && Object.keys(run.inputs).length > 0 && <Values values={run.inputs} />}
          </div>
        )}
      </aside>
    );
  }

  const comment = selected.length === 1 ? graph.comments.find((c) => c.id === selected[0]) : undefined;
  if (comment)
    return (
      <aside className="st-side" aria-label={tr("studio:inspector.details")}>
        <p className="st-side-kicker">{tr("studio:inspector.detailsComment")}</p>
        <p className="st-side-help">{tr("studio:inspector.doubleClickItsTitleBar")}</p>
        <div className="st-side-fields">
          <div className="st-side-field">
            <span id="st-comment-colour">{tr("studio:inspector.color")}</span>
            <div className="st-swatches" role="radiogroup" aria-labelledby="st-comment-colour">
              {COMMENT_COLOURS.map((c) => (
                <button key={c} type="button" role="radio" aria-checked={(comment.color ?? "#5b6a4b") === c} className={`st-swatch${(comment.color ?? "#5b6a4b") === c ? " on" : ""}`} style={{ background: c }} aria-label={tr("studio:a11y.colorName", { name: c })} onClick={() => edit((g) => ({ ...g, comments: g.comments.map((x) => (x.id === comment.id ? { ...x, color: c } : x)) }))} />
              ))}
            </div>
          </div>
        </div>
      </aside>
    );

  return (
    <aside className="st-side" aria-label={tr("studio:inspector.details")}>
      <p className="st-side-kicker">{graph.mode.weapon ? tr("studio:inspector.detailsWeapon") : tr("studio:inspector.detailsMode")}</p>
      <h3 className="st-side-title">{graph.mode.weapon ? tr("studio:inspector.thisWeapon") : tr("studio:inspector.thisMode")}</h3>
      <div className="st-side-fields">
        <label className="st-side-field">
          <span>{tr("studio:inspector.name")}</span>
          <input className="st-field" value={graph.mode.name} maxLength={40} onChange={(e) => edit((g) => ({ ...g, mode: { ...g.mode, name: cleanLabel(e.target.value, 40) } }))} />
        </label>
        <label className="st-side-field">
          <span>{tr("studio:inspector.description")}</span>
          <input className="st-field" value={graph.mode.description} maxLength={60} onChange={(e) => edit((g) => ({ ...g, mode: { ...g.mode, description: cleanLabel(e.target.value, 60) } }))} />
        </label>
        {!graph.mode.weapon && (
          // (where it's listed in the mode lists and the Game Mode Menu; saved with the mode, so
          // it goes with it when it's shared)
          <label className="st-side-field">
            <span>{tr("studio:inspector.category")}</span>
            <select className="st-field" value={graph.mode.category ?? ""} onChange={(e) => edit((g) => ({ ...g, mode: { ...g.mode, category: (e.target.value || undefined) as typeof g.mode.category } }))}>
              <option value="">{tr("studio:inspector.categoryNone")}</option>
              {CATEGORY_IDS.map((c) => <option key={c} value={c}>{groupLabel(c)}</option>)}
            </select>
            <small className="st-muted">{tr("studio:inspector.categoryNote")}</small>
          </label>
        )}
        <div className="st-side-field">
          <span>{tr("studio:inspector.id")}</span>
          <code className="st-muted">{graph.mode.id}</code>
        </div>
      </div>
      {graph.mode.weapon ? (
        <>
          <h4 className="st-side-sub">{tr("studio:inspector.weaponLogicTitle")}</h4>
          <p className="st-side-help">{tr("studio:inspector.weaponLogicNote", { weapon: graph.mode.weapon })}</p>
        </>
      ) : (
        <>
          <ModeSettings />
          <ModeWeapons />
          <ModeClasses />
          <ModeTranslations />
          <h4 className="st-side-sub">{tr("studio:inspector.requirements")}</h4>
          <Requirements id={graph.mode.id} />
          <ModeExport />
        </>
      )}
      <p className="st-side-help st-keys">
        {tr("studio:inspector.rightClickOrSpaceAdd", keyVars())}
      </p>
    </aside>
  );
}

/** A node's input values as the game saw them (players with team, health, weapon). */
export function Values({ values }: { values: Record<string, unknown> }) {
  return (
    <dl className="st-values">
      {Object.entries(values).map(([k, v]) => (
        <div key={k}>
          <dt>{k}</dt>
          <dd>{showValue(v)}</dd>
        </div>
      ))}
    </dl>
  );
}

export function showValue(v: unknown): string {
  if (v == null) return tr("studio:debugValue.nobody");
  if (typeof v === "object") {
    const p = v as { name?: string; team?: string; hp?: number; alive?: boolean; weapon?: string };
    if (typeof p.name === "string") {
      const team = p.team ?? "?";
      if (!p.alive) return tr("studio:debugValue.dead", { name: p.name, team });
      return p.weapon ? tr("studio:debugValue.aliveWeapon", { name: p.name, team, hp: p.hp, weapon: p.weapon }) : tr("studio:debugValue.alive", { name: p.name, team, hp: p.hp });
    }
    return JSON.stringify(v);
  }
  return String(v);
}

/** A Custom Event: its name, inputs, whether the map can fire it, and where it's used. */
function CustomEventDetails({ id }: { id: string }) {
  const graph = useStudio((s) => s.graph)!;
  const edit = useStudio((s) => s.edit);
  const { selectPart } = useStudio.getState();
  const c = graph.customEvents?.find((x) => x.id === id);
  if (!c) return null;
  const uses = graph.nodes.filter((n) => ["event.custom", "event.call", "timer.by_event"].includes(n.type) && n.params.event === id);
  const drop = async () => {
    if (await askDelete({ kind: "cevent", id })) selectPart(null);
  };
  return (
    <aside className="st-side" aria-label={tr("studio:inspector.details")}>
      <p className="st-side-kicker">{tr("studio:inspector.detailsCustomEvent")}</p>
      <label className="st-side-label">
        {tr("studio:inspector.name")}
        <TextField value={c.name} max={26} allowed={LABEL_CHARS} fresh={id} onChange={(name) => edit((g) => updateCustomEvent(g, id, { name }))} />
      </label>
      <p className="st-side-help">{tr("studio:inspector.addACustomEventNode", { name: c.name })}</p>
      <h4 className="st-side-sub">{tr("studio:inspector.inputs")}</h4>
      <Members graph={graph} list={c.inputs} prefix="i" max={8} noun="input" onChange={(inputs) => edit((g) => updateCustomEvent(g, id, { inputs }))} />
      <label className="st-check-auto">
        <input type="checkbox" checked={!!c.map} onChange={(e) => edit((g) => updateCustomEvent(g, id, { map: e.target.checked }))} /> {tr("studio:inspector.theMapCanFire")}
      </label>
      {c.map && (
        <p className="st-side-help">
          {tr("studio:inspector.inTheMap")} <code>{tr("studio:inspector.lsEvent")}</code> {tr("studio:inspector.entityWithEvent")} <code>{mapName(c.name)}</code>{tr("studio:inspector.or")} <code>{tr("studio:inspector.infoTarget")}</code> {tr("studio:inspector.named")}{" "}<code>lsev_{mapName(c.name)}</code>{tr("studio:inspector.triggerItATriggerMultiple")}
        </p>
      )}
      <p className="st-muted">{uses.length ? tr("studio:inspector.usedByNodes", { count: uses.length }) : tr("studio:inspector.notUsedYet")}</p>
      <button type="button" className="btn danger small" onClick={() => void drop()}>
        {tr("studio:inspector.removeThisCustomEvent")}
      </button>
    </aside>
  );
}

/** "Setting (hosts can change it)": a whole-mode number or yes/no a host sets on the Play page,
 *  the server page, the admin menu or through MCP, without editing the graph. */
function SettingFields({ v }: { v: GVariable }) {
  const edit = useStudio((s) => s.edit);
  const graph = useStudio((s) => s.graph)!;
  const st = v.setting;
  const set = (patch: Partial<NonNullable<GVariable["setting"]>> | null) =>
    edit((g) => updateVariable(g, v.id, { setting: patch === null ? undefined : { label: v.name, help: "", min: 0, max: 100, step: 0, group: "", ...st, ...patch } }));
  const num = (label: string, key: "min" | "max" | "step", help?: string) => (
    <label className="st-side-field" title={help}>
      <span>{label}</span>
      <NumInput className="st-field" value={st?.[key] ?? 0} onChange={(n) => set({ [key]: n })} aria-label={tr("studio:a11y.settingName", { name: label })} />
    </label>
  );
  return (
    <div className="st-side-fields">
      <label className="st-check-auto" title={tr("studio:inspector.hostsSetItsStartValue")}>
        <input type="checkbox" checked={!!st} onChange={(e) => set(e.target.checked ? {} : null)} /> {tr("studio:inspector.settingHostsCanChange")}
      </label>
      {st && (
        <>
          <label className="st-side-field">
            <span>{tr("studio:inspector.label")}</span>
            <TextField value={st.label} max={30} allowed={LABEL_CHARS} onChange={(label) => set({ label })} />
          </label>
          <label className="st-side-field">
            <span>{tr("studio:inspector.help")}</span>
            <TextField value={st.help ?? ""} max={120} allowed={LABEL_CHARS} onChange={(help) => set({ help })} />
          </label>
          <label className="st-side-field">
            <span>{tr("studio:inspector.group")}</span>
            <TextField value={st.group ?? ""} max={20} allowed={LABEL_CHARS} onChange={(group) => set({ group })} />
          </label>
          {v.type === "number" && !st.choices?.length && (
            <>
              {num(tr("studio:inspector.smallest"), "min")}
              {num(tr("studio:inspector.largest"), "max")}
              {num(tr("studio:inspector.step"), "step", tr("studio:inspector.stepHelp"))}
            </>
          )}
          {v.type === "number" && (
            <label className="st-side-field" title={tr("studio:inspector.namedChoicesInstead")}>
              <span>{tr("studio:inspector.choices")}</span>
              <ListField
                value={st.choices ?? []}
                max={300}
                onChange={(l) => {
                  const choices = l.slice(0, 12);
                  set({ choices: choices.length ? choices : undefined });
                }}
              />
            </label>
          )}
          <p className="st-side-help">
            {tr("studio:inspector.itsNameOnServers")} <code>{`lsm_${graph.mode.id}_${v.id}`.toLowerCase()}</code>{tr("studio:inspector.eachServerKeepsItsOwn")}
          </p>
        </>
      )}
    </div>
  );
}
