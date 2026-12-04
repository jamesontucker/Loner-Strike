// Picks a type, as Blueprints' variable type menu does: one value, an array of them, or a map
// from text, numbers or players to them; the item a plain type, an enum or a struct of the mode.

import { container } from "./registry";
import { BASE_TYPES, KEY_TYPES, typeLabel } from "./pins";
import { BUILTIN_ENUMS, type Graph } from "./schema";
import { tr } from "../../../i18n";

const BASE_NAMES: Record<string, string> = {
  get number() { return tr("studio:typePicker.type.number"); }, get bool() { return tr("studio:typePicker.type.bool"); }, get text() { return tr("studio:typePicker.type.text"); }, get player() { return tr("studio:typePicker.type.player"); }, get entity() { return tr("studio:typePicker.type.entity"); }, get team() { return tr("studio:typePicker.type.team"); }, get vector() { return tr("studio:typePicker.type.vector"); }, get timer() { return tr("studio:typePicker.type.timer"); },
  get model() { return tr("studio:typePicker.type.model"); }, get sprite() { return tr("studio:typePicker.type.sprite"); }, get sound() { return tr("studio:typePicker.type.sound"); }, get decal() { return tr("studio:typePicker.type.decal"); }, get color() { return tr("studio:typePicker.type.color"); },
  get npc() { return tr("studio:typePicker.type.npc"); }, get creature() { return tr("studio:typePicker.type.creature"); }, get projectile() { return tr("studio:typePicker.type.projectile"); }, get volume() { return tr("studio:typePicker.type.volume"); }, get objmarker() { return tr("studio:typePicker.type.objmarker"); }, get component() { return tr("studio:typePicker.type.component"); }, get soundloop() { return tr("studio:typePicker.type.soundloop"); },
};

/** The type menu in groups (StudioTypes.md): what most modes need first, the game's things, files,
 *  handles to something running, then the mode's own. */
const GROUPS: [string, string[]][] = [
  ["Basic", ["number", "bool", "text", "vector", "color", "struct:ls_transform"]],
  ["Game", ["player", "team", "enum:ls_weapon", "enum:ls_hitzone", "enum:ls_dmgkind", "entity", "npc", "creature", "projectile", "volume", "objmarker", "component"]],
  ["Files (loaded with the map)", ["model", "sprite", "sound", "decal"]],
  ["Handles", ["timer", "soundloop"]],
];

export function TypePicker({
  graph,
  value,
  onChange,
  exec = false,
  containers = true,
  structs = true,
  label = tr("studio:inspector.type"),
}: {
  graph: Graph;
  value: string;
  onChange: (t: string) => void;
  /** a Macro's pin can be a flow pin */
  exec?: boolean;
  /** arrays and maps (not for a struct's fields) */
  containers?: boolean;
  /** structs as items (not for a struct's fields) */
  structs?: boolean;
  label?: string;
}) {
  const c = container(value);
  const shape = value === "exec" ? "exec" : c?.kind ?? "single";
  const item = value === "exec" ? "number" : c?.item ?? value;
  const key = c?.key ?? "text";
  const make = (s: string, it: string, k: string) => (s === "exec" ? "exec" : s === "array" ? `array<${it}>` : s === "map" ? `map<${k},${it.startsWith("struct:") ? "number" : it}>` : it);
  const builtinName = (t: string) => BUILTIN_ENUMS.find((e) => `enum:${e.id}` === t)?.name ?? (t === "struct:ls_transform" ? "Transform" : undefined);
  const groups: [string, [string, string][]][] = GROUPS.map(([g, ts]) => [g, ts.filter((t) => (BASE_TYPES as readonly string[]).includes(t) || builtinName(t)).map((t): [string, string] => [t, BASE_NAMES[t] ?? builtinName(t) ?? t])]);
  groups.push(["Mine", [
    ...(graph.enums ?? []).map((e): [string, string] => [`enum:${e.id}`, tr("studio:typePicker.enumName", { name: e.name })]),
    ...(structs && shape !== "map" ? (graph.structs ?? []).map((s): [string, string] => [`struct:${s.id}`, tr("studio:typePicker.structName", { name: s.name })]) : []),
  ]]);
  const items: [string, string][] = groups.flatMap(([, x]) => x);
  return (
    <span className="st-typepick">
      {/* (only when there's a choice: a struct's field is always one value) */}
      {(containers || exec) && (
        <select className="st-field" aria-label={tr("studio:typePicker.oneOrMany", { label })} value={shape} onChange={(e) => onChange(make(e.target.value, item, key))}>
          {exec && <option value="exec">{tr("studio:typePicker.flow")}</option>}
          <option value="single">{tr("studio:typePicker.one")}</option>
          {containers && <option value="array">{tr("studio:typePicker.array")}</option>}
          {containers && <option value="map">{tr("studio:typePicker.map")}</option>}
        </select>
      )}
      {shape === "map" && (
        <>
          <select className="st-field" aria-label={tr("studio:typePicker.mapKeys", { label })} value={key} onChange={(e) => onChange(make("map", item, e.target.value))}>
            {KEY_TYPES.map((k) => (
              <option key={k} value={k}>
                {BASE_NAMES[k]}
              </option>
            ))}
          </select>
          <span className="st-muted">{tr("studio:typePicker.to")}</span>
        </>
      )}
      {shape !== "exec" && (
        <select className="st-field" aria-label={label} value={item} onChange={(e) => onChange(make(shape, e.target.value, key))}>
          {groups.filter(([, x]) => x.length).map(([g, x]) => (
            <optgroup key={g} label={tr(`studio:typePicker.group.${g}`)}>
              {x.map(([k, l]) => (
                <option key={k} value={k}>
                  {l}
                </option>
              ))}
            </optgroup>
          ))}
          {!items.some(([k]) => k === item) && <option value={item}>{tr("studio:typePicker.gone", { type: typeLabel(graph, item) })}</option>}
        </select>
      )}
    </span>
  );
}
