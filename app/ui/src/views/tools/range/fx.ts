// The test range's effects, drawn close to the game's: its own sprites where the app has them (the
// map editor's sprite route), plain shapes in their place otherwise. Everything comes from fixed
// pools: past a pool's size the oldest goes, so a weak computer never drowns in particles.

import * as THREE from "three";
import { spriteInfo, spriteUrl } from "../editor/contentApi";
import { raw } from "../assets/modelMesh";
import type { Fx } from "./rules";
import type { V3 } from "./sim";

// ---- sprites --------------------------------------------------------------------------------------

type Sheet = { frames: THREE.Texture[]; real: boolean };
const STOCK = { explosion: "sprites/zerogxplode.spr", smoke: "sprites/steam1.spr", blood: "sprites/blood.spr", spray: "sprites/bloodspray.spr", glow: "sprites/glow01.spr", beam: "sprites/laserbeam.spr", flash: "sprites/muzzleflash1.spr" };

function softDot() {
  const n = 64, data = new Uint8Array(n * n * 4);
  for (let y = 0; y < n; y++)
    for (let x = 0; x < n; x++) {
      const r = Math.hypot(x - n / 2 + 0.5, y - n / 2 + 0.5) / (n / 2);
      const a = Math.max(0, 1 - r) ** 1.6;
      data.set([255, 255, 255, Math.round(a * 255)], (y * n + x) * 4);
    }
  const t = new THREE.DataTexture(data, n, n);
  t.magFilter = t.minFilter = THREE.LinearFilter;
  t.needsUpdate = true;
  return t;
}

/** (a beam without its sprite yet: the same shader as with it) */
function whiteDot() {
  const t = new THREE.DataTexture(new Uint8Array([255, 255, 255, 255]), 1, 1);
  t.needsUpdate = true;
  return t;
}

class Sheets {
  private map = new Map<string, Sheet>();
  readonly dot = softDot();
  readonly white = whiteDot();
  private gone = false;
  /** how many have arrived */
  ready = 0;
  constructor(private changed: () => void) {}
  get(path: string): Sheet {
    const have = this.map.get(path);
    if (have) return have;
    const s: Sheet = { frames: [this.dot], real: false };
    this.map.set(path, s);
    if (path) void this.load(path, s);
    return s;
  }
  private async load(path: string, s: Sheet) {
    const folders = Object.values(STOCK).includes(path) ? ["valve", "cstrike"] : ["cstrike", "cstrike_downloads", "czero", "valve"];
    for (const folder of folders) {
      const info = await spriteInfo({ folder, path }).catch(() => null);
      if (this.gone) return;
      if (!info?.frames) continue;
      const loader = new THREE.TextureLoader();
      const list = await Promise.all(Array.from({ length: Math.min(info.frames, 24) }, (_, i) => loader.loadAsync(spriteUrl({ folder, path }, i)).catch(() => null)));
      const frames = list.filter((x): x is THREE.Texture => !!x);
      if (this.gone) return frames.forEach((t) => t.dispose());
      if (!frames.length) continue;
      s.frames = frames;
      s.real = true;
      this.ready++;
      this.changed();
      return;
    }
  }
  all() {
    return [this.dot, ...[...this.map.values()].flatMap((s) => (s.real ? s.frames : []))];
  }
  dispose() {
    this.gone = true;
    for (const s of this.map.values()) if (s.real) s.frames.forEach((t) => t.dispose());
    this.dot.dispose();
    this.white.dispose();
  }
}

// ---- the pools ------------------------------------------------------------------------------------

