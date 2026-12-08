// The nodes' text in the app's language (docs/TRANSLATING.md, The Game Mode Studio's nodes).
//
// nodes.json and nodehelp.json stay English and keyed by node id: saved graphs, the generated
// plugin and the app's compiler only ever see ids. What a node shows (title, help, its pins'
// and settings' labels and help, choices, presets, the example's caption, pin type names) comes
// from locales/<lang>/studio/nodes.json when that language has it, English otherwise.
// scripts/i18n-studio-nodes.py writes the English template translators start from
// (locales/en/studio/nodes.json, never loaded: English is the node files themselves).
//
// The shown fields are swapped in place on the registry's objects (and the help entries once
// loaded), so every place that shows a node's title or a pin's label follows without knowing;
// the English stays here for search and for switching back. Categories are ids too (the
// palette's order, the tabs): their names on screen come from the studio catalog
// (categoryLabel()).
import { addLanguageLoader, hasText, isPseudo, pseudoText, SOURCE, tr } from "../../../i18n";

type Text = { label?: string; help?: string };
type NodeText = {
  title?: string;
  help?: string;
  more?: string;
  risk?: string;
  cost?: string;
  example?: string;
  in?: Record<string, Text>;
  out?: Record<string, Text>;
  params?: Record<string, Text & { choices?: Record<string, string> }>;
  presets?: Record<string, string>;
};
export type NodeOverlay = { pinTypes?: Record<string, string>; nodes?: Record<string, NodeText> };

// (the Studio's tests run outside Vite: no overlays there)
const FILES: Record<string, () => Promise<NodeOverlay>> = (() => {
  try {
    return import.meta.glob<NodeOverlay>(["../../../locales/*/studio/nodes.json", "!../../../locales/en/studio/nodes.json"], { import: "default" });
  } catch {
    return {};
  }
})();
const byLang = (lang: string) => Object.entries(FILES).find(([p]) => p.includes(`/locales/${lang}/studio/`))?.[1];

/** "." in ids is "~" in the overlay's keys (the translation tools split keys at dots). */
const k = (id: string | number) => String(id).replace(/\./g, "~");

type Pin = { id: string; label: string };
type Param = { id: string; label: string; choices?: [string, string][] };
type Def = { type: string; title: string; help: string; inputs: Pin[]; outputs: Pin[]; params: Param[]; presets?: { title: string }[] };
type HelpEntry = { title: string; what: string; more?: string; risk?: string; cost?: string; pins: { id: string; dir: string; help: string }[]; settings: { id: string; help: string }[]; example?: { caption: string } };

let defs: Def[] = [];
let pinTypes: Record<string, { label: string }> = {};
/** the English of every field swapped, by object and field */
const english = new WeakMap<object, Record<string, string>>();
const remember = (o: object, field: string, value: string) => {
  const e = english.get(o) ?? {};
  if (!(field in e)) e[field] = value;
  english.set(o, e);
  return e[field];
};
let current: { lang: string; overlay: NodeOverlay | null } = { lang: SOURCE, overlay: null };
let help: Record<string, HelpEntry> | null = null;

/** The shown text for a field: the language's, or the English (made pseudo in a pseudo-locale). */
function swap<O extends object>(o: O, field: keyof O & string, translated: string | undefined) {
  const en = remember(o, field, (o as Record<string, unknown>)[field] as string);
  const { lang } = current;
  (o as Record<string, unknown>)[field] = isPseudo(lang) ? (en ? pseudoText(lang, en) : en) : translated || en;
}

function apply() {
  const ov = current.overlay;
  for (const [t, meta] of Object.entries(pinTypes)) swap(meta, "label", ov?.pinTypes?.[k(t)]);
  for (const d of defs) {
    const n = ov?.nodes?.[k(d.type)];
    swap(d, "title", n?.title);
    swap(d, "help", n?.help);
    for (const p of d.inputs) swap(p, "label", n?.in?.[k(p.id)]?.label);
    for (const p of d.outputs) swap(p, "label", n?.out?.[k(p.id)]?.label);
    for (const p of d.params) {
      const pt = n?.params?.[k(p.id)];
      swap(p, "label", pt?.label);
      for (const c of p.choices ?? []) swap(c, "1", pt?.choices?.[k(c[0])]);
    }
    (d.presets ?? []).forEach((pr, i) => swap(pr, "title", n?.presets?.[String(i)]));
  }
  if (help) applyHelp(help);
}

