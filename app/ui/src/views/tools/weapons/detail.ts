// Basics and Advanced: which of a weapon's sections each shows, and what's set in the Advanced ones (the
// Basics say so in a line each, so nothing that's on is out of sight).

import { createContext } from "react";
import { isItem, more, type LayerSchema, type Problem, type Weapon } from "./weaponsApi";

export type Detail = "basics" | "advanced";
const BASICS = ["look", "itemname", "item", "projectile", "damage", "ammo", "firing", "buying"];
/** what an item does is all there is to it */
export const inBasics = (id: string, w: Weapon) => BASICS.includes(id) || (id === "behaviors" && isItem(w));
/** whether a section is on show */
export const ShowSection = createContext<(id: string) => boolean>(() => true);

const FILES = ["model_v", "model_p", "model_w", "snd_fire", "snd_reload", "hud"] as const;

/** The Advanced sections that aren't as a plain gun has them: how many settings (0: it just isn't), or
 *  something to fix. */
export function setInAdvanced(w: Weapon, schema: LayerSchema | undefined, problems: Problem[], logic: boolean): { id: string; count: number; error: boolean }[] {
  const item = isItem(w), proj = w.projectile !== "none" || more(w, "part") === "1";
  const group = (g: string) => (schema?.keys ?? []).filter((k) => k.group === g).map((k) => k.key);
  const set = (keys: string[]) => keys.filter((k) => more(w, k) !== "" && !(k === "kind" && more(w, k) === "weapon")).length;
  const sections: [string, string[], number][] = [
    ...(item
      ? []
      : ([
          ["spread", ["spread", "spread_deg", "pellets", "pattern"], w.spread !== "cone" || w.pellets > 1 ? 1 : 0],
          ["files", ["base", ...FILES], FILES.filter((k) => String(w[k] ?? "").trim()).length + (w.base !== "auto" ? 1 : 0)],
        ] as [string, string[], number][])),
    ["kind", group("other"), set(group("other").filter((k) => !item || k !== "kind"))],
    ["effects", (schema?.fxEvents ?? []).map((e) => `fx_${e}`), set((schema?.fxEvents ?? []).map((e) => `fx_${e}`))],
    ...(item ? [] : ([[proj ? "physics" : "hitscan", group(proj ? "projectile" : "hitscan"), set(group(proj ? "projectile" : "hitscan"))], ["behaviors", (schema?.triggers ?? []).map((t) => `on_${t}`), set((schema?.triggers ?? []).map((t) => `on_${t}`))]] as [string, string[], number][])),
    ["logic", [], logic ? 1 : 0],
  ];
  return sections.map(([id, keys, count]) => ({ id, count, error: problems.some((p) => p.error && keys.includes(p.field)) })).filter((x) => x.count > 0 || x.error);
}
