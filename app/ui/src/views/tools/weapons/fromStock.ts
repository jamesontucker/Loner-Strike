// A custom weapon that starts as one of the game's own guns: its numbers (stock.ts), its model,
// sounds and hold (by standing on it).

import { plain, type Weapon } from "./weaponsApi";
import { stockOf } from "./stock";

/** `like`: any plain gun, for what a stock gun doesn't set. */
export function fromStock(id: string, like: Weapon): Weapon {
  const s = stockOf(id);
  return {
    ...plain(like as Parameters<typeof plain>[0]),
    name: s.id, display: s.label, base: s.id, class: s.cls, fire_mode: s.mode, model_v: "", model_p: "", model_w: "", snd_fire: "", snd_reload: "",
    damage: s.dmg, headshot: 4, range_mod: s.rmod, range: 8192, rate: s.rate, clip: s.clip, reserve: s.reserve, reload: s.reload, recoil: 1,
    spread: s.spread > 0 ? "cone" : "laser", spread_deg: s.spread, pellets: s.pellets, pattern: "", projectile: "none", effect: "none", speed: 0, zoom: s.cls === "sniper" ? 2 : s.id === "aug" || s.id === "sg552" ? 1 : 0, cost: s.price, team: "any", modes: "", hud: "", more: {},
  };
}
