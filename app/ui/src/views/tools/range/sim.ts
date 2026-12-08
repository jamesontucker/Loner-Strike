// The test range's game: what gm_customweapons and gm_classes would do, worked out step by step
// (no drawing; stage.ts draws it). A shooter at the origin, a target player down range (and a few
// more when the weapon reaches others), a floor and a wall. Units and speeds are the game's; x is
// down range, z is up. Shots, spread, damage and projectile physics come from the studio's own
// code (weapons/shots.ts, projPath.ts, weaponsApi.ts). The same seed and inputs play the same.
//
// What can't be shown honestly in here isn't drawn: it's said in a note.

import { AREAS, shotAngles, shotsAPull, STANCE, type Stance } from "../weapons/shots";
import { sprayClimb } from "../weapons/sprayClimb";
import { bounceOff, DT, flyStep, GRAVITY, num } from "../weapons/projPath";
import { damageAt, HIT_MULT, isItem, more, type Weapon } from "../weapons/weaponsApi";
import { fxCost, parseBehaviors, parseFx, type Ab, type Fx } from "./rules";

export type V3 = [number, number, number];
export const add = (a: V3, b: V3, k = 1): V3 => [a[0] + b[0] * k, a[1] + b[1] * k, a[2] + b[2] * k];
export const sub = (a: V3, b: V3): V3 => [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
export const len = (a: V3) => Math.hypot(a[0], a[1], a[2]);
const unit = (a: V3): V3 => {
  const l = len(a) || 1;
  return [a[0] / l, a[1] / l, a[2] / l];
};
const dot = (a: V3, b: V3) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
/** a standing player's eyes and middle above the feet */
export const EYE = 53;
/** crouched: eyes and middle; how high "in the air" is held for the picture */
export const DUCK_EYE = 30;
export const DUCK_MID = 18;
export const AIR = 40;
export const MID = 36;
const JUMP = 268.33;
const RUN = 250;
/** with the walk key */
const WALK = 130;

export type Shell = { rgb: [number, number, number]; until: number };
export type Actor = {
  id: number;
  role: "me" | "target" | "extra" | "stock";
  pos: V3;
  vel: V3;
  home: V3;
  /** degrees: 0 looks down range, 180 back at the shooter */
  yaw: number;
  hp: number;
  max: number;
  team: "mine" | "theirs";
  ground: boolean;
  gravity: number;
  /** running on its own (units a second along x) */
  run: number;
  shell: Shell | null;
  /** slowed: a pale glow, under any other look (ls_abilities.inc lsab_glow) */
  chill: { from: number; until: number } | null;
  alpha: number;
  alphaUntil: number;
  frozen: number;
  flinch: number;
  shot: number;
  diedAt: number;
  backAt: number;
  /** a slowed player, running back and forth so it's seen: slow till, at this much speed, all done at */
  pace: { from: number; slow: number; by: number; until: number; dir: number } | null;
  dots: { kind: "burn" | "poison" | "heal"; rate: number; until: number }[];
  /** what's being done to it, said over its head (a class's range) */
  tag: { key: string; vars: Record<string, string | number>; from: number; until: number } | null;
};
export type Proj = {
  id: number;
  w: Weapon;
  pos: V3;
  prev: V3;
  vel: V3;
  born: number;
  bounced: number;
  pierced: number;
  depth: number;
  stopped: boolean;
  stuckTo: number;
  stuckOfs: V3;
  mine: number;
  mineAt: number;
  homing: number;
  split: boolean;
  back: boolean;
  orbit: number;
  skip: number;
  mul: number;
  trail: Fx[];
  glow: boolean;
  gone: boolean;
};

export type Event =
  | { t: "fx"; fx: Fx; at: V3; to: V3; normal: V3; proj?: number; target: number; gun?: boolean }
  | { t: "tracer"; at: V3; to: V3; gun?: boolean }
  | { t: "decal"; at: V3; normal: V3; scorch?: boolean }
  | { t: "boom"; at: V3 }
  | { t: "blast"; at: V3; r: number }
  | { t: "hit"; at: V3; n: number; part: string; actor: number; kill: boolean }
  | { t: "heal"; at: V3; n: number }
  | { t: "view"; move: "shoot" | "reload" | "draw" }
  | { t: "sound"; file: string }
  | { t: "rope"; at: V3 }
  | { t: "muzzle" }
  /** a word over where it happened (a bounce, where it sticks) */
  | { t: "said"; at: V3; key: string; n?: number }
  | { t: "note"; key: string; vars?: Record<string, string | number>; behavior?: string };

/** "press" holds the trigger till "release"; "tap" lets it go right away (an automatic still fires a short
 *  spray). "fire": the same as a tap. */
export type Act = "fire" | "press" | "release" | "tap" | "alt" | "reload" | "reloadkey" | "held" | "timer" | "draw" | "pickup" | "shot" | "use" | "race" | "jump" | `ability${number}` | `trigger_${string}`;
export type Aim = "target" | "head" | "floor" | "wall";
/** what the target player does: "auto" is what shows the weapon best (autoDoes says what that is) */
export const TARGETS = ["auto", "still", "walk", "strafe", "jump", "crouch", "into"] as const;
export type Target = (typeof TARGETS)[number];
/** set up for show: other players to reach, someone starting hurt so healing is seen, the dead getting up */
export type Staged = "others" | "hurt" | "revive";
/** a crouched player's height, of a standing one's */
const LOW = 0.65;
export type ClassKit = { speed: number; jump: number; gravity: number; knockback: number; health: number; armor?: number; helmet?: boolean; abilities: { behaviors: string; fx: string; key: string; cd: number; snd: string }[]; triggers: Record<string, string> };
export type Setup = { w: Weapon | null; all: Weapon[]; dist: number; stance: Stance; aim: Aim; seed: number; cls?: ClassKit; /** the class by itself, with no stock player beside it */ alone?: boolean; target?: Target; /** false: not set up */ staged?: Partial<Record<Staged, boolean>> };

/** What "auto" has the target do. */
export function autoDoes(s: Setup): "still" | "mine" | "slow" | "near" {
  const acts = [...Object.entries(s.w?.more ?? {}).filter(([k]) => k.startsWith("on_")).map(([, v]) => v), ...(s.cls ? [...s.cls.abilities.map((a) => a.behaviors), ...Object.values(s.cls.triggers)] : [])].flatMap((l) => parseBehaviors(l));
  if (s.cls) return acts.length ? "near" : "still";
  if (s.w && (num(s.w, "proj_mine", 0) > 0 || acts.some((b) => b.kind === "mine"))) return "mine";
  return acts.some((b) => b.kind === "slow" || b.kind === "scream") ? "slow" : "still";
}

const STEP = 0.01;
const MAX_PROJ = 24;

export class RangeSim {
  t = 0;
  actors: Actor[] = [];
  projs: Proj[] = [];
  out: Event[] = [];
  wall: number;
  zoom = 0;
  /** the shooter's aim (view kick included), degrees up */
  kick = 0;
  /** rounds in the clip and spare, and till when it reloads (from when) */
  ammo = 0;
  spare = 0;
  reloading = 0;
  reloadFrom = 0;
  /** armor left: the class's own, the stock player has none */
  armor = 0;
  private nextShot = 0;
  /** the trigger is held down */
  private trig = false;
  private chargeFor = 0;
  /** how far along the wait for the next shot is (0 to 1), null: it can fire. (Not between an
   *  automatic's rounds.) */
  get waitNow(): number | null {
    const t = this.t, w = this.w;
    if (!w || this.item) return null;
    if (this.reloading > t) return (t - this.reloadFrom) / (this.reloading - this.reloadFrom);
    if (this.charge > 0) return Math.min(1, (t - this.charge) / this.chargeFor);
    if (w.rate >= 0.25 && this.nextShot > t) return 1 - (this.nextShot - t) / w.rate;
    return null;
  }
  shots = 0;
  bullets = 0;
  landed = 0;
  dealt = 0;
  killedIn: number | null = null;
  /** how often each ability was spent (its cooldown is the buttons' business) */
  used: number[] = [];
  aura: { until: number; r: number; hps: number; enemy: boolean } | null = null;
  shield: { until: number; block: number } | null = null;
  power: { until: number; mult: number } | null = null;
  item: { pos: V3; taken: number } | null = null;
  charge = 0;
  carrying = 0;
  private firstHit = -1;
  private queue: { at: number; seq: number; shot: boolean; keep: boolean; run: () => void }[] = [];
  private qn = 0;
  private inputs: { at: number; act: Act }[] = [];
  private seed: number;
  private from: number;
  /** mulberry32: the same seed, the same shots */
  private rnd = () => {
    this.seed = (this.seed + 0x6d2b79f5) >>> 0;
    let t = Math.imul(this.seed ^ (this.seed >>> 15), 1 | this.seed);
    t = (t + Math.imul(t ^ (t >>> 7), 61 | t)) ^ t;
    return ((t ^ (t >>> 14)) >>> 0) / 4294967296;
  };
  private spent = 0;
  private shotFx = 0;
  private lines = 0;
  private secFx: [number, number] = [0, 0];
  private nextId = 1;
  private acc = 0;
  private projAcc = 0;
  private dotNext = 0;
  private hook: { to: V3; speed: number; until: number; draw: number } | null = null;
  private jet: { force: number; until: number } | null = null;
  private dj: { left: number; max: number; up: number; until: number } | null = null;
  private speedUp: { until: number; by: number } | null = null;
  private fx: Record<string, Fx[]> = {};
  private w: Weapon | null;
  private noted = new Map<string, number>();

  constructor(public setup: Setup) {
    this.w = setup.w;
    this.seed = this.from = setup.seed >>> 0;
    this.wall = setup.dist + (setup.cls ? 260 : 170);
    this.place();
    this.ammo = setup.w?.clip ?? 0;
    this.spare = setup.w?.reserve ?? 0;
    this.armor = setup.cls?.armor ?? 0;
  }

  /** the spread now, in degrees (the game's: the cone, wider on the move and in the air) */
  spreadNow() {
    const w = this.w;
    return !w || w.spread === "laser" ? 0 : w.spread_deg * STANCE[this.setup.stance];
  }
  /** how fast its holder walks (the weapon's own, else the gun's it's built on) */
  get walk() {
    return this.w && this.w.speed > 0 ? this.w.speed : 221;
  }

  // ---- the people ------------------------------------------------------------------------------

  private actor(role: Actor["role"], pos: V3, yaw: number, team: Actor["team"], hp = 100, max = 100): Actor {
    const a: Actor = { id: this.nextId++, role, pos: [...pos], vel: [0, 0, 0], home: pos, yaw, hp, max, team, ground: true, gravity: 1, run: 0, shell: null, chill: null, alpha: 1, alphaUntil: 0, frozen: 0, flinch: -9, shot: -9, diedAt: -1, backAt: 0, pace: null, dots: [], tag: null };
    this.actors.push(a);
    return a;
  }

  private place() {
    const { w, dist, cls } = this.setup;
    if (cls) {
      const a = this.actor("me", [0, 0, 0], 0, "mine", cls.health, cls.health);
      a.gravity = cls.gravity;
      // (one that makes it faster is seen against a normal player)
      if (!this.setup.alone || this.anyBehavior((b) => b.kind === "speed" && b.flag)) this.actor("stock", [0, 70, 0], 0, "mine");
      this.actor("target", [dist, 0, 0], 180, "theirs");
      const friendly = this.anyBehavior((b) => b.kind === "aura" && !b.flag && b.a > 0);
      if (this.staged("hurt") && !this.setup.alone && (this.anyBehavior((b) => ["heal", "lifesteal", "armor"].includes(b.kind)) || friendly)) a.hp = Math.round(cls.health * 0.4);
      if (friendly && this.staged("others")) this.actor("extra", this.setup.alone ? [0, 44, 0] : [60, -60, 0], 0, "mine", 40);
      return;
    }
    if (!w) return;
    // an item: its player walks up to it (hurt, when it heals)
    if (isItem(w)) {
      const heals = this.anyBehavior((b) => ["heal", "armor", "lifesteal"].includes(b.kind));
      this.actor("me", [-110, 0, 0], 0, "mine", heals && this.staged("hurt") ? 40 : 100);
      this.actor("target", [dist, 0, 0], 180, "theirs");
      this.item = { pos: [0, 0, 0], taken: -1 };
      return;
    }
    const self = this.anyBehavior((b) => b.kind === "lifesteal" || b.kind === "heal");
    this.actor("me", [0, 0, 0], 0, "mine", self && this.staged("hurt") ? 40 : 100);
    const heal = num(w, "beam_heal", 0) >= 1;
    this.actor("target", [dist, 0, 0], 180, heal ? "mine" : "theirs", heal && this.staged("hurt") ? 40 : 100);
    if (!this.staged("others")) return;
    const chain = num(w, "chain", 0), reach = Math.min(num(w, "chain_range", 300) * 0.55, 130);
    if (chain > 0) {
      const spots: V3[] = [[dist + 45, reach, 0], [dist + 25, -reach, 0], [dist + 95, reach * 1.7, 0]];
      for (const s of spots.slice(0, Math.min(chain, 3))) this.actor("extra", s, 180, "theirs");
    } else if (this.blastOf(w) > 60 || num(w, "cone_area", 0) > 0 || num(w, "proj_split_count", 0) > 0 || more(w, "proj_split")) this.actor("extra", [dist + 30, Math.min(90, Math.max(60, this.blastOf(w) * 0.5)), 0], 180, "theirs");
    else if (num(w, "proj_pierce", 0) > 0) this.actor("extra", [dist + 80, 0, 0], 180, "theirs");
  }

  get me() {
    return this.actors.find((a) => a.role === "me")!;
  }
  get target() {
    return this.actors.find((a) => a.role === "target")!;
  }
  byId = (id: number) => this.actors.find((a) => a.id === id);

  /** The farthest blast or burst this weapon makes (0: none). */
  blastOf(w: Weapon): number {
    let r = w.effect === "explode" ? Math.max(32, w.effect_radius) : 0;
    for (const [k, v] of Object.entries(w.more ?? {})) if (k.startsWith("on_")) for (const b of parseBehaviors(v)) r = Math.max(r, b.kind === "explode" ? b.a : b.kind === "damage" ? b.b : 0);
    return r;
  }
  private staged(k: Staged) {
    return this.setup.staged?.[k] !== false;
  }
  private get does(): Target {
    return this.setup.target ?? "auto";
  }
  /** crouched */
  low(a: Actor) {
    return a.role === "target" && this.does === "crouch";
  }
  private mid(a: Actor) {
    return this.low(a) ? DUCK_MID : MID;
  }
  /** the target keeps moving by itself */
  get strolls() {
    return !this.item && !!this.target && this.target.hp > 0 && (["walk", "strafe", "jump"].includes(this.does) || (this.does === "into" && this.projs.some((p) => p.stopped && !p.stuckTo && !p.gone)));
  }
  private stroll = { dir: 1, hop: 0, slow: 0, by: 1 };
  /** where the target was when the first thing was pressed, for a replay */
  private start: { pos: V3; vel: V3; ground: boolean; stroll: RangeSim["stroll"] } | null = null;
  /** how the target means to move now (units a second), null: it doesn't */
  private wish(a: Actor): [number, number] | null {
    if (a.role !== "target" || a.hp <= 0 || !this.strolls) return null;
    const s = this.stroll, k = s.slow > this.t ? s.by : 1, me = this.me.pos;
    if (this.does === "strafe") {
      if (a.pos[1] > a.home[1] + 110) s.dir = -1;
      else if (a.pos[1] < a.home[1] - 110) s.dir = 1;
      a.yaw = s.dir > 0 ? 90 : -90;
      return [0, s.dir * RUN * k];
    }
    if (this.does === "walk") {
      // (up to you, and back)
      const near = me[0] + 40;
      if (a.pos[0] <= near + 4) s.dir = -1;
      else if (a.pos[0] >= a.home[0] - 4) s.dir = 1;
      a.yaw = s.dir > 0 ? 180 : 0;
      return a.home[0] - near < 8 ? null : [-s.dir * WALK * k, 0];
    }
    if (this.does === "into") {
      const p = this.projs.filter((p) => p.stopped && !p.stuckTo && !p.gone).sort((x, y) => len(sub(x.pos, a.pos)) - len(sub(y.pos, a.pos)))[0];
      const d = [p.pos[0] - a.pos[0], p.pos[1] - a.pos[1]], l = Math.hypot(d[0], d[1]);
      if (l < 6) return [0, 0];
      a.yaw = (Math.atan2(d[1], d[0]) * 180) / Math.PI;
      return [(d[0] / l) * WALK * k, (d[1] / l) * WALK * k];
    }
    if (this.t >= s.hop) {
      s.hop = this.t + 1.1;
      this.hop(a, JUMP);
    }
    return null;
  }
  private anyBehavior(f: (b: Ab) => boolean) {
    const lists = this.setup.cls ? [...this.setup.cls.abilities.map((a) => a.behaviors), ...Object.entries(this.setup.cls.triggers).filter(([k]) => k.startsWith("on_")).map(([, v]) => v)] : Object.entries(this.setup.w?.more ?? {}).filter(([k]) => k.startsWith("on_")).map(([, v]) => v);
    return lists.some((l) => parseBehaviors(l).some(f));
  }

  // ---- time ------------------------------------------------------------------------------------

  act(a: Act) {
    if (a === "release" || a === "tap") {
      if (!this.trig) return;
      this.inputs.push({ at: this.t, act: a });
      return this.perform(a);
    }
    // a replay starts from the last time nothing was going on
    if (!this.busy && !this.projs.length && !this.carrying && this.actors.every((x) => x.hp === x.max || x.role !== "target")) {
      this.inputs = [];
      this.from = this.seed;
      const a = this.target;
      this.start = this.strolls ? { pos: [...a.pos], vel: [...a.vel], ground: a.ground, stroll: { ...this.stroll, hop: this.stroll.hop - this.t } } : null;
      this.shots = this.bullets = this.landed = this.dealt = 0;
      this.killedIn = null;
    }
    this.inputs.push({ at: this.t, act: a });
    // (a class's: the camera gets there first)
    if (!this.setup.cls) return this.perform(a);
    const q = this.qn;
    const go = () => {
      // (what was still to come of the one before isn't any more; what was pressed since is)
      if (this.setup.alone) this.queue = this.queue.filter((x) => x.keep || x.seq > q);
      this.perform(a);
    };
    if (this.lead > 0) this.later(this.lead, go);
    else go();
  }
  /** who what's playing has to do with (by itself, a class has nobody else there) */
  friend = false;
  versus = false;
  /** seconds before what was pressed happens (a class's) */
  lead = 0;
  /** what was pressed and the luck it had, for a replay */
  recorded() {
    const t0 = this.inputs[0]?.at ?? 0;
    return { seed: this.from, start: this.start, list: this.inputs.map((i) => ({ at: i.at - t0, act: i.act })) };
  }
  /** a replay's inputs, at their times */
  play(list: { at: number; act: Act }[], start: ReturnType<RangeSim["recorded"]>["start"] = null) {
    if (start) {
      Object.assign(this.target, { pos: [...start.pos], vel: [...start.vel], ground: start.ground });
      this.stroll = { ...start.stroll };
    }
    for (const i of list) this.later(i.at, () => this.act(i.act), false, true);
  }
  private later(dt: number, run: () => void, shot = false, keep = false) {
    this.queue.push({ at: this.t + dt, seq: this.qn++, shot, keep, run });
    this.queue.sort((a, b) => a.at - b.at || a.seq - b.seq);
  }

  advance(dt: number) {
    this.acc += dt;
    while (this.acc >= STEP) {
      this.acc -= STEP;
      this.step();
    }
  }

  /** Something is still happening (the picture must keep moving). */
  get busy() {
    const t = this.t;
    return (
      this.queue.length > 0 ||
      this.nextShot > t ||
      this.projs.some((p) => !p.gone && (!p.stopped || num(p.w, "proj_fuse", 0) > 0 || (p.mine > 0 && this.target.hp > 0) || more(p.w, "proj_split_on") === "timer")) ||
      this.actors.some((a) => (!(a.role === "target" && this.strolls) && (!a.ground || Math.abs(a.vel[0]) + Math.abs(a.vel[1]) > 1 || a.run !== 0)) || !!a.pace || a.dots.some((d) => d.until > t) || (a.shell && a.shell.until > t) || (a.chill && a.chill.until > t) || a.frozen > t || (a.diedAt >= 0 && t - a.diedAt < 3.1) || t - a.flinch < 0.5 || (a.alpha < 1 && a.alphaUntil > t) || (a.tag && a.tag.until > t)) ||
      !!this.hook || !!this.jet || this.reloading > t || (!!this.aura && this.aura.until > t) || (!!this.shield && this.shield.until > t) || this.kick > 0.05 || (!!this.item && this.item.taken >= 0 && t - this.item.taken < 1.5)
    );
  }

  private step() {
    this.t += STEP;
    const t = this.t;
    while (this.queue.length && this.queue[0].at <= t) this.queue.shift()!.run();
    // the view's kick settles (about 10 degrees a second, the visualizer's own number)
    this.kick = Math.max(0, this.kick - 10 * STEP * (this.holding ? 0 : 1));
    this.projAcc += STEP;
    if (this.projAcc >= DT - 1e-9) {
      this.projAcc = 0;
      for (const p of this.projs) if (!p.gone) this.projThink(p);
      this.projs = this.projs.filter((p) => !p.gone);
    }
    if (t >= this.dotNext) {
      this.dotNext = t + 0.5;
      this.tick();
    }
    for (const a of this.actors) this.move(a);
    if (this.item && this.item.taken < 0 && this.me.pos[0] > this.item.pos[0] - 30 && this.me.run) this.grab();
  }
  private holding = false;

  /** every half second: damage and healing over time, the aura (lsab_think) */
  private tick() {
    const t = this.t;
    for (const a of this.actors) {
      a.dots = a.dots.filter((d) => d.until > t);
      for (const d of a.dots) {
        if (a.hp <= 0) break;
        if (d.kind === "heal") this.heal(a, d.rate * 0.5, 100);
        else this.hurt(a, d.rate * 0.5, add(a.pos, [0, 0, 48]), "chest");
      }
    }
    if (this.aura && this.aura.until > t) {
      const o = this.me.pos;
      for (const a of this.actors) {
        if (a.hp <= 0 || a.role === "stock" || (a.team === "theirs") !== this.aura.enemy || len(sub(a.pos, o)) > this.aura.r) continue;
        if (this.aura.hps > 0) this.heal(a, this.aura.hps * 0.5, a.max);
        else if (a !== this.me) this.hurt(a, -this.aura.hps * 0.5, add(a.pos, [0, 0, 48]), "chest");
      }
    }
  }

  /** a player's own movement: pushes, falling, ground friction, walls */
  private move(a: Actor) {
    const t = this.t;
    if (a.shell && a.shell.until <= t) a.shell = null;
    if (a.chill && a.chill.until <= t) a.chill = null;
    if (a.tag && a.tag.until <= t) a.tag = null;
    if (a.alpha < 1 && a.alphaUntil <= t) a.alpha = 1;
    if (a.diedAt >= 0 && t >= a.backAt && this.staged("revive")) {
      a.hp = a.max;
      a.diedAt = -1;
      a.pos = [...a.home];
      a.vel = [0, 0, 0];
      a.dots = [];
      a.shell = a.chill = null;
      a.run = 0;
      a.pace = null;
    }
    const frozen = a.frozen > t;
    if (a === this.me) {
      if (this.hook) {
        const eye = add(a.pos, [0, 0, MID]);
        const d = sub(this.hook.to, eye);
        if (t >= this.hook.until || len(d) < 40) this.hook = null;
        else {
          a.vel = unit(d).map((x) => x * this.hook!.speed) as V3;
          a.ground = false;
          if (t >= this.hook.draw) {
            this.hook.draw = t + 0.2;
            this.out.push({ t: "rope", at: this.hook.to });
          }
        }
      }
      if (this.jet) {
        if (t >= this.jet.until) this.jet = null;
        else {
          // (lsab_think runs each server frame; a twentieth of the force each, up to the force)
          a.vel[2] = Math.min(Math.max(a.vel[2], 0) + this.jet.force * 0.05, this.jet.force);
          a.ground = false;
        }
      }
      if (this.speedUp && this.speedUp.until <= t) this.speedUp = null;
    }
    const wish = a.ground && !frozen && !a.pace ? this.wish(a) : null;
    if (a.run && !frozen && a.hp > 0) a.vel[0] = a.run * (a === this.me && this.speedUp ? this.speedUp.by : 1);
    if (!a.ground) a.vel[2] -= GRAVITY * a.gravity * STEP;
    else if (a.pace) this.pacing(a, frozen);
    else if (wish && !a.run) {
      // (its own steps; pushed faster than it can run, it slides like anyone)
      const top = Math.hypot(wish[0], wish[1]), sp = Math.hypot(a.vel[0], a.vel[1]);
      if (sp > top + 12) {
        const k = Math.max(0, sp - Math.max(sp, 75) * 4 * STEP) / sp;
        a.vel[0] *= k;
        a.vel[1] *= k;
      } else {
        const d = [wish[0] - a.vel[0], wish[1] - a.vel[1]], l = Math.hypot(d[0], d[1]), most = 10 * RUN * STEP, k = l > most ? most / l : 1;
        a.vel[0] += d[0] * k;
        a.vel[1] += d[1] * k;
      }
    }
    else if (!a.run) {
      const sp = Math.hypot(a.vel[0], a.vel[1]);
      if (sp > 0) {
        const k = Math.max(0, sp - Math.max(sp, 75) * 4 * STEP) / sp;
        a.vel[0] *= k;
        a.vel[1] *= k;
        if (sp < 5) a.vel[0] = a.vel[1] = 0;
      }
    }
    if (!a.vel[0] && !a.vel[1] && a.ground) return;
    a.pos = add(a.pos, a.vel, STEP);
    if (a.pos[2] <= 0 && a.vel[2] <= 0) {
      a.pos[2] = 0;
      a.vel[2] = 0;
      a.ground = true;
    } else if (a.pos[2] > 0) a.ground = false;
    if (a.pos[0] > this.wall - 16) {
      a.pos[0] = this.wall - 16;
      a.vel[0] = 0;
    }
    if (a.pos[0] < -300) a.vel[0] = Math.max(0, a.vel[0]);
  }

  /** slow: across the range at full speed for a moment, at the slowed speed, at full again, then home */
  private pacing(a: Actor, frozen: boolean) {
    const p = a.pace!;
    const back = a.team === "theirs" ? 180 : 0;
    if (this.t >= p.until || a.hp <= 0 || frozen) {
      a.pace = null;
      a.vel = [0, 0, 0];
      a.yaw = back;
      if (a.hp > 0 && !frozen) a.pos = [...a.home];
      return;
    }
    if (a.pos[1] > a.home[1] + 80) p.dir = -1;
    else if (a.pos[1] < a.home[1] - 80) p.dir = 1;
    a.yaw = p.dir > 0 ? 90 : -90;
    a.vel[0] = 0;
    a.vel[1] = p.dir * RUN * (this.t >= p.from && this.t < p.slow ? p.by : 1);
  }
  /** lsab_slow: seconds, times the speed */
  private slow(a: Actor, time: number, by: number) {
    time = Math.max(0.1, Math.min(30, time));
    by = Math.max(0.05, Math.min(1, by));
    if (a === this.me || a.frozen > this.t) return;
    if (a.role === "target" && this.does !== "auto") {
      this.stroll.slow = this.t + time;
      this.stroll.by = by;
      a.chill = { from: this.t, until: this.t + time };
      return;
    }
    // (shown for 4 seconds at most)
    // (a class's enemy runs first, so it's seen to slow down)
    const from = this.t + (this.setup.cls && !a.pace ? 0.35 : 0), slow = from + Math.min(time, 4);
    a.pace = { from, slow, by, until: slow + 1, dir: a.pace?.dir ?? 1 };
    if (by < 0.99) a.chill = { from, until: slow };
    this.tag(a, "slow", time, { pct: Math.round(by * 100) }, from);
  }

  /** said over its head for as long as it lasts (4 seconds at most) */
  private tag(a: Actor | undefined, key: string, secs: number, vars: Record<string, string | number> = {}, from = this.t) {
    if (a && this.setup.cls) a.tag = { key, vars, from, until: from + Math.max(1.2, Math.min(secs, 4)) };
  }
  private hop(a: Actor, up: number) {
    a.vel[2] = up;
    a.ground = false;
  }

  // ---- what was pressed --------------------------------------------------------------------------

  private note(key: string, vars?: Record<string, string | number>, behavior?: string) {
    // the same thing said once a second at most (a trigger each tenth of a second, a shotgun's pellets)
    const id = key + JSON.stringify(vars ?? {}) + (behavior ?? "");
    if ((this.noted.get(id) ?? -9) > this.t - 1) return;
    this.noted.set(id, this.t);
    this.out.push({ t: "note", key, vars, behavior });
  }

  private perform(act: Act) {
    const w = this.w;
    if (act.startsWith("ability")) return this.ability(Number(act.slice(7)) - 1);
    if (act.startsWith("trigger_")) return this.classTrigger(act.slice(8));
    if (act === "race") return this.race();
    if (act === "jump") return this.bothJump();
    if (act === "shot") return this.getShot();
    if (!w) return;
    if (act === "release" || act === "tap") {
      this.trig = false;
      // (an automatic stops at once; a burst and a charge go on)
      if (act === "release" && w.fire_mode === "auto" && !this.charge) {
        this.queue = this.queue.filter((q) => !q.shot);
        this.holding = false;
        this.dry();
      }
      return;
    }
    this.holding = false;
    this.trig = act === "press";
    if (act === "press") act = "fire";
    if (act === "pickup") {
      if (!this.item) return;
      if (this.item.taken >= 0) {
        this.item.taken = -1;
        this.me.pos = [...this.me.home];
      }
      this.me.run = 160;
      return;
    }
    if (act === "use") return this.useItem();
    if (act === "draw" || act === "reload") {
      if (act === "draw") this.out.push({ t: "view", move: act });
      if (act === "reload") this.reload(true);
      return;
    }
    // back to the firing line
    const me = this.me;
    if (act === "fire" && len(sub(me.pos, me.home)) > 8 && !this.hook) {
      me.pos = [...me.home];
      me.vel = [0, 0, 0];
      me.ground = true;
    }
    if (act === "fire") return this.pull();
    if (act === "timer") {
      this.trigger(w, "timer", 0, null, add(me.pos, [0, 0, MID]), [0, 0, 1]);
      return;
    }
    const { at, hit } = this.aimEnd();
    const dir = unit(sub(at, this.eye()));
    this.newShot();
    if (act === "held") {
      // the trigger is held: it runs each tenth of a second
      for (let i = 0; i < 10; i++) this.later(i * 0.1, () => this.trigger(w, "held", hit, null, at, dir));
      return;
    }
    const trg = act === "alt" ? "secondary" : "reload";
    const list = parseBehaviors(more(w, `on_${trg}`));
    if (!list.length) {
      if (act === "alt" && more(w, "proj_remote") === "1") return void this.detonate(w);
      if (act === "alt" && w.zoom > 0) return this.doZoom(w.zoom);
      return;
    }
    if (!this.trigger(w, trg, hit, null, at, dir) && act === "alt" && more(w, "proj_remote") === "1") this.detonate(w);
  }

  private doZoom(level: number) {
    this.zoom = this.zoom >= level ? 0 : this.zoom + 1;
  }

  eye(): V3 {
    const s = this.setup.w && !this.item ? this.setup.stance : "still";
    return add(this.me.pos, [0, 0, s === "ducking" ? DUCK_EYE : s === "air" ? EYE + AIR : EYE]);
  }

  /** the clip filled again: at once when it's out, or asked for */
  private reload(asked: boolean) {
    const w = this.w!;
    if (this.reloading > this.t) return;
    if (asked && this.ammo >= w.clip) this.note("full", { n: w.clip });
    this.queue = this.queue.filter((q) => !q.shot);
    this.holding = false;
    this.reloadFrom = this.t;
    this.reloading = this.t + Math.max(0.1, w.reload);
    this.out.push({ t: "view", move: "reload" });
    for (const s of w.snd_reload.split(/\s+/).filter(Boolean).slice(0, 1)) this.out.push({ t: "sound", file: s });
    if (w.reload >= 0.5) this.note("reloading", { secs: w.reload });
    this.spent = 0;
    this.later(this.reloading - this.t, () => {
      let take = Math.min(w.clip - this.ammo, this.spare);
      if (take <= 0 && this.ammo <= 0) {
        // (out of spare rounds too: the range hands out more)
        this.note("refilled");
        this.spare = w.reserve;
        this.ammo = take = w.clip;
      } else {
        this.ammo += take;
        this.spare -= take;
      }
    });
  }

  /** where the shooter aims from the eye, before spread (the aim of a player who means to hit) */
  aimAt(): V3 {
    const { w, aim, dist } = this.setup;
    const tg = this.target;
    const chest: V3 = [tg.pos[0], tg.pos[1], tg.pos[2] + (aim === "head" ? 66 : 50) * (this.low(tg) ? LOW : 1)];
    if (aim === "head") return chest;
    if (aim === "wall") return [this.wall, 45, 70];
    if (aim === "floor") return [dist * 0.55, 0, 0];
    if (!w) return chest;
    const p = w.projectile !== "none";
    if (p && (num(w, "proj_mine", 0) > 0 || parseBehaviors(more(w, "on_stick")).some((b) => b.kind === "mine"))) return [Math.max(dist - 120, dist * 0.5), 30, 0];
    if (p && more(w, "role") === "movement") return [dist * 0.5, 50, 0];
    if (p && num(w, "proj_bounces", 0) > 0) return [dist * 0.55, 0, 0];
    // (off to one side, so a homing shot is seen to turn)
    if (p && num(w, "proj_homing", 0) > 0) return [dist, Math.tan((14 * Math.PI) / 180) * dist, 50];
    return chest;
  }
  /** the aim as a direction, with the arc a projectile needs to get there */
  aimDir(): V3 {
    const w = this.setup.w, from = this.eye(), to = this.aimAt();
    const d = sub(to, from);
    if (!w || w.projectile === "none" || !(w.proj_gravity > 0)) return unit(d);
    const flat = Math.hypot(d[0], d[1]), v = Math.max(100, w.proj_speed), g = GRAVITY * w.proj_gravity;
    const root = v ** 4 - g * (g * flat * flat + 2 * d[2] * v * v);
    const up = root >= 0 ? Math.atan((v * v - Math.sqrt(root)) / (g * flat)) : Math.PI / 4;
    return [(Math.cos(up) * d[0]) / flat, (Math.cos(up) * d[1]) / flat, Math.sin(up)];
  }
  private turned(yaw: number, pitch: number): V3 {
    // aim_dir: the aim, its kick, then right and up by the angles' tangents
    let f = this.aimDir();
    if (this.kick > 0) {
      const p = Math.asin(Math.max(-1, Math.min(1, f[2]))) + (this.kick * Math.PI) / 180, h = Math.hypot(f[0], f[1]) || 1;
      f = [(f[0] / h) * Math.cos(p), (f[1] / h) * Math.cos(p), Math.sin(p)];
    }
    const h = Math.hypot(f[0], f[1]) || 1;
    const right: V3 = [f[1] / h, -f[0] / h, 0];
    const up: V3 = [right[1] * f[2] - right[2] * f[1], right[2] * f[0] - right[0] * f[2], right[0] * f[1] - right[1] * f[0]];
    const ty = Math.tan((yaw * Math.PI) / 180), tp = Math.tan((pitch * Math.PI) / 180);
    return unit(add(add(f, right, ty), up, tp));
  }

  // ---- firing ------------------------------------------------------------------------------------

  private pull() {
    const w = this.w!;
    const use = Math.max(0, Math.round(num(w, "ammo_use", 1)));
    if (this.reloading > this.t) return;
    if (use > 0 && this.ammo < use) return this.reload(false);
    // (a click sooner than the weapon's pace waits for it)
    if (this.t < this.nextShot - 1e-6) {
      if (!this.queue.some((q) => q.shot)) this.later(this.nextShot - this.t, () => this.pull(), true);
      return;
    }
    this.queue = this.queue.filter((q) => !q.shot);
    if (this.spent === 0) this.firstHit = -1;
    const ch = parseBehaviors(more(w, "on_primary")).find((b) => b.kind === "charge");
    const wait = ch ? Math.max(0.1, ch.a) : 0;
    if (ch) {
      this.charge = this.t;
      this.chargeFor = wait;
      this.note("charging", { secs: ch.a, mult: ch.b });
    }
    const climb = sprayClimb(w, 15).climb;
    let n = shotsAPull(w), i = 0;
    this.holding = true;
    const one = () => {
      this.charge = 0;
      if (use > 0 && this.ammo < use) return this.reload(false);
      this.ammo -= use;
      this.nextShot = this.t + Math.max(0.03, w.rate);
      // a dead target: two more rounds go by, then the trigger's let go
      if (!this.trig && this.target.hp <= 0 && w.fire_mode === "auto") n = Math.min(n, i + 2);
      this.kick = climb[Math.min(i, climb.length - 1)] ?? 0;
      this.fire(w, ch ? ch.b : 1);
      i++;
      if (i < n || (this.trig && w.fire_mode === "auto")) this.later(Math.max(0.03, w.rate), one, true);
      else {
        this.holding = false;
        this.dry();
      }
    };
    if (wait) this.later(wait, one, true);
    else one();
  }

  /** the clip is empty: the game reloads by itself */
  private dry() {
    const use = Math.max(0, Math.round(num(this.w!, "ammo_use", 1)));
    if (use > 0 && this.ammo < use && this.reloading <= this.t) this.later(0.35, () => this.reload(false));
  }

  private fxFor(w: Weapon, e: string): Fx[] {
    const k = `${w.name}|${e}`;
    return (this.fx[k] ??= parseFx(more(w, `fx_${e}`)));
  }
  /** one event's effects, within the caps (ls_fx_shot 6, ls_fx_second 60) */
  /** a new shot, or a projectile going off (lsfx_shot) */
  private newShot() {
    this.shotFx = this.lines = 0;
  }
  /** `line`: the effects show where a shot went; the first beam, trail or tracer has room of its own
   *  (lsfx_play_line: 9 a shot), and a chain weapon keeps half its second for them */
  private playFx(list: Fx[], at: V3, to: V3, normal: V3, o: { proj?: number; target?: number; line?: boolean; gun?: boolean } = {}) {
    let first = !!o.line;
    const keep = this.w && num(this.w, "chain", 0) > 0 ? 30 : 0;
    for (const fx of list) {
      const c = fxCost(fx);
      const isLine = first && /^(beam|trail|tracer)$/.test(fx.kind);
      if (isLine) first = false;
      const line = isLine && this.lines + c <= 9;
      if (this.t - this.secFx[0] >= 1) this.secFx = [this.t, 0];
      if ((!line && this.shotFx + c > 6) || this.secFx[1] + c > (line ? 60 : 60 - keep)) {
        this.note("fxCap");
        continue;
      }
      if (line) this.lines += c;
      else this.shotFx += c;
      this.secFx[1] += c;
      this.out.push({ t: "fx", fx, at, to, normal, proj: o.proj, target: o.target ?? 0, gun: o.gun });
    }
  }

  private fire(w: Weapon, mul = 1) {
    if (this.power && this.power.until > this.t) mul *= this.power.mult;
    this.shots++;
    this.spent++;
    const me = this.me;
    me.shot = this.t;
    this.out.push({ t: "view", move: "shoot" }, { t: "muzzle" });
    const snd = w.snd_fire.split(/\s+/).filter(Boolean);
    this.out.push({ t: "sound", file: snd.length ? snd[Math.floor(this.rnd() * snd.length)] : "" });
    const src = this.eye(), aim = this.turned(0, 0), muzzle = add(src, aim, 20);
    this.newShot();
    this.playFx(this.fxFor(w, "fire"), muzzle, muzzle, aim);
    const cone = num(w, "cone_area", 0);
    if (cone > 0) {
      const reach = num(w, "cone_range", 300);
      this.playFx(this.fxFor(w, "trail"), src, add(src, aim, reach), aim, { line: true, gun: true });
      const c = Math.cos((cone * Math.PI) / 180);
      for (const a of this.actors) {
        if (a === me || a.hp <= 0) continue;
        const o = add(a.pos, [0, 0, MID]), d = sub(o, src), l = len(d);
        if (l > reach || dot(d, aim) / l < c) continue;
        const dn = unit(d), dmg = w.damage * (1 - (0.5 * l) / reach) * mul;
        this.hurt(a, dmg, o, "chest", w);
        this.playFx(this.fxFor(w, "hit"), o, o, dn, { target: a.id });
        this.hitEffect(w, a, o);
        this.trigger(w, "hit", a.id, null, o, dn, dmg);
      }
      this.trigger(w, "primary", 0, null, muzzle, aim);
      return;
    }
    for (const [yaw, pitch] of shotAngles(w, this.setup.stance, this.rnd)) {
      const dir = this.turned(yaw, pitch);
      if (w.projectile !== "none") this.launch(w, src, dir, 0, mul);
      else this.bullet(w, src, dir, mul);
    }
    this.trigger(w, "primary", 0, null, muzzle, aim);
  }

  /** the nearest of the floor, the wall and the players along a line */
  private trace(a: V3, b: V3, skip: number): { f: number; at: V3; n: V3; actor: Actor | null; part: string } | null {
    const d = sub(b, a);
    let best: { f: number; at: V3; n: V3; actor: Actor | null; part: string } | null = null;
    const take = (f: number, n: V3, actor: Actor | null, part: string) => {
      if (f >= 0 && f <= 1 && (!best || f < best.f - 1e-9)) best = { f, at: add(a, d, f), n, actor, part };
    };
    if (d[2] < 0) take(-a[2] / d[2], [0, 0, 1], null, "");
    if (d[0] > 0) take((this.wall - a[0]) / d[0], [-1, 0, 0], null, "");
    if (d[0] < 0) take((-320 - a[0]) / d[0], [1, 0, 0], null, "");
    for (const p of this.actors) {
      if (p.id === skip || p === this.me || p.hp <= 0 || p.role === "stock") continue;
      const tall = this.low(p) ? LOW : 1;
      for (const area of AREAS) {
        const deep = area.part === "arm" ? 5 : Math.min(area.half, 8);
        const lo: V3 = [p.pos[0] - deep, p.pos[1] - area.half, p.pos[2] + area.y0 * tall], hi: V3 = [p.pos[0] + deep, p.pos[1] + area.half, p.pos[2] + area.y1 * tall];
        let t0 = 0, t1 = 1, axis = 0;
        for (let k = 0; k < 3 && t0 <= t1; k++) {
          if (Math.abs(d[k]) < 1e-9) {
            if (a[k] < lo[k] || a[k] > hi[k]) t0 = 2;
            continue;
          }
          let u = (lo[k] - a[k]) / d[k], v = (hi[k] - a[k]) / d[k];
          if (u > v) [u, v] = [v, u];
          if (u > t0) {
            t0 = u;
            axis = k;
          }
          t1 = Math.min(t1, v);
        }
        if (t0 <= t1) {
          const n: V3 = [0, 0, 0];
          n[axis] = -Math.sign(d[axis]) || -1;
          take(t0, n, p, area.part);
        }
      }
    }
    return best;
  }

  private bullet(w: Weapon, src: V3, dir: V3, mul: number) {
    let from = src, d = dir, left = w.range, gone = 0, ricos = 0;
    this.bullets++;
    for (let leg = 0; leg < 8 && left > 1; leg++) {
      const end = add(from, d, Math.min(left, 8192));
      const tr = this.trace(from, end, 0);
      const at = tr ? tr.at : end;
      const l = len(sub(at, from));
      gone += l;
      left -= l;
      const dmg = damageAt(w, gone) * mul;
      const trail = this.fxFor(w, "trail");
      if (trail.length) this.playFx(trail, from, at, d, { line: true, gun: leg === 0 });
      else if (w.effect === "tracer" || (w.effect === "none" && w.pellets === 1 && this.rnd() < 1 / 3)) this.out.push({ t: "tracer", at: from, to: at, gun: leg === 0 });
      if (!tr) return;
      if (tr.actor) {
        const a = tr.actor;
        if (num(w, "beam_heal", 0) >= 1) {
          this.landed++;
          this.heal(a, dmg, 100);
          this.playFx(this.fxFor(w, "hit"), at, at, tr.n, { target: a.id });
          this.trigger(w, "hit", a.id, null, at, d);
          return;
        }
        const dd = dmg * HIT_MULT(w)[tr.part as keyof ReturnType<typeof HIT_MULT>];
        this.landed++;
        this.hurt(a, dd, at, tr.part, w);
        this.playFx(this.fxFor(w, "hit"), at, at, tr.n, { target: a.id });
        this.hitEffect(w, a, at);
        this.trigger(w, "hit", a.id, null, at, d, dd);
        if (num(w, "chain", 0) > 0) this.chain(w, a, dd);
        return;
      }
      this.out.push({ t: "decal", at, normal: tr.n });
      this.playFx(this.fxFor(w, "world"), at, at, tr.n);
      this.hitEffect(w, null, at);
      const dn = dot(d, tr.n), graze = 90 - (Math.acos(Math.max(-1, Math.min(1, -dn))) * 180) / Math.PI;
      if (ricos < num(w, "ricochet", 0) && graze <= num(w, "ricochet_angle", 30)) {
        ricos++;
        d = add(d, tr.n, -2 * dn);
        from = add(at, tr.n);
        mul *= 0.8;
        this.playFx(this.fxFor(w, "bounce"), at, at, tr.n);
        this.trigger(w, "bounce", 0, null, at, tr.n);
        continue;
      }
      // (a bullet that goes through walls: the range's wall is too thick)
      if (num(w, "penetrate", 0) > 0) this.note("thickWall", { n: num(w, "penetrate", 0) });
      return;
    }
  }

  private chain(w: Weapon, first: Actor, dmg: number) {
    const done = new Set([first.id]);
    let last = first;
    for (let n = 0; n < num(w, "chain", 0); n++) {
      const lo = add(last.pos, [0, 0, MID]);
      const next = this.actors.filter((a) => a.team === "theirs" && a.hp > 0 && !done.has(a.id)).map((a) => ({ a, d: len(sub(add(a.pos, [0, 0, MID]), lo)) })).filter((x) => x.d < num(w, "chain_range", 300)).sort((a, b) => a.d - b.d)[0];
      if (!next) return;
      done.add(next.a.id);
      dmg *= num(w, "chain_keep", 0.7);
      const o = add(next.a.pos, [0, 0, MID]), dn = unit(sub(o, lo));
      const dd = dmg;
      const trail = this.fxFor(w, "trail");
      this.playFx(trail.length ? trail : parseFx("beam color=120,170,255 size=25"), lo, o, dn, { line: true });
      this.hurt(next.a, dd, o, "chest", w);
      this.playFx(this.fxFor(w, "hit"), o, o, dn, { target: next.a.id });
      this.trigger(w, "hit", next.a.id, null, o, dn, dd);
      last = next.a;
    }
  }

  /** the one-word effect where a shot lands (hit_effect) */
  private hitEffect(w: Weapon, victim: Actor | null, at: V3) {
    if (w.effect === "explode") {
      this.out.push({ t: "boom", at: add(at, [0, 0, 20]) });
      this.area(w, at, Math.max(32, w.effect_radius), w.effect_damage > 0 ? w.effect_damage : w.damage);
    } else if (victim && victim.hp > 0 && w.effect === "fire") this.dot(victim, "burn", Math.max(w.effect_damage, 2) / 2.5, 2.5);
    else if (victim && victim.hp > 0 && w.effect === "freeze") this.freeze(victim, 2);
  }

  private area(w: Weapon | null, at: V3, r: number, most: number) {
    r = Math.max(16, r);
    this.out.push({ t: "blast", at, r });
    let n = 0;
    for (const a of this.actors) {
      if (a.hp <= 0 || a.role === "stock") continue;
      const o = add(a.pos, [0, 0, this.mid(a)]), d = most * (1 - len(sub(at, o)) / r);
      // (in the game a teammate only takes it with friendly fire on; you take a weapon's, not your class's)
      if (d <= 0 || (a === this.me ? !!this.setup.cls : a.team === "mine")) continue;
      this.hurt(a, d, o, "chest", w);
      n++;
    }
    return n;
  }

  private hurt(a: Actor, dmg: number, at: V3, part: string, w: Weapon | null = this.w) {
    if (a.hp <= 0 || dmg <= 0) return;
    a.hp = Math.max(0, a.hp - dmg);
    a.flinch = this.t;
    if (a !== this.me) this.dealt += dmg;
    if (this.firstHit < 0) this.firstHit = this.t;
    const kill = a.hp < 1;
    this.out.push({ t: "hit", at, n: dmg, part, actor: a.id, kill });
    if (!kill) return;
    a.hp = 0;
    a.diedAt = this.t;
    a.backAt = this.t + 3;
    a.frozen = 0;
    a.shell = a.chill = null;
    if (a.role === "target") this.killedIn = this.t - this.firstHit;
    if (a === this.me) return this.note("killedYourself");
    const o = add(a.pos, [0, 0, MID]);
    if (w) {
      this.newShot();
      this.playFx(this.fxFor(w, "kill"), o, o, [0, 0, 0], { target: a.id });
      if (part === "head") this.playFx(this.fxFor(w, "headshot"), o, o, [0, 0, 0], { target: a.id });
      this.trigger(w, "kill", a.id, null, o, [0, 0, 0]);
    }
    if (a.role === "target") {
      this.firstHit = -1;
      this.later(3, () => (this.spent = 0));
    }
  }
  private heal(a: Actor, n: number, most: number) {
    if (a.hp <= 0 || a.hp >= most) return false;
    const was = a.hp;
    a.hp = Math.min(most, a.hp + n);
    this.out.push({ t: "heal", at: add(a.pos, [0, 0, 60]), n: a.hp - was });
    return true;
  }
  private dot(a: Actor, kind: "burn" | "poison" | "heal", rate: number, time: number) {
    a.dots = [...a.dots.filter((d) => d.kind !== kind), { kind, rate, until: this.t + time }];
    if (kind !== "heal") a.shell = { rgb: kind === "burn" ? [255, 90, 0] : [60, 220, 40], until: this.t + time };
  }
  private freeze(a: Actor, time: number) {
    a.frozen = this.t + time;
    a.shell = { rgb: [0, 120, 255], until: this.t + time };
  }

  // ---- projectiles (launch, proj_think) --------------------------------------------------------

  private launch(w: Weapon, src: V3, dir: V3, depth: number, mul: number): Proj | null {
    const cap = num(w, "proj_max", 0);
    const same = this.projs.filter((p) => !p.gone && p.w.name === w.name);
    if (cap > 0 && same.length >= cap) same[0].gone = true;
    if (this.projs.filter((p) => !p.gone).length >= MAX_PROJ) {
      this.note("projCap", { n: MAX_PROJ });
      return null;
    }
    const pos = add(src, dir, depth ? 4 : 16);
    const trail = this.fxFor(w, "trail");
    const p: Proj = {
      id: this.nextId++, w, pos, prev: pos, vel: dir.map((x) => x * w.proj_speed) as V3, born: this.t, bounced: 0, pierced: 0, depth, stopped: false, stuckTo: 0, stuckOfs: [0, 0, 0], mine: num(w, "proj_mine", 0), mineAt: 0,
      homing: num(w, "proj_homing", 0), split: false, back: false, orbit: 0, skip: 0, mul, trail: trail.filter((f) => f.kind === "trail"), glow: !trail.length && (w.projectile === "plasma" || w.projectile === "rocket"), gone: false,
    };
    this.projs.push(p);
    if (trail.length) this.playFx(trail.filter((f) => f.kind !== "trail" && f.kind !== "beam" && f.kind !== "tracer"), pos, pos, [0, 0, 0], { proj: p.id });
    return p;
  }
  private splitOut(c: Weapon, at: V3, normal: V3, count: number, spread: number, depth: number) {
    if (depth > 3) return 0;
    const f = unit(len(normal) < 0.1 ? [0, 0, 1] : normal);
    const right = unit(Math.abs(f[2]) > 0.9 ? [1, 0, 0] : [f[1], -f[0], 0]);
    const up: V3 = [right[1] * f[2] - right[2] * f[1], right[2] * f[0] - right[0] * f[2], right[0] * f[1] - right[1] * f[0]];
    const r = Math.tan((Math.max(0, Math.min(179, spread)) * 0.5 * Math.PI) / 180);
    count = Math.max(1, Math.min(8, Math.trunc(count)));
    let made = 0;
    for (let k = 0; k < count; k++) {
      const a = ((360 * k) / count + (this.rnd() * 20 - 10)) * (Math.PI / 180);
      const d = unit(add(add(f, right, Math.cos(a) * r), up, Math.sin(a) * r));
      if (this.launch(c, add(at, normal, 4), d, depth, 1)) made++;
    }
    return made;
  }
  private splitNow(p: Proj, at: V3, n: V3) {
    const c = this.setup.all.find((x) => x.name === more(p.w, "proj_split") && x.name !== p.w.name);
    if (!c || p.split) return 0;
    p.split = true;
    const made = this.splitOut(c, at, n, num(p.w, "proj_split_count", 4), num(p.w, "proj_split_spread", 30), p.depth + 1);
    if (made) this.trigger(p.w, "split", 0, p, at, n);
    return made;
  }
  private impact(p: Proj, other: Actor | null, n: V3) {
    if (p.gone) return;
    const on = more(p.w, "proj_split_on") || "impact";
    this.newShot();
    this.playFx(this.fxFor(p.w, "impact"), p.pos, p.pos, n, { target: other?.id });
    if (p.w.effect === "explode" && p.pos[2] < 30) this.out.push({ t: "decal", at: [p.pos[0], p.pos[1], 0], normal: [0, 0, 1], scorch: true });
    this.hitEffect(p.w, other, p.pos);
    if (on === "impact" || on === "expire") this.splitNow(p, p.pos, n);
    this.trigger(p.w, "impact", other?.id ?? 0, p, p.pos, n);
    p.gone = true;
  }
  private detonate(w: Weapon) {
    const list = this.projs.filter((p) => !p.gone && (p.w.name === w.name || p.w.name === more(w, "proj_split")));
    if (!list.length) this.note("noProjectile");
    for (const p of list) this.impact(p, null, [0, 0, 1]);
    return list.length;
  }

  private projThink(p: Proj) {
    const w = p.w, age = this.t - p.born, up: V3 = [0, 0, 1];
    const fuse = num(w, "proj_fuse", 0), on = more(w, "proj_split_on") || "impact", sticky = more(w, "proj_sticky") || "none";
    p.prev = p.pos;
    if (fuse > 0 && age >= fuse) {
      this.trigger(w, "expire", 0, p, p.pos, up);
      return this.impact(p, null, up);
    }
    if (age >= num(w, "proj_life", 8)) {
      if (on === "expire") this.splitNow(p, p.pos, up);
      this.trigger(w, "expire", 0, p, p.pos, up);
      p.gone = true;
      return;
    }
    if (on === "timer" && age >= num(w, "proj_split_time", 1) && this.splitNow(p, p.pos, up)) {
      p.gone = true;
      return;
    }
    const armed = age >= num(w, "proj_arm", 0);
    if (p.stuckTo) {
      const a = this.byId(p.stuckTo);
      if (!a || a.hp <= 0) return this.impact(p, null, up);
      p.pos = add(a.pos, p.stuckOfs);
      return;
    }
    if (p.stopped && p.mine > 0) {
      if (this.t < p.mineAt || !armed) return;
      for (const a of this.actors) if (a.team === "theirs" && a.hp > 0 && len(sub(add(a.pos, [0, 0, MID]), p.pos)) <= p.mine) {
        a.run = 0;
        return this.impact(p, a, up);
      }
      // an enemy walks up to it, so the mine is seen to go off
      const a = this.target;
      if (this.does === "auto" && a.hp > 0 && a.ground && a.frozen <= this.t) {
        this.note("walksUp");
        const d = p.pos[0] - a.pos[0];
        a.run = Math.abs(d) < 4 ? 0 : Math.sign(d) * 110;
        a.yaw = d < 0 ? 180 : 0;
        if (Math.abs(d) < 4) {
          p.mine = Math.max(p.mine, 0);
          a.vel[1] = Math.sign(p.pos[1] - a.pos[1]) * 60;
        }
      }
      return;
    }
    if (p.stopped) return;
    const me = this.me, orbit = num(w, "proj_orbit", 0), ret = num(w, "proj_return", 0);
    const speed = len(p.vel);
    if (orbit > 0) {
      p.orbit += num(w, "proj_orbit_speed", 180) * DT * (Math.PI / 180);
      p.vel = sub(add(me.pos, [Math.cos(p.orbit) * orbit, Math.sin(p.orbit) * orbit, MID + 10]), p.pos).map((x) => x / DT) as V3;
      if (age > 6) {
        this.note("orbits", { secs: num(w, "proj_life", 8) });
        p.gone = true;
        return;
      }
    } else {
      if (ret > 0 && (age >= ret || p.back)) {
        p.back = true;
        const d = sub(this.eye(), p.pos), l = len(d);
        if (l < 40) {
          this.trigger(w, "return", me.id, p, p.pos, up);
          p.gone = true;
          return;
        }
        const sp = Math.max(speed, w.proj_speed);
        p.vel = d.map((x) => (x / l) * sp) as V3;
      } else if (p.homing > 0 && speed > 1) {
        const dir = unit(p.vel), cone = Math.cos((num(w, "proj_home_cone", 60) * 0.5 * Math.PI) / 180);
        const t = this.actors.filter((a) => a.team === "theirs" && a.hp > 0).map((a) => ({ a, d: unit(sub(add(a.pos, [0, 0, MID]), p.pos)) })).filter((x) => dot(x.d, dir) > cone).sort((x, y) => dot(y.d, dir) - dot(x.d, dir))[0];
        if (t) p.vel = unit(add(dir, sub(t.d, dir), Math.min(p.homing * DT, 1))).map((x) => x * speed) as V3;
      }
      flyStep(p.vel, 2, { grav: p.back ? 0 : w.proj_gravity * GRAVITY, drag: num(w, "proj_drag", 0), accel: num(w, "proj_accel", 0) });
    }
    const next = add(p.pos, p.vel, DT);
    let tr = this.trace(p.pos, next, p.skip);
    const fat = num(w, "proj_size", 0);
    if ((!tr || !tr.actor) && fat > 0)
      for (const a of this.actors) {
        if (a === me || a.role === "stock" || a.hp <= 0 || a.id === p.skip) continue;
        const o = add(a.pos, [0, 0, MID]);
        if (Math.abs(o[2] - next[2]) <= 36 + fat && Math.hypot(o[0] - next[0], o[1] - next[1]) <= 16 + fat) tr = { f: 0.5, at: next, n: unit(p.vel).map((x) => -x) as V3, actor: a, part: "chest" };
      }
    if (!tr) {
      p.pos = next;
      return;
    }
    if (tr.actor && armed) {
      const a = tr.actor, dir = unit(p.vel), d = w.damage * Math.max(0.1, p.mul);
      this.newShot();
      if (d > 0) {
        this.bullets++;
        this.landed++;
        this.hurt(a, d, tr.at, "chest", w);
        this.playFx(this.fxFor(w, "hit"), tr.at, tr.at, dir, { target: a.id });
        this.trigger(w, "proj_hit", a.id, p, tr.at, dir, d);
        this.trigger(w, "hit", a.id, p, tr.at, dir, d);
      }
      if (p.gone) return;
      if (p.pierced < num(w, "proj_pierce", 0)) {
        p.pierced++;
        p.skip = a.id;
        p.pos = next;
        this.trigger(w, "pierce", a.id, p, tr.at, tr.n);
        return;
      }
      p.pos = tr.at;
      if (sticky === "players" || sticky === "both") {
        p.stuckTo = a.id;
        p.stopped = true;
        p.stuckOfs = sub(tr.at, a.pos);
        this.out.push({ t: "said", at: tr.at, key: "sticks" });
        this.trigger(w, "stick", a.id, p, tr.at, tr.n);
        return;
      }
      return this.impact(p, a, tr.n);
    }
    // the world (or a player before it's armed)
    if (p.bounced < num(w, "proj_bounces", 0) && speed > 40) {
      bounceOff(p.vel, tr.n, num(w, "proj_elastic", 0.6), num(w, "proj_friction", 0.2));
      p.bounced++;
      p.pos = add(tr.at, tr.n, 2);
      this.out.push({ t: "said", at: add(tr.at, tr.n, 6), key: "bounce", n: p.bounced });
      this.newShot();
      this.playFx(this.fxFor(w, "bounce"), p.pos, p.pos, tr.n);
      if (on === "bounce") this.splitNow(p, p.pos, tr.n);
      this.trigger(w, "bounce", tr.actor?.id ?? 0, p, p.pos, tr.n);
      return;
    }
    if (sticky === "world" || sticky === "both" || more(w, "proj_remote") === "1" || (p.mine > 0 && !tr.actor) || (num(w, "proj_bounces", 0) > 0 && fuse > 0)) {
      p.pos = add(tr.at, tr.n);
      p.vel = [0, 0, 0];
      p.stopped = true;
      this.out.push({ t: "said", at: add(p.pos, [0, 0, 8]), key: p.mine > 0 ? "armed" : sticky === "none" ? "rests" : "sticks" });
      if (p.mine > 0 && !p.mineAt) p.mineAt = this.t + num(w, "proj_arm", 0);
      this.trigger(w, "stick", 0, p, p.pos, tr.n);
      return;
    }
    p.pos = tr.at;
    if (!tr.actor) {
      this.newShot();
      this.playFx(this.fxFor(w, "world"), tr.at, tr.at, tr.n);
      if (!this.fxFor(w, "impact").length && w.effect !== "explode") this.out.push({ t: "decal", at: tr.at, normal: tr.n });
    }
    this.impact(p, null, tr.n);
  }

  // ---- behaviors (run_behavior, run_ab) --------------------------------------------------------

  private aimEnd(): { at: V3; hit: number } {
    const from = this.eye(), dir = this.setup.cls ? unit(sub(add(this.target.pos, [0, 0, 50]), from)) : unit(sub(this.aimAt(), from));
    const tr = this.trace(from, add(from, dir, 4096), 0);
    return { at: tr?.at ?? add(from, dir, 4096), hit: tr?.actor?.id ?? 0 };
  }

  private trigger(w: Weapon, trg: string, target: number, p: Proj | null, pos: V3, n: V3, dmg = 0): number {
    let ran = 0;
    for (const b of parseBehaviors(more(w, `on_${trg}`))) ran += this.behave(w, trg, b, target, p, pos, n, dmg) ? 1 : 0;
    return ran;
  }

  /** One behavior. Returns whether it did something. What the range can't show is a note. */
  private behave(w: Weapon | null, trg: string, b: Ab, targetId: number, p: Proj | null, pos: V3, n: V3, dmg: number): boolean {
    const me = this.me, tg = this.byId(targetId);
    const cls = !!this.setup.cls;
    let who = b.flag ? me : tg;
    if (!who && cls && (b.kind === "heal" || b.kind === "armor")) who = me;
    const alive = !!who && who.hp > 0;
    const on = who === me ? "self" : "target";
    const push = (a: Actor, from: V3, force: number, up: number) => {
      const d = sub(add(a.pos, [0, 0, MID]), from), l = len(d);
      a.vel = add(a.vel, l < 1 ? [0, 0, 1] : unit(d), force);
      a.vel[2] += up;
      a.ground = a.pos[2] <= 0 && a.vel[2] <= 0;
    };
    // (for what can go either way, whose it is)
    const say = (vars: Record<string, string | number> = {}) => this.note(`did.${b.kind}`, ["speed", "power", "armor", "ammo", "heal", "invisible", "gravity"].includes(b.kind) && on === "target" && who !== me ? { ...vars, them: 1 } : vars, b.kind);
    switch (b.kind) {
      case "teleport": {
        let to = pos;
        if (!cls && b.word === "aim") to = this.aimEnd().at;
        else if (!cls && b.word !== "hit") {
          const e = p ?? [...this.projs].reverse().find((x) => !x.gone && x.w.name === w?.name);
          if (!e) {
            this.note("noProjectile");
            return false;
          }
          to = e.pos;
          e.gone = true;
        }
        const feet: V3 = [Math.min(to[0], this.wall - 17), to[1], Math.max(0, to[2] - MID)];
        const block = this.actors.find((a) => a !== me && a.role !== "stock" && a.hp > 0 && Math.abs(a.pos[0] - feet[0]) < 32 && Math.abs(a.pos[1] - feet[1]) < 32 && Math.abs(a.pos[2] - feet[2]) < 72);
        if (block && b.flag) {
          this.note("telefrag");
          this.hurt(block, 10000, add(block.pos, [0, 0, MID]), "chest", w);
        } else if (block) feet[0] = block.pos[0] - 33;
        const from = add(me.pos, [0, 0, MID]);
        me.pos = feet;
        me.vel = [0, 0, 0];
        me.ground = feet[2] <= 0;
        if (w) this.playFx(this.fxFor(w, "bounce"), from, add(feet, [0, 0, MID]), [0, 0, 0]);
        say();
        return true;
      }
      case "knockback":
        if (!tg || tg.hp <= 0) return false;
        push(tg, cls ? add(me.pos, [0, 0, MID]) : pos, b.a, b.b);
        this.tag(tg, "knockback", 1.5);
        say();
        return true;
      case "boost": {
        if (!cls && trg !== "primary" && trg !== "secondary" && len(sub(add(me.pos, [0, 0, MID]), pos)) > 200) {
          this.note("boostFar");
          return false;
        }
        push(me, cls ? me.pos : pos, b.a, b.b);
        say();
        return true;
      }
      case "pull": {
        const a = b.flag ? me : tg;
        if (!a || a.hp <= 0) return false;
        a.vel = unit(sub(b.flag ? pos : add(me.pos, [0, 0, MID]), add(a.pos, [0, 0, MID]))).map((x) => x * b.a) as V3;
        a.ground = a.pos[2] <= 0 && a.vel[2] <= 0;
        if (a !== me) this.tag(a, "pull", 1.5);
        say();
        return true;
      }
      case "grapple":
        this.hook = { to: pos, speed: Math.max(100, Math.min(2000, b.a)), until: this.t + Math.max(0.2, Math.min(30, b.b)), draw: 0 };
        me.pos = add(me.pos, [0, 0, 2]);
        me.ground = false;
        say();
        return true;
      case "release":
        this.hook = null;
        this.jet = null;
        if (w) for (const x of this.projs) if (x.w.name === w.name) x.gone = true;
        say();
        return true;
      case "freeze":
        if (!alive) return false;
        this.freeze(who!, b.a);
        this.tag(who!, "freeze", b.a);
        say({ secs: b.a });
        return true;
      case "slow":
        if (!alive) return false;
        say({ secs: b.a, pct: Math.round(Math.max(0.05, Math.min(1, b.b)) * 100) });
        if (who !== me) this.slow(who!, b.a, b.b);
        else if (cls) {
          this.speedUp = { until: this.t + b.a, by: Math.max(0.05, Math.min(1, b.b)) };
          if (b.b < 0.99) me.chill = { from: this.t, until: this.t + Math.min(b.a, 4) };
          this.race();
        }
        return true;
      case "burn":
      case "poison":
        if (!alive) return false;
        this.dot(who!, b.kind, b.a, b.b);
        this.tag(who!, b.kind, b.b);
        say({ dps: b.a, secs: b.b });
        return true;
      case "heal":
        if (!alive) return false;
        say({ n: b.a });
        this.tag(who!, "heal", b.b > 0 ? b.b : 1.5);
        if (b.b > 0) this.dot(who!, "heal", b.a, b.b);
        else return this.heal(who!, b.a, cls ? (b.c !== 100 ? b.c : Math.max(who!.max, 100)) : b.c > 0 ? b.c : 100);
        return true;
      case "lifesteal":
        if (dmg <= 0) return false;
        say({ pct: Math.round(b.a * 100) });
        return this.heal(me, dmg * Math.max(0, Math.min(2, b.a)), cls ? Math.max(me.max, 100) : 100);
      case "mine":
        if (!p) return false;
        p.mine = Math.max(16, Math.min(500, b.a));
        p.mineAt = this.t + Math.max(0, Math.min(10, b.b));
        p.vel = [0, 0, 0];
        p.stopped = true;
        say({ r: p.mine });
        return true;
      case "detonate":
        return !!w && this.detonate(w) > 0;
      case "homing": {
        const e = p ?? [...this.projs].reverse().find((x) => !x.gone && x.w.name === w?.name);
        if (!e) return false;
        e.homing = Math.max(0.1, Math.min(20, b.a));
        return true;
      }
      case "gravity":
        if (!alive) return false;
        if (on === "self" || cls) {
          const a = who!, was = a.gravity;
          a.gravity = Math.max(0.05, Math.min(4, b.a));
          this.later(b.b, () => (a.gravity = was));
          this.tag(a, "gravity", b.b, { pct: Math.round(b.a * 100) });
          if (a.ground && a === me) this.later(0.2, () => this.hop(a, JUMP * Math.sqrt(this.setup.cls?.jump ?? 1)));
        }
        say({ pct: Math.round(b.a * 100), secs: b.b });
        return true;
      case "shield":
        this.shield = { until: this.t + b.a, block: Math.max(0, Math.min(1, b.b)) };
        say({ pct: Math.round(b.b * 100), secs: b.a });
        this.tag(me, "shield", b.a, { pct: Math.round(b.b * 100) });
        // (the one who shoots, in the picture)
        if (cls && this.target.hp > 0) this.step2(this.target, 170);
        if (b.c > 0) this.note("deflects");
        // a shot from the front, so what it takes off is seen (the game draws nothing)
        this.later(Math.min(0.6, b.a * 0.5), () => {
          const left = 40 * (1 - (this.shield && this.shield.until > this.t ? this.shield.block : 0));
          const at = add(me.pos, [0, 0, 50]);
          this.out.push({ t: "tracer", at: add(this.target.pos, [-14, 0, 48]), to: at });
          this.note("shieldShot", { from: 40, left: Math.round(left) });
          if (left >= 0.5) this.hurt(me, left, at, "chest", null);
        });
        return true;
      case "creature":
        say({ type: b.word || "?", n: Math.max(1, Math.min(4, Math.round(b.b))) });
        return true;
      case "zoom":
        this.doZoom(Math.max(1, Math.min(2, Math.round(b.a))));
        return true;
      case "charge":
        return false;
      case "mode":
        say({ to: this.setup.all.find((x) => x.name === b.word)?.display || b.word });
        return true;
      case "steal_ammo":
        if (!alive || who === me) return false;
        this.tag(who!, "steal_ammo", 2, { n: Math.round(b.a) });
        say({ n: Math.round(b.a) });
        return true;
      case "mark":
        if (!alive) return false;
        who!.shell = { rgb: b.rgb, until: this.t + b.a };
        this.tag(who!, "mark", b.a);
        say({ secs: b.a });
        return true;
      case "damage":
        if (b.b > 0) return this.area(w, pos, b.b, b.a) > 0;
        if (!tg) return false;
        this.hurt(tg, b.a, add(tg.pos, [0, 0, 48]), "chest", w);
        return true;
      case "explode":
        if (cls) {
          // a trigger's goes off at the class itself: an enemy steps up, so what it does is seen
          if (trg !== "ability" && this.target.hp > 0 && len(sub(add(this.target.pos, [0, 0, MID]), pos)) > b.a * 0.6) this.step2(this.target, Math.min(b.a * 0.5, 160));
          this.playFx(parseFx(`explosion size=${Math.max(8, Math.min(60, Math.round(b.a / 7.5)))}`), pos, pos, n);
        } else if (w) {
          this.playFx(this.fxFor(w, "impact"), pos, pos, n);
          if (!this.fxFor(w, "impact").length) this.note("explodeNoFx");
        }
        return this.area(w, pos, b.a, b.b) > 0 || cls;
      case "spawn": {
        const c = this.setup.all.find((x) => x.name === b.word);
        if (!c) return false;
        return this.splitOut(c, pos, n, b.b, b.c, (p?.depth ?? 0) + 1) > 0;
      }
      case "dash":
        me.vel = [b.a, 0, Math.max(me.vel[2], 0) + b.b];
        me.ground = b.b <= 0 && me.ground;
        say({ n: b.a });
        return true;
      case "jetpack":
        this.jet = { force: Math.max(50, Math.min(1500, b.a)), until: this.t + Math.max(0.1, Math.min(10, b.b)) };
        this.tag(me, "jetpack", b.b);
        say({ secs: b.b });
        return true;
      case "speed":
        if (!alive) return false;
        say({ pct: Math.round(b.b * 100), secs: b.a });
        if (cls && on === "self") {
          this.speedUp = { until: this.t + b.a, by: Math.max(0.1, Math.min(3, b.b)) };
          if (b.b < 0.99) me.chill = { from: this.t, until: this.t + Math.min(b.a, 4) };
          this.race();
          this.tag(me, "speed", b.a, { pct: Math.round(b.b * 100) });
        }
        return true;
      case "invisible":
        if (!alive) return false;
        who!.alpha = Math.max(0, Math.min(255, b.b)) / 255;
        // (seen here for 4 seconds at most)
        who!.alphaUntil = this.t + Math.min(b.a, 4);
        this.tag(who!, "invisible", b.a, { pct: Math.round((b.b / 255) * 100) });
        say({ pct: Math.round((b.b / 255) * 100), secs: b.a });
        return true;
      case "power":
        if (!alive) return false;
        if (who === me) this.power = { until: this.t + b.a, mult: b.b };
        this.tag(who!, "power", b.a, { mult: b.b });
        // a hit, so it's seen what it comes to
        if (cls && who === me && this.target.hp > 0) {
          this.step2(this.target, 170);
          this.later(0.8, () => {
            const at = add(this.target.pos, [0, 0, 50]);
            this.out.push({ t: "tracer", at: add(me.pos, [14, 0, 50]), to: at });
            // (a 20 damage hit)
            this.hurt(this.target, 20 * Math.max(0, b.b), at, "chest", null);
          });
        }
        say({ mult: b.b, secs: b.a });
        return true;
      case "armor":
        if (!alive) return false;
        this.tag(who!, "armor", 2, { n: b.a });
        say({ n: b.a, max: b.c > 0 ? b.c : 100 });
        return true;
      case "ammo":
        if (!alive) return false;
        this.tag(who!, "ammo", 2);
        say({ n: b.a });
        return true;
      case "double_jump":
        this.dj = { left: Math.max(1, Math.min(5, Math.round(b.a))), max: Math.max(1, Math.min(5, Math.round(b.a))), up: Math.max(100, Math.min(1000, b.b)), until: 1e9 };
        say({ n: Math.round(b.a), up: Math.round(b.b) });
        if (b.c > 0) this.note("lasts", { secs: b.c }, b.kind);
        this.showJumps();
        return true;
      case "wall_climb":
        say({ n: b.a });
        if (b.b > 0) this.note("lasts", { secs: b.b }, b.kind);
        this.tag(me, "wall_climb", 1.5);
        this.showClimb(Math.max(50, Math.min(800, b.a)));
        return true;
      case "aura":
        // (shown for 5 seconds at most)
        this.aura = { until: this.t + Math.min(b.b > 0 ? b.b : 5, 5), r: Math.max(32, Math.min(1500, b.c)), hps: b.a, enemy: b.flag };
        if (b.flag && this.target.hp > 0 && !this.item) this.step2(this.target, Math.min(b.c * 0.6, 160));
        this.note(b.a >= 0 ? "did.aura" : "did.auraHurt", { n: Math.abs(b.a), r: b.c }, "aura");
        return true;
      case "scream": {
        let k = 0;
        if (cls) this.step2(this.target, Math.min(b.a * 0.6, 160));
        for (const a of this.actors) if (a.team === "theirs" && a.hp > 0 && len(sub(a.pos, me.pos)) <= b.a) {
          k++;
          if (b.b <= 0.05) {
            this.freeze(a, b.c);
            this.tag(a, "freeze", b.c);
          } else this.slow(a, b.c, b.b);
        }
        this.note(b.b <= 0.05 ? "did.screamFreeze" : "did.scream", { n: k, pct: Math.round(b.b * 100), secs: b.c, r: b.a }, "scream");
        return k > 0;
      }
    }
    return false;
  }

  // ---- items -----------------------------------------------------------------------------------

  private grab() {
    const w = this.w!;
    this.item!.taken = this.t;
    this.me.run = 0;
    if (more(w, "item_use") === "carry") {
      this.carrying++;
      this.out.push({ t: "sound", file: "items/gunpickup2.wav" });
      this.note("pocket", { name: w.display || w.name });
    } else this.doItem();
  }
  private useItem() {
    if (more(this.w!, "item_use") !== "carry") return;
    if (!this.carrying) return this.note("pickFirst");
    this.carrying--;
    this.doItem();
  }
  private doItem() {
    const w = this.w!, me = this.me, o = add(me.pos, [0, 0, MID]);
    this.newShot();
    const want = more(w, "item_use") === "carry" ? "use" : "pickup";
    const trg = parseBehaviors(more(w, `on_${want}`)).length ? want : want === "use" ? "pickup" : "use";
    const ran = this.trigger(w, trg, me.id, null, o, [0, 0, 1]);
    if (!ran) return this.note("itemNothing");
    this.playFx(this.fxFor(w, "fire"), o, o, [0, 0, 1], { target: me.id });
    this.out.push({ t: "sound", file: more(w, "snd_use") || "items/smallmedkit1.wav" });
  }

  // ---- a class (Class Studio) --------------------------------------------------------------------

  private home() {
    for (const a of this.actors) {
      if (a.role === "target" || a.hp <= 0) continue;
      a.pos = [...a.home];
      a.vel = [0, 0, 0];
      a.run = 0;
      a.ground = true;
    }
    this.hook = this.jet = null;
  }
  private step2(a: Actor, x: number) {
    if (this.does !== "auto") return;
    a.pos = [x, 0, 0];
  }
  /** the class and a stock player run the same stretch */
  private race() {
    const c = this.setup.cls!;
    this.home();
    const me = this.me, stock = this.actors.find((a) => a.role === "stock");
    const t0 = this.t, run = () => {
      const far = this.setup.dist - 60;
      let left = 2;
      const go = (a: Actor, sp: number, who: "me" | "stock") => {
        a.run = sp;
        const watch = () => {
          if (a.pos[0] >= far) {
            a.run = 0;
            a.vel = [0, 0, a.vel[2]];
            this.note(who === "me" ? "raceMe" : "raceStock", { secs: (this.t - t0).toFixed(2), m: Math.round(far * 0.0254) });
            if (--left === 0) this.later(1.2, () => this.home());
          } else if (this.t - t0 < 20) this.later(0.01, watch);
        };
        watch();
      };
      if (!stock) left = 1;
      go(me, RUN * c.speed, "me");
      if (stock) go(stock, RUN, "stock");
    };
    run();
  }
  private bothJump() {
    const c = this.setup.cls!;
    this.home();
    const me = this.me, stock = this.actors.find((a) => a.role === "stock");
    this.hop(me, JUMP * Math.sqrt(Math.max(0, c.jump)));
    if (stock) this.hop(stock, JUMP);
    this.note("jumpBoth", { mine: Math.round((45 * c.jump) / Math.max(c.gravity, 0.01)), stock: 45 });
  }
  /** the same three 30 damage hits (the last in the head) and a blast's push, for the class and the stock
   *  player: what its health, armor, helmet and knockback come to */
  private getShot() {
    const c = this.setup.cls!;
    this.home();
    const me = this.me, stock = this.actors.find((a) => a.role === "stock");
    me.hp = me.max;
    if (!stock) return;
    stock.hp = stock.max;
    this.armor = c.armor ?? 0;
    const hit = (a: Actor, dmg: number, part: string, at: number) => this.later(at, () => {
      if (a.hp <= 0) return;
      let d = dmg;
      // CBasePlayer::TakeDamage: half of it goes through kevlar (a helmet counts for the head), the
      // armor loses half of the rest
      if (a === me && this.armor > 0 && (part !== "head" || c.helmet)) {
        const through = d * 0.5, cost = Math.min(this.armor, (d - through) * 0.5);
        d = cost >= (d - through) * 0.5 ? through : d - cost * 2;
        this.armor = Math.max(0, this.armor - cost);
      }
      const spot = add(a.pos, [0, 0, part === "head" ? 66 : 50]);
      this.out.push({ t: "tracer", at: [a.pos[0] + 260, a.pos[1], 52], to: spot });
      this.hurt(a, d, spot, part, null);
    });
    for (const a of [me, stock]) {
      hit(a, 30, "chest", 0.1);
      hit(a, 30, "chest", 0.5);
      hit(a, 30, "head", 0.9);
      this.later(1.5, () => {
        if (a.hp <= 0) return;
        a.vel = [-260 * (a === me ? c.knockback : 1), 0, 160 * (a === me ? c.knockback : 1)];
        a.ground = a.vel[2] <= 0;
      });
    }
    this.later(2.4, () => this.note("gotShot", { mine: Math.ceil(me.hp), stock: Math.ceil(stock.hp) }));
    this.later(4, () => {
      this.home();
      for (const a of [me, stock]) a.hp = a.max;
      this.armor = c.armor ?? 0;
    });
  }
  /** a jump, then the extra ones at the top of each */
  private showJumps() {
    const me = this.me, dj = this.dj!;
    if (me.ground) this.hop(me, JUMP * Math.sqrt(Math.max(0, this.setup.cls?.jump ?? 1)));
    const again = () => {
      if (dj.left <= 0 || me.ground) return;
      if (me.vel[2] > 20) return this.later(0.02, again);
      dj.left--;
      this.hop(me, dj.up);
      this.note("extraJump", { n: dj.max - dj.left });
      this.later(0.05, again);
    };
    this.later(0.05, again);
  }
  /** at the wall: forward and jump held, for a second */
  private showClimb(speed: number) {
    const me = this.me;
    me.pos = [this.wall - 17, me.pos[1], 0];
    const until = this.t + Math.min(1.1, 170 / speed);
    const hold = () => {
      if (this.t >= until) return this.later(1.6, () => this.home());
      this.hop(me, speed);
      this.later(0.01, hold);
    };
    hold();
  }
  /** everyone as they were, before something is played: nobody hurt, slowed or dead from the last time
   *  (the class itself hurt, when it's about to heal) */
  private fresh(list: Ab[]) {
    if (!this.setup.alone) return;
    this.friend = list.some((b) => b.kind === "aura" && !b.flag && b.a > 0);
    this.versus = list.some((b) => b.kind === "speed" && b.flag);
    const hurt = this.staged("hurt") && (this.friend || list.some((b) => ["heal", "lifesteal"].includes(b.kind)));
    for (const a of this.actors) {
      a.hp = a === this.me ? (hurt ? Math.round(a.max * 0.4) : a.max) : a.role === "extra" ? 40 : a.max;
      a.pos = [...a.home];
      a.vel = [0, 0, 0];
      a.yaw = a.team === "theirs" ? 180 : 0;
      a.ground = true;
      a.gravity = a === this.me ? this.setup.cls!.gravity : 1;
      a.run = a.frozen = 0;
      a.alpha = 1;
      a.diedAt = -1;
      a.dots = [];
      a.pace = a.shell = a.chill = a.tag = null;
    }
    this.hook = this.jet = this.aura = this.shield = this.power = this.speedUp = null;
  }
  private ability(i: number) {
    const a = this.setup.cls!.abilities[i];
    if (!a) return;
    this.fresh(parseBehaviors(a.behaviors));
    // the enemy back where it stands
    const tg = this.target;
    if (tg.hp > 0) tg.pos = [...tg.home];
    const list = parseBehaviors(a.behaviors);
    const moves = list.some((b) => ["dash", "speed", "grapple", "pull", "boost", "jetpack", "teleport", "double_jump", "wall_climb", "gravity"].includes(b.kind));
    if (moves) this.home();
    // one that's aimed at somebody: the enemy near enough to see both
    if (tg.hp > 0 && list.some((b) => ["freeze", "slow", "burn", "poison", "mark", "knockback", "damage", "explode", "lifesteal", "steal_ammo", "pull", "gravity", "invisible", "speed"].includes(b.kind) && !b.flag)) this.step2(tg, 170);
    const { at, hit } = this.aimEnd();
    // (Not now: nothing to do, not spent)
    let ran = 0;
    this.newShot();
    for (const b of list) ran += this.behave(null, "ability", b, hit, null, at, [0, 0, 1], 0) ? 1 : 0;
    if (!ran) return this.note("nothingNow");
    // what players won't see any of, unless it's given an effect
    if (!parseFx(a.fx).length && list.every((b) => UNDRAWN.has(b.kind) && !(b.kind === "speed" && b.b < 0.99))) this.note("undrawn");
    const passive = a.key === "passive";
    this.used[i] = (this.used[i] ?? 0) + 1;
    const o = add(this.me.pos, [0, 0, MID]);
    if (a.snd && !passive) this.out.push({ t: "sound", file: a.snd });
    this.playFx(parseFx(a.fx), o, at, [0, 0, 1], { target: hit });
    if (moves) this.later(2.6, () => this.homeSoon());
  }
  private homeSoon() {
    if (this.me.ground && !this.me.run && !this.hook) this.home();
    else this.later(0.5, () => this.homeSoon());
  }
  private classTrigger(trg: string) {
    this.fresh(parseBehaviors(this.setup.cls!.triggers[`on_${trg}`]));
    // (at the class's own middle; whoever it hit, killed or was hurt by is the target)
    const hit = trg === "spawn" || trg === "timer" ? 0 : this.target.id;
    let ran = 0;
    this.newShot();
    const o = add(this.me.pos, [0, 0, MID]);
    for (const b of parseBehaviors(this.setup.cls!.triggers[`on_${trg}`])) ran += this.behave(null, trg, b, hit, null, o, [0, 0, 1], trg === "hit" ? 30 : 0) ? 1 : 0;
    this.playFx(parseFx(this.setup.cls!.triggers[`fx_${trg}`]), o, o, [0, 0, 1], { target: hit });
    if (!ran) this.note("nothingNow");
  }
}

/** How a class's range looks at what was pressed: from the side along the way it moves, at both people,
 *  from above at what's around it, or close; and everywhere anyone gets to, to have it all in the
 *  picture (found by playing it through once, unseen). */
export type Shot = { kind: "move" | "enemy" | "area" | "close"; points: V3[]; /** the class's own way */ path: V3[] };
/** powers the game draws nothing of (ls_abilities.inc): freezing, burning, poison, marking and slowing glow, going
 *  invisible fades, a grapple has its rope, a blast its explosion, and moving is seen */
const UNDRAWN = new Set(["speed", "heal", "aura", "power", "armor", "ammo", "steal_ammo", "lifesteal", "gravity", "damage"]);
const AREA = new Set(["aura", "scream"]), ENEMY = new Set(["freeze", "slow", "burn", "poison", "mark", "knockback", "damage", "explode", "lifesteal", "steal_ammo", "shield", "power"]), MOVES = new Set(["dash", "speed", "grapple", "pull", "boost", "jetpack", "teleport", "double_jump", "wall_climb", "gravity"]);
export function shotOf(setup: Setup, act: Act): Shot {
  const cls = setup.cls!;
  const list = parseBehaviors(act.startsWith("ability") ? cls.abilities[Number(act.slice(7)) - 1]?.behaviors : cls.triggers[`on_${act.slice(8)}`]);
  const has = (k: Set<string>) => list.some((b) => k.has(b.kind));
  const kind = act === "race" || act === "jump" || act === "shot" ? "move" : has(AREA) ? "area" : has(MOVES) ? "move" : has(ENEMY) ? "enemy" : "close";
  const s = new RangeSim(setup);
  s.act(act);
  const points: V3[] = [], path: V3[] = [];
  let was: V3 = [...s.me.pos];
  for (let t = 0; t < 4 && (t < 0.2 || s.busy); t += 0.05) {
    const me = s.me;
    // (put back where it started: it's over)
    if (t > 0.5 && len(sub(me.pos, was)) > 60 && len(sub(me.pos, me.home)) < 1) break;
    was = [...me.pos];
    path.push(add(me.pos, [0, 0, MID]));
    for (const a of s.actors) {
      const there = a === me || (a.role === "stock" ? s.versus || !setup.alone : a.role === "extra" ? s.friend || !setup.alone : !!a.tag || a.hp < a.max || a.pos[0] !== a.home[0]);
      if (there) points.push([...a.pos], add(a.pos, [0, 0, 78]));
    }
    s.advance(0.05);
    s.out.length = 0;
  }
  // an aura's or a scream's reach, as far as it helps
  if (kind === "area") for (const b of list.filter((x) => AREA.has(x.kind))) {
    const r = Math.min(260, b.kind === "aura" ? b.c : b.a);
    for (let i = 0; i < 12; i++) points.push([Math.cos((i / 6) * Math.PI) * r, Math.sin((i / 6) * Math.PI) * r, 0]);
  }
  return { kind, points, path };
}
