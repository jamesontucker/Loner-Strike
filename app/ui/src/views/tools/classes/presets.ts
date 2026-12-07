// Ready-made abilities and builds for Class Studio: one click instead of a list of behaviors with
// numbers (those stay under "Fine-tune").

import type { Ability, Class } from "./classesApi";

type Preset = { id: string; ability: Partial<Ability> & { behaviors: string; key: string } };

/** `key: "press"`: the first of the game's keys no other ability of the class has. */
export const ABILITIES: Preset[] = [
  { id: "dash", ability: { behaviors: "dash force=700 up=120", key: "press", cd: 6, bot: "move", snd: "player/pl_jump2.wav", fx: "trail color=80,200,255 size=6 life=1" } },
  { id: "double_jump", ability: { behaviors: "double_jump jumps=1 up=300", key: "jump_air", cd: 1, bot: "move" } },
  { id: "jetpack", ability: { behaviors: "jetpack force=350 time=2", key: "jump_air", cd: 8, bot: "move", fx: "trail color=255,160,60 size=4 life=0.5" } },
  { id: "wall_climb", ability: { behaviors: "wall_climb speed=200", key: "passive", cd: 0, bot: "move" } },
  { id: "speed", ability: { behaviors: "speed factor=1.4 time=4 who=self", key: "press", cd: 15, bot: "escape" } },
  { id: "invisible", ability: { behaviors: "invisible time=5 alpha=40 who=self", key: "press", cd: 25, bot: "escape" } },
  { id: "heal", ability: { behaviors: "heal hps=10 time=5 max=100 who=self", key: "press", cd: 20, bot: "heal", fx: "light color=80,255,120 size=120 life=0.5" } },
  { id: "aura", ability: { behaviors: "aura hps=5 radius=250 time=8 who=team", key: "press", cd: 30, bot: "heal", fx: "light color=80,255,120 size=150 life=0.5" } },
  { id: "shield", ability: { behaviors: "shield time=4 block=0.6", key: "press", cd: 20, bot: "fight", fx: "ring color=120,160,255 size=120" } },
  { id: "scream", ability: { behaviors: "scream radius=300 time=2 factor=0.3", key: "press", cd: 25, bot: "fight", fx: "shake who=near" } },
  { id: "freeze", ability: { behaviors: "freeze time=1.5", key: "press", cd: 15, bot: "fight" } },
  { id: "explode", ability: { behaviors: "explode radius=150 damage=80", key: "press", cd: 12, bot: "fight" } },
];

export const emptyAbility = (key: string): Ability => ({ behaviors: "", name: "", key, cd: 10, uses: 0, snd: "", fx: "", bot: "fight" });

/** Which key each ability really ends up on (classes.rs resolved_keys): a key holds one, the first; the
 *  rest are on the ability menu, and so is the one whose key opens it. `opens`: that key. */
export function resolveKeys(c: Class, menuKeys: string[]): { on: string[]; opens: string } {
  const held = new Map<string, number>();
  const on = c.abilities.map((a, i) => {
    if (!a.behaviors.trim()) return "";
    if (a.key === "passive" || a.key === "menu" || !menuKeys.length) return a.key;
    if (held.has(a.key)) return "menu";
    held.set(a.key, i);
    return a.key;
  });
  if (!menuKeys.length || !on.includes("menu")) return { on, opens: "" };
  const opens = c.menu_key || menuKeys.find((k) => !held.has(k)) || menuKeys[0];
  if (held.has(opens)) on[held.get(opens)!] = "menu";
  return { on, opens };
}

/** The first of the game's keys no other ability of the class has; with them all taken, the ability menu
 *  (where the game has one). */
export function freeKey(c: Class, i: number, keys: string[]): string {
  const taken = c.abilities.filter((a, j) => j !== i && a.behaviors.trim()).map((a) => a.key);
  // (E is left for opening the menu, where there is one)
  return ["flashlight", "nightvision", "spray", ...(keys.includes("menu") ? [] : ["use_hold"])].find((k) => keys.includes(k) && !taken.includes(k)) ?? (keys.includes("menu") ? "menu" : "flashlight");
}

/** The preset as slot `i`'s ability. */
export function presetFor(id: string, name: string, c: Class, i: number, keys: string[]): Ability {
  const p = ABILITIES.find((x) => x.id === id)!.ability;
  return { ...emptyAbility(""), name, ...p, key: p.key === "press" ? freeKey(c, i, keys) : p.key };
}

type Stats = Pick<Class, "health" | "armor" | "helmet" | "speed" | "gravity" | "jump" | "knockback">;
export const BUILDS: { id: string; stats: Stats }[] = [
  { id: "normal", stats: { health: 100, armor: 0, helmet: 0, speed: 1, gravity: 1, jump: 1, knockback: 1 } },
  { id: "fast", stats: { health: 90, armor: 0, helmet: 0, speed: 1.15, gravity: 0.9, jump: 1.2, knockback: 1 } },
  { id: "tough", stats: { health: 200, armor: 100, helmet: 1, speed: 0.85, gravity: 1, jump: 1, knockback: 0.4 } },
  { id: "jumper", stats: { health: 85, armor: 0, helmet: 0, speed: 1, gravity: 0.7, jump: 1.5, knockback: 1 } },
];
export const buildOf = (c: Class) => BUILDS.find((b) => Object.entries(b.stats).every(([k, v]) => c[k as keyof Stats] === v))?.id ?? "";
