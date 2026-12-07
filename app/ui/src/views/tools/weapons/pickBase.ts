// The stock gun a custom weapon is built on, picked the way the app and the plugin pick it
// (tools/weapons.rs pick_base): so a changed kind, fire mode or pace shows at once, not when the
// server's check comes back.

import type { Base, Picked, Weapon } from "./weaponsApi";

export function pickBase(w: Weapon, bases: Base[]): Picked | undefined {
  const named = bases.find((b) => b.name === w.base.trim().toLowerCase().replace(/^weapon_/, ""));
  if (named) return { base: named.name, auto: false, slot: named.slot, rate: named.rate };
  const mode = w.fire_mode === "burst" ? "auto" : w.fire_mode;
  let best: Base | undefined, least = Infinity;
  for (const b of bases) {
    if (b.name === "elite") continue;
    let score = Math.abs(b.rate - w.rate) / Math.max(w.rate, 0.05);
    if (b.class !== w.class) score += 10;
    if (mode !== b.mode && !(mode === "semi" && b.mode === "auto" && w.class !== "pistol")) score += 3;
    if (w.team === "t" && ["m4a1", "famas", "aug"].includes(b.name)) score += 0.5;
    if (w.team === "ct" && ["ak47", "galil", "sg552"].includes(b.name)) score += 0.5;
    // (the first of equal scores)
    if (score < least) [best, least] = [b, score];
  }
  return best && { base: best.name, auto: true, slot: best.slot, rate: best.rate };
}
