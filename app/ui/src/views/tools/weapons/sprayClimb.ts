// The view climbing over a held trigger, for the Recoil chart and the test range.

import type { Weapon } from "./weaponsApi";

/** About how the aim climbs over a spray (the base's kick times the weapon's recoil) and comes
 *  back after the trigger is let go (the game's punch angle settles at about 10° a second). */
export function sprayClimb(w: Weapon, shots: number) {
  const kick = w.class === "sniper" ? 2.0 : w.class === "shotgun" ? 2.5 : w.class === "pistol" ? 1.2 : 0.7;
  const out: number[] = [];
  let up = 0;
  for (let i = 0; i < shots; i++) {
    out.push(up);
    up = Math.min(up + kick * w.recoil * (i < 3 ? 0.6 : 1), 12);
  }
  return { climb: out, recover: up / 10 };
}