type Puff = { s: THREE.Sprite; born: number; life: number; sheet: Sheet; fps: number; size: number; grow: number; vel: V3; fade: boolean; on: boolean; ratio: number };
type Dot = { pos: V3; vel: V3; rgb: V3; born: number; life: number; grav: number; on: boolean };
type Beam = { m: THREE.Mesh<THREE.BufferGeometry, THREE.MeshBasicMaterial>; born: number; life: number; from: V3; to: V3; width: number; noise: number; seed: number; on: boolean; shoot: number };
type Trail = { m: THREE.Mesh<THREE.BufferGeometry, THREE.MeshBasicMaterial>; pts: { p: V3; t: number }[]; life: number; width: number; proj: number; on: boolean };
type Ring = { m: THREE.Mesh<THREE.BufferGeometry, THREE.MeshBasicMaterial>; born: number; life: number; r: number; on: boolean };
type Light = { l: THREE.PointLight; born: number; life: number; power: number; on: boolean };

const MAX_DOTS = 360, MAX_PUFFS = 48, MAX_BEAMS = 28, MAX_TRAILS = 14, MAX_RINGS = 6, MAX_LIGHTS = 3, MAX_DECALS = 40, TRAIL_PTS = 24;

export class FxLayer {
  /** GoldSrc axes (z up): the stage turns it */
  readonly group = new THREE.Group();
  private sheets: Sheets;
  private puffs: Puff[] = [];
  private dots: Dot[] = Array.from({ length: MAX_DOTS }, () => ({ pos: [0, 0, 0], vel: [0, 0, 0], rgb: [1, 1, 1], born: 0, life: 0, grav: 0, on: false }));
  private dotN = 0;
  private dotGeo = new THREE.BufferGeometry();
  private dotMat: THREE.PointsMaterial;
  private dotPts: THREE.Points;
  /** some are flying (or were last frame: they're put away once more) */
  private dotsOn = true;
  private beams: Beam[] = [];
  private trails: Trail[] = [];
  private rings: Ring[] = [];
  private lights: Light[] = [];
  private decals: THREE.Mesh[] = [];
  private decalN = 0;
  private quad = new THREE.PlaneGeometry(1, 1);
  /** 1, or less on a slow computer: the share of the particles asked for */
  quality = 1;
  t = 0;

  constructor(changed: () => void, private calm: boolean) {
    this.sheets = new Sheets(changed);
    this.dotGeo.setAttribute("position", new THREE.BufferAttribute(new Float32Array(MAX_DOTS * 3), 3).setUsage(THREE.DynamicDrawUsage));
    this.dotGeo.setAttribute("color", new THREE.BufferAttribute(new Float32Array(MAX_DOTS * 3), 3).setUsage(THREE.DynamicDrawUsage));
    this.dotMat = new THREE.PointsMaterial({ size: 2.2, vertexColors: true, transparent: true, depthWrite: false, map: this.sheets.dot, blending: THREE.AdditiveBlending });
    this.dotPts = new THREE.Points(this.dotGeo, this.dotMat);
    this.dotPts.frustumCulled = false;
    this.group.add(this.dotPts);
    for (let i = 0; i < MAX_LIGHTS; i++) {
      // (always in the scene at no power: adding one would recompile every material)
      const l = new THREE.PointLight(0xffffff, 0, 100, 0);
      this.group.add(l);
      this.lights.push({ l, born: 0, life: 0, power: 0, on: false });
    }
  }

