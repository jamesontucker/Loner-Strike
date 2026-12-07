// The weapon as the preview can draw it. While a number is being typed it may be empty, not a number or
// far out of range: the form says so, and the charts and the range get the nearest the game takes.

import type { Limits, Weapon } from "./weaponsApi";

/** For a key the server sent no range for. */
const PLAIN: Record<string, [number, number]> = {
  damage: [0, 1000], headshot: [1, 10], range_mod: [0.5, 1], range: [64, 8192], clip: [1, 250], reserve: [0, 250], rate: [0.03, 5], reload: [0.2, 10], recoil: [0, 5], spread_deg: [0, 45], pellets: [1, 20], burst: [2, 10],
  proj_speed: [100, 6000], proj_gravity: [0, 2], effect_radius: [0, 1000], effect_damage: [0, 1000], speed: [0, 400], zoom: [0, 2], cost: [0, 16000], ammo_cost: [0, 16000],
};

export function safeWeapon<W extends Weapon>(w: W, limits?: Pick<Limits, "ranges">): W {
  let out: Record<string, unknown> | null = null;
  const put = (k: string, v: unknown) => void ((out ??= { ...(w as Record<string, unknown>) })[k] = v);
  for (const [k, [lo0, hi0]] of Object.entries(PLAIN)) {
    const r = limits?.ranges?.find((x) => x.key === k), lo = r?.min ?? lo0, hi = r?.max ?? hi0;
    const v = (w as Record<string, unknown>)[k];
    const n = typeof v === "number" && Number.isFinite(v) ? Math.min(hi, Math.max(lo, v)) : lo;
    if (n !== v) put(k, n);
  }
  for (const k of ["model_v", "model_p", "model_w", "snd_fire", "snd_reload", "pattern", "proj_model"]) if (typeof (w as Record<string, unknown>)[k] !== "string") put(k, "");
  return (out ?? w) as W;
}
