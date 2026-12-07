// The written effects and behaviors as the plugins read them (ls_fx.inc lsfx_parse,
// ls_abilities.inc lsab_parse): the same defaults, ranges and slots, so the test range plays what
// the game would play.

import { entries } from "../weapons/weaponsApi";

export type Fx = { kind: string; rgb: [number, number, number]; size: number; life: number; count: number; bright: number; sprite: string; decal: string; who: "target" | "self" | "near" };

/** size and life (seconds) each kind starts with */
const FX_DEFAULTS: Record<string, [number, number]> = {
  light: [150, 0.2], smoke: [10, 1], beam: [10, 0.2], tracer: [10, 0.2], trail: [6, 0.5], explosion: [20, 1], ring: [200, 0.4], streak: [20, 0.5], blood: [10, 0.5], sprite: [10, 0.5], shake: [8, 1], fade: [100, 0.5],
};
const KINDS = new Set("light smoke sparks tracer beam trail decal blood explosion ring streak sprite firework implosion tar teleport lava shake fade".split(" "));
const BURSTS = new Set(["smoke", "sparks", "firework", "implosion", "tar", "teleport", "lava"]);
const clamp = (v: number, lo: number, hi: number) => Math.max(lo, Math.min(hi, v));

export function rgbOf(v: string): [number, number, number] {
  const hex = /^#([0-9a-f]{6})/i.exec(v);
  if (hex) return [0, 2, 4].map((i) => parseInt(hex[1].slice(i, i + 2), 16)) as [number, number, number];
  const p = v.split(",").map((x) => clamp(Math.trunc(Number(x)) || 0, 0, 255));
  return [p[0] ?? 0, p[1] ?? 0, p[2] ?? 0];
}

export function parseFx(text: string | undefined, max = 4): Fx[] {
  return entries(text)
    .map((e) => ({ ...e, word: e.word === "dlight" || e.word === "dynamic_light" || e.word === "flash" ? "light" : e.word }))
    .filter((e) => KINDS.has(e.word))
    .slice(0, max)
    .map(({ word, kv }) => {
      const [size, life] = FX_DEFAULTS[word] ?? [10, 0.5];
      const f: Fx = { kind: word, rgb: word === "fade" ? [255, 255, 255] : [255, 200, 120], size, life, count: 1, bright: 200, sprite: "", decal: "", who: "target" };
      for (const [k, v] of kv) {
        const n = Number(v) || 0;
        if (k === "color" || k === "colour") f.rgb = rgbOf(v);
        else if (k === "size") f.size = clamp(Math.trunc(n), 1, 4096);
        else if (k === "life") f.life = clamp(Math.round(n * 10), 1, 250) / 10;
        else if (k === "count") f.count = clamp(Math.trunc(n), 1, 10);
        else if (k === "bright") f.bright = clamp(Math.trunc(n), 0, 255);
        else if (k === "sprite") f.sprite = /^sprites\/.+\.spr$/i.test(v) && !v.includes("..") ? v : "";
        else if (k === "decal") f.decal = v;
        else if (k === "who") f.who = v === "self" ? "self" : v === "near" ? "near" : "target";
      }
      if (word === "light") f.size = clamp(f.size, 10, 2550);
      else if (word === "ring") f.size = clamp(f.size, 8, 4096);
      else if (word === "shake") f.size = clamp(f.size, 1, 15);
      else f.size = clamp(f.size, 1, 255);
      return f;
    });
}

/** The messages an effect costs (ls_fx_shot: 6 a shot; ls_fx_second: 60 a second). */
export const fxCost = (f: Fx) => (f.kind === "firework" ? 2 : 1) * (BURSTS.has(f.kind) ? f.count : 1);

/** A behavior in the plugin's own slots (LSAB_A, _B, _C, _FLAG, _WORD, _COLOR). */
export type Ab = { kind: string; a: number; b: number; c: number; flag: boolean; word: string; rgb: [number, number, number] };

const AB_DEFAULTS: Record<string, [number, number, number, boolean?]> = {
  teleport: [0, 0, 0], release: [0, 0, 0], detonate: [0, 0, 0], mode: [0, 0, 0],
  knockback: [400, 150, 0], boost: [500, 250, 0], pull: [600, 0, 0, true], grapple: [800, 4, 0], freeze: [1.5, 0, 0], slow: [2, 0.5, 0], burn: [6, 3, 0], poison: [6, 3, 0], heal: [10, 0, 100], lifesteal: [0.3, 0, 0],
  mine: [120, 1, 0], homing: [4, 60, 0], gravity: [0.4, 5, 0], shield: [2, 0.6, 0], creature: [0, 1, 0], zoom: [1, 0, 0], charge: [1.5, 3, 0], steal_ammo: [5, 0, 0], mark: [6, 0, 0], damage: [20, 0, 0], explode: [150, 60, 0],
  spawn: [0, 4, 30], dash: [700, 120, 0], jetpack: [380, 1.5, 0], speed: [10, 1.4, 0, true], invisible: [10, 20, 0, true], power: [15, 4, 0, true], armor: [25, 0, 100, true], ammo: [1, 0, 0, true], double_jump: [1, 268, 0, true],
  wall_climb: [200, 0, 0, true], aura: [5, 0, 200], scream: [300, 0.3, 2],
};
/** What a behavior does with a number left empty (none: it isn't a number). */
export function behaviorDefault(kind: string, key: string): number | null {
  const [was] = parseBehaviors(kind), [now] = parseBehaviors(`${kind} ${key}=4321`);
  if (!was || !now) return null;
  for (const k of ["a", "b", "c"] as const) if (now[k] === 4321) return was[k];
  return null;
}

const A_TIME = new Set(["freeze", "slow", "shield", "mark", "charge", "speed", "invisible", "power"]);

export function parseBehaviors(text: string | undefined, max = 4): Ab[] {
  return entries(text)
    .map((e) => ({ ...e, word: e.word === "stealammo" || e.word === "steal" ? "steal_ammo" : e.word === "reveal" ? "mark" : e.word }))
    .filter((e) => AB_DEFAULTS[e.word])
    .slice(0, max)
    .map(({ word: kind, kv }) => {
      const [a, b, c, flag] = AB_DEFAULTS[kind];
      const ab: Ab = { kind, a, b, c, flag: !!flag, word: "", rgb: [255, 60, 60] };
      for (const [k, v] of kv) {
        const n = clamp(Number(v) || 0, -5000, 5000);
        if (k === "telefrag" || k === "deflect") {
          ab.flag = n !== 0;
          if (k === "deflect") ab.c = n ? 1 : 0;
        } else if (k === "who") ab.flag = v === (kind === "aura" ? "enemy" : "self");
        else if (k === "jumps") ab.a = n;
        else if (k === "radius" && kind === "aura") ab.c = n;
        else if (k === "to" || k === "type" || k === "proj") ab.word = v.toLowerCase();
        else if (k === "color") ab.rgb = rgbOf(v);
        else if (["force", "speed", "dps", "hps", "radius", "strength", "value", "amount", "level", "part"].includes(k)) ab.a = n;
        else if (k === "time") {
          if (A_TIME.has(kind)) ab.a = n;
          else if (kind === "double_jump" || kind === "scream") ab.c = n;
          else ab.b = n;
        } else if (["alpha", "up", "factor", "arm", "cone", "block", "mult", "count", "damage"].includes(k)) ab.b = n;
        else if (k === "max" || k === "spread") ab.c = n;
      }
      return ab;
    });
}