  /** the sprites a weapon's effects will need, fetched before the first shot */
  want(kinds: Iterable<string>, files: string[]) {
    for (const k of kinds) {
      if (k === "explosion") this.sheets.get(STOCK.explosion);
      if (k === "smoke") this.sheets.get(STOCK.smoke);
      if (k === "blood") (this.sheets.get(STOCK.blood), this.sheets.get(STOCK.spray));
      if (k === "beam" || k === "trail" || k === "rope") this.sheets.get(STOCK.beam);
      if (k === "sprite") this.sheets.get(STOCK.glow);
      if (k === "muzzle") this.sheets.get(STOCK.flash);
    }
    files.forEach((f) => this.sheets.get(f));
  }
  get ready() {
    return this.sheets.ready;
  }
  /** one of everything a shot may draw, built, compiled and its pictures sent to the card; then hidden */
  warm(gl: THREE.WebGLRenderer, compile: () => void) {
    const far: V3 = [0, 0, -9000], t = this.t;
    for (const [list, n, make] of [
      [this.puffs, 4, () => this.puff("", far, { size: 1, life: 1 })],
      [this.beams, 6, () => this.beam(far, far, [1, 1, 1], 1, 1)],
      [this.trails, 2, () => this.trail(-1, { rgb: [1, 1, 1], width: 1, life: 1, alpha: 1 })],
      [this.rings, 1, () => this.ring(far, [1, 1, 1], 1, 1, 1)],
    ] as [{ on: boolean }[], number, () => void][])
      for (let i = list.length; i < n; i++) make();
    if (!this.decals.length) this.decal(far, [0, 0, 1], false);
    for (const x of this.sheets.all()) gl.initTexture(x);
    compile();
    this.clear();
    this.t = t;
  }
  sheet(path: string) {
    return this.sheets.get(path);
  }

  get busy() {
    return this.puffs.some((p) => p.on) || this.dots.some((d) => d.on) || this.beams.some((b) => b.on) || this.trails.some((x) => x.on) || this.rings.some((r) => r.on) || this.lights.some((l) => l.on);
  }

  // ---- what an effect is made of --------------------------------------------------------------------

  private take<T extends { on: boolean; born?: number }>(pool: T[], max: number, make: () => T): T {
    let x = pool.find((p) => !p.on);
    if (!x && pool.length < max) pool.push((x = make()));
    return x ?? pool.reduce((a, b) => ((a.born ?? 0) <= (b.born ?? 0) ? a : b));
  }

