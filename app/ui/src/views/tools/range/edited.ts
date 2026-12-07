// After an edit the range plays what changed, so cause and effect are seen: which thing to do for
// which setting. Nothing for settings that can't be seen (a price, a name).

import type { Class } from "../classes/classesApi";
import { more, type Weapon } from "../weapons/weaponsApi";
import { parseBehaviors } from "./rules";
import type { Act } from "./sim";

const UNSEEN = new Set(["name", "display", "cost", "ammo_cost", "team", "modes", "hud", "picked", "summary", "from"]);

const changed = (a: Record<string, unknown>, b: Record<string, unknown>) => [...new Set([...Object.keys(a), ...Object.keys(b)])].filter((k) => JSON.stringify(a[k]) !== JSON.stringify(b[k]));

/** What to play for a weapon or item's edit (null: nothing to see). */
export function weaponEdit(a: Weapon, b: Weapon): { act: Act; times: number } | null {
  if (a.name !== b.name) return null;
  const keys = [...changed(a, b).filter((k) => k !== "more" && !UNSEEN.has(k)), ...changed(a.more ?? {}, b.more ?? {})];
  if (!keys.length) return null;
  if (more(b, "kind") === "item") return { act: "pickup", times: 1 };
  const k = keys[0], one = (act: Act) => ({ act, times: 1 });
  if (k === "reload" || k === "snd_reload") return one("reload");
  if (["model_v", "model_p", "base", "class"].includes(k)) return one("draw");
  if (k === "model_w" || k === "role" || k === "part") return null;
  if (k === "on_secondary" || k === "zoom" || k === "alt_rate" || k === "proj_remote") return one(k === "proj_remote" ? "fire" : "alt");
  if (k === "on_reload") return one("reloadkey");
  if (k === "on_held") return one("held");
  if (k === "on_timer" || k === "timer") return parseBehaviors(more(b, "on_timer")).length ? one("timer") : null;
  // (how fast it fires: more than one shot)
  return { act: "fire", times: ["rate", "fire_mode", "recoil"].includes(k) && !["auto", "burst"].includes(b.fire_mode) ? 3 : 1 };
}

export function classEdit(a: Class, b: Class): Act | null {
  if (a.name !== b.name) return null;
  for (let i = 0; i < b.abilities.length; i++) {
    const x = a.abilities[i], y = b.abilities[i];
    if (y?.behaviors.trim() && JSON.stringify([x?.behaviors, x?.fx]) !== JSON.stringify([y.behaviors, y.fx])) return `ability${i + 1}`;
  }
  const t = changed(a.triggers, b.triggers)[0];
  if (t) {
    const trg = t.replace(/^(on|fx)_/, "");
    return b.triggers[`on_${trg}`]?.trim() ? `trigger_${trg}` : null;
  }
  const k = changed(a as unknown as Record<string, unknown>, b as unknown as Record<string, unknown>);
  if (k.includes("speed")) return "race";
  if (k.includes("jump") || k.includes("gravity")) return "jump";
  if (["health", "armor", "helmet", "knockback"].some((x) => k.includes(x))) return "shot";
  return null;
}
