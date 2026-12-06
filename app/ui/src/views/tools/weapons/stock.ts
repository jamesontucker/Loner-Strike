// The stock weapons, for Weapon Studio's comparisons ("vs AK-47"): Counter-Strike 1.6's own
// numbers (damage, distance falloff per 500 units, armor penetration, seconds between shots,
// clip, spare ammo, reload and draw time, price). Draw and reload times are the animations'
// lengths, rounded; the server's base weapon keeps its own draw time for a custom weapon too.

export type Stock = { id: string; label: string; cls: string; mode: string; dmg: number; pellets: number; rmod: number; pen: number; rate: number; clip: number; reserve: number; reload: number; draw: number; price: number; spread: number };

export const STOCK: Stock[] = [
  { id: "ak47", label: "AK-47", cls: "rifle", mode: "auto", dmg: 36, pellets: 1, rmod: 0.98, pen: 1.55, rate: 0.0955, clip: 30, reserve: 90, reload: 2.45, draw: 1.0, price: 2500, spread: 1.0 },
  { id: "m4a1", label: "M4A1", cls: "rifle", mode: "auto", dmg: 32, pellets: 1, rmod: 0.97, pen: 1.4, rate: 0.0875, clip: 30, reserve: 90, reload: 3.05, draw: 1.0, price: 3100, spread: 0.9 },
  { id: "galil", label: "Galil", cls: "rifle", mode: "auto", dmg: 30, pellets: 1, rmod: 0.98, pen: 1.55, rate: 0.0875, clip: 35, reserve: 90, reload: 2.45, draw: 1.0, price: 2000, spread: 1.1 },
  { id: "famas", label: "FAMAS", cls: "rifle", mode: "auto", dmg: 30, pellets: 1, rmod: 0.96, pen: 1.4, rate: 0.0825, clip: 25, reserve: 90, reload: 3.3, draw: 1.0, price: 2250, spread: 1.0 },
  { id: "aug", label: "AUG", cls: "rifle", mode: "auto", dmg: 32, pellets: 1, rmod: 0.96, pen: 1.4, rate: 0.0825, clip: 30, reserve: 90, reload: 3.3, draw: 1.0, price: 3500, spread: 0.8 },
  { id: "sg552", label: "SG 552", cls: "rifle", mode: "auto", dmg: 33, pellets: 1, rmod: 0.955, pen: 1.4, rate: 0.0825, clip: 30, reserve: 90, reload: 3.0, draw: 1.0, price: 3500, spread: 0.8 },
  { id: "mp5navy", label: "MP5", cls: "smg", mode: "auto", dmg: 26, pellets: 1, rmod: 0.84, pen: 1.0, rate: 0.075, clip: 30, reserve: 120, reload: 2.63, draw: 1.0, price: 1500, spread: 1.2 },
  { id: "p90", label: "P90", cls: "smg", mode: "auto", dmg: 21, pellets: 1, rmod: 0.885, pen: 1.5, rate: 0.066, clip: 50, reserve: 100, reload: 3.4, draw: 1.0, price: 2350, spread: 1.3 },
  { id: "ump45", label: "UMP 45", cls: "smg", mode: "auto", dmg: 30, pellets: 1, rmod: 0.82, pen: 1.0, rate: 0.1, clip: 25, reserve: 100, reload: 3.5, draw: 1.0, price: 1700, spread: 1.2 },
  { id: "mac10", label: "MAC-10", cls: "smg", mode: "auto", dmg: 29, pellets: 1, rmod: 0.82, pen: 0.95, rate: 0.07, clip: 30, reserve: 100, reload: 3.15, draw: 1.0, price: 1400, spread: 1.5 },
  { id: "tmp", label: "TMP", cls: "smg", mode: "auto", dmg: 20, pellets: 1, rmod: 0.85, pen: 1.0, rate: 0.07, clip: 30, reserve: 120, reload: 2.12, draw: 1.0, price: 1250, spread: 1.3 },
  { id: "m249", label: "M249", cls: "mg", mode: "auto", dmg: 32, pellets: 1, rmod: 0.97, pen: 1.5, rate: 0.1, clip: 100, reserve: 200, reload: 4.7, draw: 1.0, price: 5750, spread: 1.8 },
  { id: "m3", label: "M3", cls: "shotgun", mode: "pump", dmg: 20, pellets: 9, rmod: 0.7, pen: 1.0, rate: 0.875, clip: 8, reserve: 32, reload: 4.0, draw: 1.0, price: 1700, spread: 3.5 },
  { id: "xm1014", label: "XM1014", cls: "shotgun", mode: "semi", dmg: 20, pellets: 6, rmod: 0.7, pen: 1.0, rate: 0.25, clip: 7, reserve: 32, reload: 3.5, draw: 1.0, price: 3000, spread: 3.5 },
  { id: "awp", label: "AWP", cls: "sniper", mode: "bolt", dmg: 115, pellets: 1, rmod: 0.99, pen: 1.95, rate: 1.45, clip: 10, reserve: 30, reload: 2.5, draw: 1.45, price: 4750, spread: 0.0 },
  { id: "scout", label: "Scout", cls: "sniper", mode: "bolt", dmg: 75, pellets: 1, rmod: 0.98, pen: 1.7, rate: 1.25, clip: 10, reserve: 90, reload: 2.0, draw: 1.25, price: 2750, spread: 0.0 },
  { id: "g3sg1", label: "G3SG1", cls: "sniper", mode: "semi", dmg: 80, pellets: 1, rmod: 0.98, pen: 1.65, rate: 0.25, clip: 20, reserve: 90, reload: 3.5, draw: 1.0, price: 5000, spread: 0.2 },
  { id: "sg550", label: "SG 550", cls: "sniper", mode: "semi", dmg: 70, pellets: 1, rmod: 0.98, pen: 1.45, rate: 0.25, clip: 30, reserve: 90, reload: 3.35, draw: 1.0, price: 4200, spread: 0.2 },
  { id: "deagle", label: "Desert Eagle", cls: "pistol", mode: "semi", dmg: 54, pellets: 1, rmod: 0.81, pen: 1.5, rate: 0.3, clip: 7, reserve: 35, reload: 2.2, draw: 0.75, price: 650, spread: 0.9 },
  { id: "usp", label: "USP", cls: "pistol", mode: "semi", dmg: 34, pellets: 1, rmod: 0.79, pen: 1.0, rate: 0.225, clip: 12, reserve: 100, reload: 2.7, draw: 0.75, price: 500, spread: 0.8 },
  { id: "glock18", label: "Glock", cls: "pistol", mode: "semi", dmg: 25, pellets: 1, rmod: 0.75, pen: 1.05, rate: 0.2, clip: 20, reserve: 120, reload: 2.2, draw: 0.75, price: 400, spread: 0.9 },
  { id: "p228", label: "P228", cls: "pistol", mode: "semi", dmg: 32, pellets: 1, rmod: 0.8, pen: 1.25, rate: 0.2, clip: 13, reserve: 52, reload: 2.7, draw: 0.75, price: 600, spread: 0.9 },
  { id: "fiveseven", label: "Five-SeveN", cls: "pistol", mode: "semi", dmg: 20, pellets: 1, rmod: 0.885, pen: 1.5, rate: 0.2, clip: 20, reserve: 100, reload: 2.7, draw: 0.75, price: 750, spread: 0.9 },
  { id: "elite", label: "Dual Elites", cls: "pistol", mode: "semi", dmg: 36, pellets: 1, rmod: 0.75, pen: 1.05, rate: 0.12, clip: 30, reserve: 120, reload: 4.5, draw: 1.0, price: 800, spread: 1.0 },
];

export const stockOf = (id: string) => STOCK.find((s) => s.id === id) ?? STOCK[0];

/** Counter-Strike 1.6 pays every kill the same, whatever the weapon. */
export const KILL_REWARD = 300;

/** Health damage of one hit through kevlar (and a helmet on the head): the game's armor ratio,
 *  0.5 times the weapon's penetration, never more than the hit itself. */
export const throughArmor = (dmg: number, pen: number) => dmg * Math.min(1, 0.5 * pen);