  puff(path: string, at: V3, o: { size: number; life: number; fps?: number; rgb?: V3; add?: boolean; vel?: V3; grow?: number; fade?: boolean; alpha?: number }) {
    const sheet = this.sheets.get(path);
    const p = this.take(this.puffs, Math.round(MAX_PUFFS * this.quality), (): Puff => {
      const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: this.sheets.dot, transparent: true, depthWrite: false }));
      this.group.add(s);
      return { s, born: 0, life: 0, sheet, fps: 0, size: 0, grow: 0, vel: [0, 0, 0], fade: false, on: false, ratio: 1 };
    });
    Object.assign(p, { born: this.t, life: o.life, sheet, fps: o.fps ?? 0, size: o.size, grow: o.grow ?? 0, vel: o.vel ?? [0, 0, 0], fade: o.fade ?? !sheet.real, on: true });
    const m = p.s.material;
    m.blending = o.add === false ? THREE.NormalBlending : THREE.AdditiveBlending;
    m.color.setRGB(...(o.rgb ?? [1, 1, 1]));
    m.opacity = o.alpha ?? 1;
    m.userData.a = m.opacity;
    p.s.position.set(...at);
    p.s.visible = true;
  }

  private spray(n: number, at: V3, vel: () => V3, rgb: V3 | (() => V3), life: number, grav = 800) {
    this.dotsOn = true;
    n = Math.max(1, Math.round(n * this.quality));
    for (let i = 0; i < n; i++) {
      const d = this.dots[(this.dotN = (this.dotN + 1) % MAX_DOTS)];
      d.pos = [...at];
      d.vel = vel();
      d.rgb = typeof rgb === "function" ? rgb() : rgb;
      d.born = this.t;
      d.life = life * (0.6 + Math.random() * 0.4);
      d.grav = grav;
      d.on = true;
    }
  }

  beam(from: V3, to: V3, rgb: V3, width: number, life: number, o: { noise?: number; alpha?: number; shoot?: number } = {}) {
    const b = this.take(this.beams, MAX_BEAMS, (): Beam => {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(9 * 2 * 3), 3).setUsage(THREE.DynamicDrawUsage));
      const idx: number[] = [];
      for (let i = 0; i < 8; i++) idx.push(i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 2, i * 2 + 1, i * 2 + 3);
      g.setIndex(idx);
      const uv = new Float32Array(9 * 2 * 2);
      for (let i = 0; i < 9; i++) uv.set([0, i / 8, 1, i / 8], i * 4);
      g.setAttribute("uv", new THREE.BufferAttribute(uv, 2));
      const m = new THREE.Mesh(g, new THREE.MeshBasicMaterial({ map: this.sheets.white, transparent: true, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide }));
      m.frustumCulled = false;
      this.group.add(m);
      return { m, born: 0, life: 0, from, to, width, noise: 0, seed: 0, on: false, shoot: 0 };
    });
    Object.assign(b, { born: this.t, life, from, to, width, noise: o.noise ?? 0, seed: Math.random() * 99, on: true, shoot: o.shoot ?? 0 });
    b.m.material.color.setRGB(...rgb);
    b.m.material.opacity = o.alpha ?? 1;
    b.m.material.userData.a = o.alpha ?? 1;
    b.m.material.map = this.sheets.get(STOCK.beam).real ? this.sheets.get(STOCK.beam).frames[0] : this.sheets.white;
    b.m.visible = true;
  }

  /** the fast streak of a bullet (TE_TRACER: 6000 units a second) */
  tracer(from: V3, to: V3) {
    const l = Math.hypot(to[0] - from[0], to[1] - from[1], to[2] - from[2]);
    this.beam(from, to, [1, 0.9, 0.6], 1.2, Math.max(0.06, l / 6000), { shoot: Math.min(160, l * 0.5), alpha: 0.9 });
  }

  trail(proj: number, fx: { rgb: V3; width: number; life: number; alpha: number }) {
    const x = this.take(this.trails, MAX_TRAILS, (): Trail => {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(TRAIL_PTS * 2 * 3), 3).setUsage(THREE.DynamicDrawUsage));
      g.setAttribute("color", new THREE.BufferAttribute(new Float32Array(TRAIL_PTS * 2 * 3), 3).setUsage(THREE.DynamicDrawUsage));
      const idx: number[] = [];
      for (let i = 0; i < TRAIL_PTS - 1; i++) idx.push(i * 2, i * 2 + 1, i * 2 + 2, i * 2 + 2, i * 2 + 1, i * 2 + 3);
      g.setIndex(idx);
      const m = new THREE.Mesh(g, new THREE.MeshBasicMaterial({ transparent: true, vertexColors: true, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide }));
      m.frustumCulled = false;
      this.group.add(m);
      return { m, pts: [], life: 0, width: 0, proj, on: false };
    });
    Object.assign(x, { pts: [], life: fx.life, width: fx.width, proj, on: true });
    x.m.material.color.setRGB(...fx.rgb);
    x.m.material.opacity = fx.alpha;
    x.m.visible = true;
  }

  light(at: V3, rgb: V3, radius: number, life: number) {
    if (this.calm) life = Math.max(life, 0.4);
    const l = this.lights.find((x) => !x.on) ?? this.lights.reduce((a, b) => (a.born <= b.born ? a : b));
    Object.assign(l, { born: this.t, life, power: this.calm ? 1.2 : 3, on: true });
    l.l.color.setRGB(...rgb);
    l.l.distance = radius;
    l.l.position.set(...at);
  }

  decal(at: V3, n: V3, scorch: boolean) {
    let m = this.decals[this.decalN % MAX_DECALS];
    if (!m) {
      m = new THREE.Mesh(this.quad, new THREE.MeshBasicMaterial({ map: this.sheets.dot, color: raw(0x0c0c0a), transparent: true, depthWrite: false, polygonOffset: true, polygonOffsetFactor: -4 }));
      this.group.add(m);
      this.decals.push(m);
    }
    this.decalN++;
    const s = scorch ? 64 : 5;
    m.scale.set(s, s, 1);
    (m.material as THREE.MeshBasicMaterial).opacity = scorch ? 0.8 : 1;
    m.position.set(at[0] + n[0] * 0.4, at[1] + n[1] * 0.4, at[2] + n[2] * 0.4);
    m.quaternion.setFromUnitVectors(new THREE.Vector3(0, 0, 1), new THREE.Vector3(...n).normalize());
    m.visible = true;
  }

  noDecals() {
    for (const d of this.decals) d.visible = false;
  }

  explosion(at: V3, scale: number, fps: number, sprite = STOCK.explosion) {
    const sheet = this.sheets.get(sprite);
    const n = sheet.real ? sheet.frames.length : 12;
    this.puff(sprite, at, { size: 64 * scale, fps, life: n / fps, rgb: sheet.real ? [1, 1, 1] : [1, 0.6, 0.2], fade: !sheet.real, grow: sheet.real ? 0 : 60 });
    this.light(at, [1, 0.75, 0.35], 320, 0.5);
    this.spray(16, at, () => [rand(240), rand(240), 60 + Math.random() * 220], [1, 0.7, 0.25], 0.8);
  }

  // ---- one effect, as lsfx_play draws it -------------------------------------------------------------

  play(fx: Fx, at: V3, to: V3, n: V3) {
    const c: V3 = [fx.rgb[0] / 255, fx.rgb[1] / 255, fx.rgb[2] / 255];
    switch (fx.kind) {
      case "light":
        return this.light(at, c, Math.max(10, fx.size), fx.life);
      case "smoke": {
        const fps = Math.max(4, Math.min(30, 12 / Math.max(fx.life, 0.1)));
        for (let i = 0; i < fx.count; i++) this.puff(fx.sprite || STOCK.smoke, add3(at, [rand(4) * i, rand(4) * i, 0]), { size: 48 * Math.min(25.5, fx.size * 0.2), fps, life: 16 / fps, rgb: [0.35, 0.35, 0.35], add: false, vel: [0, 0, 30], fade: true, alpha: 0.75 });
        return;
      }
      case "sparks":
        for (let i = 0; i < fx.count; i++) this.spray(14, at, () => [rand(130) + n[0] * 60, rand(130) + n[1] * 60, rand(110) + 70], [1, 0.8, 0.4], 0.6);
        return;
      case "streak":
        // along the surface's normal: `size` streaks at life x 400 units a second
        return this.spray(Math.min(60, fx.size), at, () => {
          const s = Math.max(20, Math.min(1000, fx.life * 400));
          return [n[0] * s + rand(80), n[1] * s + rand(80), n[2] * s + rand(80)];
        }, fx.rgb[0] > 200 && fx.rgb[1] < 180 ? [1, 0.6, 0.2] : [1, 1, 1], 0.6);
      case "tracer":
        return this.tracer(at, to);
      case "beam":
        return this.beam(at, to, c, Math.max(1.5, fx.size / 10), fx.life, { noise: 1, alpha: fx.bright / 255 });
      case "trail":
        return this.beam(at, to, c, Math.max(1.5, fx.size / 10), fx.life, { alpha: fx.bright / 255 });
      case "decal":
        if (n[0] || n[1] || n[2]) this.decal(at, n, /scorch/i.test(fx.decal));
        return;
      case "blood":
        this.puff(STOCK.spray, at, { size: 10 + fx.size * 1.4, fps: 18, life: 0.5, rgb: [0.65, 0.02, 0.02], add: false });
        return this.spray(Math.min(24, 4 + fx.size), at, () => [rand(90), rand(90), rand(60) + 80], [0.5, 0, 0], 0.7);
      case "explosion":
        return this.explosion(add3(at, [0, 0, 20]), fx.size / 10, Math.max(5, Math.min(60, 15 / Math.max(fx.life, 0.1))), fx.sprite || STOCK.explosion);
      case "ring":
        return this.ring(at, c, fx.size, fx.life, fx.bright / 255);
      case "sprite":
        return this.puff(fx.sprite || STOCK.glow, at, { size: 64 * (fx.size / 10), fps: 10, life: Math.max(0.4, this.sheets.get(fx.sprite || STOCK.glow).frames.length / 10), alpha: fx.bright / 255 });
      case "firework":
        for (let i = 0; i < fx.count; i++) this.spray(70, at, () => ball(260), () => new THREE.Color().setHSL(Math.random(), 1, 0.6).toArray() as V3, 0.9, 200);
        return this.light(at, c, 250, 0.6);
      case "implosion": {
        this.dotsOn = true;
        const r = Math.max(16, Math.min(255, fx.size * 12.8));
        for (let i = 0; i < 20 * fx.count * this.quality; i++) {
          const p = ball(r), secs = Math.max(0.2, fx.life);
          Object.assign(this.dots[(this.dotN = (this.dotN + 1) % MAX_DOTS)], { pos: add3(at, p), vel: p.map((x) => -x / secs) as V3, rgb: [0.85, 0.75, 1], born: this.t, life: secs, grav: 0, on: true });
        }
        return;
      }
      case "tar":
        return this.spray(60 * fx.count, at, () => ball(220), [0.35, 0.2, 0.5], 0.9, 400);
      case "teleport":
        return this.spray(70 * fx.count, at, () => [rand(50), rand(50), rand(90)], [0.85, 0.9, 1], 0.7, 60);
      case "lava":
        return this.spray(70 * fx.count, at, () => [rand(130), rand(130), 120 + Math.random() * 160], [1, 0.35, 0.05], 1.1);
    }
  }

  ring(at: V3, c: V3, r: number, life: number, alpha: number) {
    const x = this.take(this.rings, MAX_RINGS, (): Ring => {
      const m = new THREE.Mesh(new THREE.CylinderGeometry(1, 1, 1, 48, 1, true), new THREE.MeshBasicMaterial({ transparent: true, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.DoubleSide }));
      m.rotation.x = Math.PI / 2;
      this.group.add(m);
      return { m, born: 0, life: 0, r: 0, on: false };
    });
    Object.assign(x, { born: this.t, life: Math.max(life, 0.1), r, on: true });
    x.m.material.color.setRGB(...c);
    x.m.material.userData.a = alpha;
    x.m.position.set(...at);
    x.m.visible = true;
  }

  // ---- every frame ----------------------------------------------------------------------------------

  /** `eye` is the camera in the layer's own axes; `where` gives a live projectile's place. */
  update(t: number, dt: number, eye: V3, where: (proj: number) => V3 | null) {
    this.t = t;
    for (const p of this.puffs) {
      if (!p.on) continue;
      const age = t - p.born;
      if (age >= p.life || age < 0) {
        p.on = p.s.visible = false;
        continue;
      }
      const f = p.sheet.real && p.fps ? Math.min(p.sheet.frames.length - 1, Math.floor(age * p.fps) % p.sheet.frames.length) : 0;
      const tex = p.sheet.frames[Math.max(0, f)];
      if (p.s.material.map !== tex) {
        p.s.material.map = tex;
      }
      const img = tex.image as { width: number; height: number } | undefined;
      const size = p.size + p.grow * age;
      p.s.scale.set(size * (img?.width && img?.height ? img.width / img.height : 1), size, 1);
      p.s.position.x += p.vel[0] * dt;
      p.s.position.y += p.vel[1] * dt;
      p.s.position.z += p.vel[2] * dt;
      p.s.material.opacity = (p.s.material.userData.a ?? 1) * (p.fade ? 1 - age / p.life : 1);
    }
    let live = false;
    const pos = this.dotGeo.attributes.position.array as Float32Array, col = this.dotGeo.attributes.color.array as Float32Array;
    if (this.dotsOn) this.dots.forEach((d, i) => {
      const age = t - d.born;
      if (d.on && (age >= d.life || age < 0)) d.on = false;
      if (d.on) {
        d.vel[2] -= d.grav * dt;
        for (let k = 0; k < 3; k++) d.pos[k] += d.vel[k] * dt;
        if (d.pos[2] < 0.5 && d.vel[2] < 0) {
          d.pos[2] = 0.5;
          d.vel = [d.vel[0] * 0.5, d.vel[1] * 0.5, -d.vel[2] * 0.4];
        }
      }
      const k = d.on ? 1 - age / d.life : 0;
      const o = i * 3;
      pos[o] = d.on ? d.pos[0] : 0;
      pos[o + 1] = d.on ? d.pos[1] : 0;
      pos[o + 2] = d.on ? d.pos[2] : -9999;
      col[o] = d.rgb[0] * k;
      col[o + 1] = d.rgb[1] * k;
      col[o + 2] = d.rgb[2] * k;
      live ||= d.on;
    });
    if (this.dotsOn) {
      this.dotGeo.attributes.position.needsUpdate = true;
      this.dotGeo.attributes.color.needsUpdate = true;
    }
    this.dotsOn = live;
    this.dotPts.visible = live;
    for (const b of this.beams) {
      if (!b.on) continue;
      const age = t - b.born;
      if (age >= b.life || age < 0) {
        b.on = b.m.visible = false;
        continue;
      }
      let from = b.from, to = b.to;
      if (b.shoot) {
        // a tracer: a short length of the line, on its way
        const l = dist(from, to), head = Math.min(1, age / b.life + 0.05), tail = Math.max(0, head - b.shoot / l);
        [from, to] = [mix(b.from, b.to, tail), mix(b.from, b.to, head)];
      }
      this.ribbon(b, from, to, eye, b.noise ? Math.min(10, 1.5 + dist(from, to) * 0.015) : 0, Math.floor(age * 20) + b.seed);
      b.m.material.opacity = (b.m.material.userData.a ?? 1) * (b.shoot ? 1 : 1 - 0.7 * (age / b.life));
    }
    for (const x of this.trails) {
      if (!x.on) continue;
      const at = where(x.proj);
      if (at && (!x.pts.length || dist(at, x.pts[0].p) > 1)) x.pts.unshift({ p: [...at], t });
      x.pts = x.pts.filter((p) => t - p.t < x.life && t >= p.t).slice(0, 160);
      if (!at && !x.pts.length) {
        x.on = x.m.visible = false;
        continue;
      }
      this.trailMesh(x, t, eye);
    }
    for (const r of this.rings) {
      if (!r.on) continue;
      const k = (t - r.born) / r.life;
      if (k >= 1 || k < 0) {
        r.on = r.m.visible = false;
        continue;
      }
      r.m.scale.set(Math.max(1, r.r * k), 8, Math.max(1, r.r * k));
      r.m.material.opacity = (r.m.material.userData.a ?? 1) * (1 - k * 0.8);
    }
    for (const l of this.lights) {
      if (!l.on) continue;
      const k = (t - l.born) / l.life;
      if (k >= 1 || k < 0) {
        l.on = false;
        l.l.intensity = 0;
      } else l.l.intensity = l.power * (1 - k);
    }
  }

  private side(from: V3, to: V3, eye: V3): V3 {
    const d: V3 = [to[0] - from[0], to[1] - from[1], to[2] - from[2]], e: V3 = [eye[0] - from[0], eye[1] - from[1], eye[2] - from[2]];
    const c: V3 = [d[1] * e[2] - d[2] * e[1], d[2] * e[0] - d[0] * e[2], d[0] * e[1] - d[1] * e[0]];
    const l = Math.hypot(...c) || 1;
    return [c[0] / l, c[1] / l, c[2] / l];
  }
  private ribbon(b: Beam, from: V3, to: V3, eye: V3, noise: number, seed: number) {
    const a = b.m.geometry.attributes.position.array as Float32Array, s = this.side(from, to, eye);
    // (a thin line keeps a pixel or so at a distance)
    const w = Math.max(b.width, dist(mix(from, to, 0.5), eye) * 0.0022) * 0.5 * (b.noise ? 1.4 : 1);
    for (let i = 0; i < 9; i++) {
      const p = mix(from, to, i / 8), j = i === 0 || i === 8 ? 0 : noise, r = (k: number) => Math.sin(seed * 78.23 + i * 37.7 + k * 12.9) * j;
      const q: V3 = [p[0] + r(1), p[1] + r(2), p[2] + r(3)];
      a.set([q[0] + s[0] * w, q[1] + s[1] * w, q[2] + s[2] * w, q[0] - s[0] * w, q[1] - s[1] * w, q[2] - s[2] * w], i * 6);
    }
    b.m.geometry.attributes.position.needsUpdate = true;
  }
  private trailMesh(x: Trail, t: number, eye: V3) {
    const a = x.m.geometry.attributes.position.array as Float32Array, c = x.m.geometry.attributes.color.array as Float32Array;
    const n = x.pts.length;
    for (let i = 0; i < TRAIL_PTS; i++) {
      const k = Math.min(n - 1, Math.round((i / (TRAIL_PTS - 1)) * (n - 1)));
      const p = x.pts[Math.max(0, k)] ?? { p: [0, 0, -9999] as V3, t }, q = x.pts[Math.min(n - 1, k + 1)] ?? p, o = x.pts[Math.max(0, k - 1)] ?? p;
      const s = this.side(o.p, q.p, eye), w = Math.max(x.width, dist(p.p, eye) * 0.002) * 0.5, f = Math.max(0, 1 - (t - p.t) / x.life);
      a.set([p.p[0] + s[0] * w, p.p[1] + s[1] * w, p.p[2] + s[2] * w, p.p[0] - s[0] * w, p.p[1] - s[1] * w, p.p[2] - s[2] * w], i * 6);
      c.set([f, f, f, f, f, f], i * 6);
    }
    x.m.geometry.attributes.position.needsUpdate = true;
    x.m.geometry.attributes.color.needsUpdate = true;
  }

  clear() {
    for (const p of this.puffs) p.on = p.s.visible = false;
    for (const d of this.dots) d.on = false;
    this.dotsOn = true;
    for (const b of [...this.beams, ...this.trails, ...this.rings]) b.on = b.m.visible = false;
    for (const l of this.lights) (l.on = false), (l.l.intensity = 0);
    for (const d of this.decals) d.visible = false;
    this.decalN = 0;
  }
  dispose() {
    this.sheets.dispose();
    this.puffs.forEach((p) => p.s.material.dispose());
    for (const b of [...this.beams, ...this.trails, ...this.rings]) (b.m.geometry.dispose(), b.m.material.dispose());
    this.decals.forEach((d) => (d.material as THREE.Material).dispose());
    this.dotGeo.dispose();
    this.dotMat.dispose();
    this.quad.dispose();
    this.group.removeFromParent();
  }
}

const rand = (n: number) => (Math.random() * 2 - 1) * n;
const add3 = (a: V3, b: V3): V3 => [a[0] + b[0], a[1] + b[1], a[2] + b[2]];
const mix = (a: V3, b: V3, k: number): V3 => [a[0] + (b[0] - a[0]) * k, a[1] + (b[1] - a[1]) * k, a[2] + (b[2] - a[2]) * k];
const dist = (a: V3, b: V3) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const ball = (r: number): V3 => {
  for (;;) {
    const p: V3 = [rand(1), rand(1), rand(1)];
    const l = Math.hypot(...p);
    if (l <= 1 && l > 0.05) return [p[0] * r, p[1] * r, p[2] * r];
  }
};