function applyHelp(h: Record<string, HelpEntry>) {
  const ov = current.overlay;
  for (const [type, e] of Object.entries(h)) {
    const n = ov?.nodes?.[k(type)];
    swap(e, "title", n?.title);
    swap(e, "what", n?.help);
    if (e.more) swap(e, "more", n?.more);
    if (e.risk) swap(e, "risk", n?.risk);
    if (e.cost) swap(e, "cost", n?.cost);
    if (e.example) swap(e.example, "caption", n?.example);
    for (const p of e.pins) swap(p, "help", (p.dir === "in" ? n?.in : n?.out)?.[k(p.id)]?.help);
    for (const s of e.settings) swap(s, "help", n?.params?.[k(s.id)]?.help);
  }
}

async function load(lang: string) {
  let overlay: NodeOverlay | null = null;
  if (lang !== SOURCE && !isPseudo(lang)) {
    const imp = byLang(lang) ?? (lang.includes("-") ? byLang(lang.split("-")[0]) : undefined);
    overlay = imp ? await imp().catch(() => null) : null;
  }
  current = { lang, overlay };
  apply();
}

/** registry.ts, once: the node definitions to keep in the app's language. */
export function initNodeLanguage(nodeDefs: Def[], types: Record<string, { label: string }>) {
  defs = nodeDefs;
  pinTypes = types;
  addLanguageLoader(load);
}

/** NodeHelp.tsx, when nodehelp.json has loaded: the entries follow the language from then on. */
export function localizeHelp<H extends Record<string, unknown>>(h: H): H {
  help = h as unknown as Record<string, HelpEntry>;
  applyHelp(help);
  return h;
}

/** A category's (or a palette sub-folder's) name on screen: the category itself stays an id
 *  (the palette's order, the tabs); its name is in the studio catalog. */
export function categoryLabel(category: string): string {
  const key = `studio:palette.category.${CAT_KEY[category]}`;
  return CAT_KEY[category] && hasText(key) ? tr(key) : category;
}
const CAT_KEY: Record<string, string> = {"Events": "events", "Conditions": "conditions", "Numbers": "numbers", "Text": "text", "Files": "files", "Variables": "variables", "Flow": "flow", "Functions": "functions", "Macros": "macros", "Arrays": "arrays", "Maps": "maps", "Structs": "structs", "Enums": "enums", "Vectors": "vectors", "Colors": "colors", "Spatial": "spatial", "Timers": "timers", "Round clock": "roundClock", "Players": "players", "Input": "input", "Cooldowns": "cooldowns", "Weapons": "weapons", "Damage": "damage", "Squads": "squads", "Buying": "buying", "Saved": "saved", "Messages": "messages", "Game": "game", "Scoring": "scoring", "Bots": "bots", "Components": "components", "Map markers": "mapMarkers", "Waves": "waves", "Upgrades": "upgrades", "World": "world", "Entities": "entities", "Effects": "effects", "Advanced": "advanced", "Downed": "downed", "Shop": "shop", "NPCs": "npcs", "Battle Royale": "battleRoyale", "Creatures": "creatures", "Data tables": "dataTables", "Projectiles": "projectiles", "HUD & View": "hudView", "Collision": "collision", "Timelines": "timelines", "Custom events": "customEvents", "Starter library": "starterLibrary", "My library": "myLibrary", "Values": "values", "Actions": "actions", "Jailbreak": "jailbreak", "Racing": "racing", "Zombie Escape": "zombieEscape"};

/** A field's English, for search (a translated Studio still finds "give weapon"). */
export function englishOf(o: object, field: string): string | undefined {
  return english.get(o)?.[field];
}

// ---- names inside the app's check messages (1.2) -----------------------------------------
// A check names a node, pin, setting or value type in English ({{node}}, {{label}}, {{type}}...,
// graph.rs): shown as the language has them. Built once per language, on first use.
let names: { lang: string; map: Map<string, string> } | null = null;
function nameMap(): Map<string, string> {
  if (names?.lang === current.lang) return names.map;
  const map = new Map<string, string>();
  const add = (o: object, field: string) => {
    const en = english.get(o)?.[field];
    const shown = (o as Record<string, unknown>)[field];
    if (en && typeof shown === "string" && shown !== en && !map.has(en)) map.set(en, shown);
  };
  for (const d of defs) add(d, "title");
  for (const meta of Object.values(pinTypes)) add(meta, "label");
  for (const d of defs) for (const p of [...d.inputs, ...d.outputs, ...d.params]) add(p, "label");
  names = { lang: current.lang, map };
  return map;
}
/** Message values that are node titles, pin or setting labels, or type names: in the app's language. */
const NAME_ARGS = ["node", "label", "instead", "type", "from", "to"];
export function localizeArgs(args: unknown): unknown {
  if (!args || typeof args !== "object" || current.lang === SOURCE) return args;
  const m = nameMap();
  const out: Record<string, unknown> = { ...(args as Record<string, unknown>) };
  for (const a of NAME_ARGS) if (typeof out[a] === "string" && m.has(out[a] as string)) out[a] = m.get(out[a] as string);
  return out;
}
