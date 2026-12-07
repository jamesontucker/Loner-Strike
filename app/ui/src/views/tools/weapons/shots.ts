// How gm_customweapons sends a shot off (spread_now, aim_dir): a shot's bullets in degrees from the
// aim, and where they land on a player. The flat target and the 3D test range both use it.

import { HIT_MULT, patternPoints, pelletsFired, type Weapon } from "./weaponsApi";

/** distances, in game units (about 2.5 cm each): 5, 15 and 30 m */
export const DISTANCES = [200, 600, 1200];
/** the range's: point blank (1 m: two players' middles, 32 wide each), those, and 60 m */
export const RANGES = [40, ...DISTANCES, 2362];
/** the plugin's spread on the move (spread_now) */
export const STANCE = { still: 1, moving: 1.6, air: 3, ducking: 0.8 } as const;
export type Stance = keyof typeof STANCE;
/** a standing player's hit areas, in units from the feet (72 tall, 32 wide) */
export const AREAS: { part: keyof ReturnType<typeof HIT_MULT>; y0: number; y1: number; half: number }[] = [
  { part: "head", y0: 60, y1: 72, half: 6 },
  { part: "chest", y0: 42, y1: 60, half: 10 },
  { part: "arm", y0: 30, y1: 60, half: 16 },
  { part: "stomach", y0: 32, y1: 42, half: 9 },
  { part: "leg", y0: 0, y1: 32, half: 9 },
];

export function areaAt(x: number, y: number) {
  for (const a of AREAS) if (y >= a.y0 && y < a.y1 && Math.abs(x) <= a.half) return a.part;
  return null;
}

/** One shot's bullets, as the plugin fires them: (yaw, pitch) in degrees from the aim. */
export function shotAngles(w: Weapon, stance: Stance, rnd: () => number = Math.random): [number, number][] {
  const s = w.spread === "laser" ? 0 : w.spread_deg * STANCE[stance];
  if (w.spread === "pattern") {
    const pts = patternPoints(w.pattern);
    const scale = w.spread_deg > 0 ? s / w.spread_deg : 1;
    return (pts.length ? pts : [[0, 0] as [number, number]]).map(([y, p]) => [y * scale, p * scale]);
  }
  return Array.from({ length: pelletsFired(w) }, () => {
    const r = s * Math.sqrt(rnd());
    const a = rnd() * Math.PI * 2;
    return [r * Math.cos(a), r * Math.sin(a)] as [number, number];
  });
}

/** Shots in one trigger pull: auto half a clip (at most 15), burst its burst, else one. */
export const shotsAPull = (w: Weapon) => (w.fire_mode === "auto" ? Math.min(15, Math.max(1, Math.ceil(w.clip / 2))) : w.fire_mode === "burst" ? Math.max(1, Math.min(w.burst, w.clip)) : 1);
