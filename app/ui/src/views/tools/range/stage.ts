// The test range on screen: the simulation (sim.ts) drawn with three.js. The scene is in the game's
// axes under one turned group. It draws only while something moves: a still range costs nothing,
// and neither does one scrolled out of view or behind another window.

import * as THREE from "three";
import { OrbitControls } from "three/examples/jsm/controls/OrbitControls.js";
import { raw } from "../assets/modelMesh";
import { more } from "../weapons/weaponsApi";
import { ROOT_ROTATION } from "../viewer/coords";
import { FxLayer } from "./fx";
import { Figure, type Kit } from "./kits";
import { measure, meters, type Say } from "./measure";
import { isOn, LAYERS, MEASURES, type Layer } from "./layers";
import { cvdColor, cvdOn, type CvdKey } from "../../../cvd";
/** a color for the 3D range in the color vision mode (Settings › Accessibility), as a number */
const cvdHex = (k: CvdKey, normal: number) => parseInt(cvdColor(k, `#${normal.toString(16).padStart(6, "0")}`).slice(1), 16);
import { add, AIR, DUCK_MID, len, MID, shotOf, sub, type Act, type Actor, type Event, type Proj, type RangeSim, type V3 } from "./sim";

export type View = "fp" | "side";
export type Kits = { view: Kit | null; me: Kit | null; stock: Kit | null; target: Kit | null; gun: Kit | null; proj: Map<string, Kit | null>; item: Kit | null };
export type Hooks = { /** a measurement's words */ measure: (key: string, vars?: Record<string, string | number>) => string; /** a word over the picture */ words: (key: string, n?: number) => string; /** over someone's head, while it lasts */ tag: (key: string, vars: Record<string, string | number>) => string; onNote: (e: Extract<Event, { t: "note" }>) => void; onSound: (file: string) => void; onTick: () => void; /** the user turned the view, or it's back where it was framed */ onTurned: (t: Turned | null) => void };
/** where the user turned the side view to: which way from what it looks at, and how much nearer than framed */
export type Turned = { dir: THREE.Vector3; zoom: number };

type Person = { fig: Figure; gun: Figure | null; bar: HTMLDivElement; fill: HTMLElement; hp: number; tag: HTMLSpanElement; said: string };
type Num = { el: HTMLSpanElement; at: V3; born: number; dx: number };
type Guide = { o: THREE.Object3D; until: number };

/** GoldSrc view-model axes to the camera's, mirrored left to right as cl_righthand 1 does */
const VIEW_BASIS = new THREE.Matrix4().makeBasis(new THREE.Vector3(0, 0, -1), new THREE.Vector3(1, 0, 0), new THREE.Vector3(0, 1, 0));
/** CS's 90 degrees across 4:3 */
const FOV = 73.74;
const ZOOM = [FOV, 55, 20];
/** a class's camera from what it follows, and how long that is */
const CLASS_ARM = new THREE.Vector3(0.82, 0.22, 0.62);
const ARM = CLASS_ARM.length();
/** a slowed player's glow (ls_abilities.inc LSAB_SLOW_RGB) */
const SLOW_RGB: [number, number, number] = [120, 170, 220];
/** numbers over the picture at once, at most */
const NUMS = 24;
/** where a class is looked at from, by what's being shown (the way from it to the camera) */
const ANGLES = { close: CLASS_ARM.clone().normalize(), side: new THREE.Vector3(0.12, 0.24, 1).normalize(), enemy: new THREE.Vector3(0.3, 0.3, 1).normalize(), behind: new THREE.Vector3(-0.5, 0.3, 0.8).normalize(), ahead: new THREE.Vector3(0.72, 0.34, 0.72).normalize(), above: new THREE.Vector3(-0.35, 1.05, 0.5).normalize() };
/** the class's views: by what's played, or always one of them */
export type Angle = "auto" | "close" | "side" | "above";
/** the things said over someone's head, by color */
const TAGS: Record<string, string> = { slow: "#8fc1ff", freeze: "#8fc1ff", burn: "#ffb070", poison: "#9be87a", heal: "#8df59b", mark: "#ff9b8a" };
const three = (p: V3) => new THREE.Vector3(p[0], p[2], -p[1]);

export class RangeStage {
  private gl: THREE.WebGLRenderer;
  private scene = new THREE.Scene();
  private root = new THREE.Group();
  private hands = new THREE.Scene();
  private handRoot = new THREE.Group();
  private cam = new THREE.PerspectiveCamera(FOV, 1.6, 2, 14000);
  private handCam = new THREE.PerspectiveCamera(FOV, 1.6, 0.5, 400);
  private close = new THREE.PerspectiveCamera(32, 1, 2, 4000);
  private orbit: OrbitControls;
  private fx: FxLayer;
  private set = new THREE.Group();
  private kept = new THREE.Group();
  private people = new Map<number, Person>();
  private projs = new Map<number, { o: THREE.Object3D; fig?: Figure; spin: number }>();
  private nums: Num[] = [];
  /** the numbers not in use: made once and only ever hidden, and their text changed in place. (The app
   *  has :has() styles, so an element or text added to or taken from the page restyles all of it: ten
   *  milliseconds at every shot on a slow computer.) */
  private spare: HTMLSpanElement[] = [];
  private putAway(n: Num) {
    n.el.hidden = true;
    this.spare.push(n.el);
  }
  private guides: Guide[] = [];
  private viewFig: Figure | null = null;
  private itemFig: Figure | null = null;
  private view: View = "side";
  private handMove: { seq: number; at: number } | null = null;
  private shake = { amp: 0, at: 0, life: 1 };
  private raf = 0;
  private last = 0;
  private tickAt = 0;
  private slow = 0;
  private gone = false;
  private watch: IntersectionObserver;
  private sized: ResizeObserver;
  private seen = true;
  private clock = 0;
  private follow = new THREE.Vector3();
  private back = 0;
  private base = 400;
  /** the picture's size. Asked of the page only when it changes: asking each frame, after moving the
   *  numbers and bars, made the browser lay the whole page out again for each of them */
  private w = 1;
  private h = 1;
  private warmed = "";
  private held = false;
  private out = false;
  private offs: (() => void)[] = [];
  speed = 1;
  inset = false;

  constructor(
    private box: HTMLElement,
    canvas: HTMLCanvasElement,
    private over: HTMLElement,
    private kits: Kits,
    private sim: RangeSim,
    private hooks: Hooks,
    private calm: boolean,
    private turned: Turned | null = null,
  ) {
    this.gl = new THREE.WebGLRenderer({ canvas, antialias: true, powerPreference: "low-power" });
    this.gl.outputColorSpace = THREE.LinearSRGBColorSpace;
    this.gl.setPixelRatio(Math.min(devicePixelRatio || 1, 1.5));
    this.gl.autoClear = false;
    this.scene.background = raw(0x59645a);
    this.scene.fog = new THREE.Fog(raw(0x59645a), 1600, 4200);
    this.root.rotation.set(...ROOT_ROTATION);
    this.scene.add(this.root);
    for (const s of [this.scene, this.hands]) {
      s.add(new THREE.AmbientLight(0xffffff, 1.35));
      s.add(new THREE.HemisphereLight(0xffffff, raw(0x8a8578), 1.2));
      const sun = new THREE.DirectionalLight(0xffffff, 1.5);
      sun.position.set(-0.6, 1, 0.8);
      s.add(sun);
    }
    this.handRoot.matrixAutoUpdate = false;
    this.handRoot.matrix.copy(VIEW_BASIS);
    this.hands.add(this.handRoot);
    this.fx = new FxLayer(() => this.wake(), calm);
    this.root.add(this.set, this.fx.group, this.spreadGuide);
    // (a blast's guide and an aura's are made and thrown away: one hidden copy of each keeps their
    // shaders, which were built again at every explosion)
    this.kept.visible = false;
    this.kept.add(new THREE.Line(new THREE.BufferGeometry().setFromPoints([new THREE.Vector3(), new THREE.Vector3(1, 0, 0)]), new THREE.LineDashedMaterial()).computeLineDistances());
    this.kept.add(new THREE.Mesh(new THREE.PlaneGeometry(1, 1), new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.1, depthWrite: false })));
    this.root.add(this.kept);
    this.orbit = new OrbitControls(this.cam, canvas);
    this.orbit.enabled = false;
    this.orbit.enablePan = false;
    this.orbit.maxPolarAngle = Math.PI * 0.52;
    const on = <K extends keyof HTMLElementEventMap>(el: EventTarget, k: K | string, f: (e: globalThis.Event) => void) => {
      el.addEventListener(k, f);
      this.offs.push(() => el.removeEventListener(k, f));
    };
    const keep = () => {
      const arm = this.cam.position.clone().sub(this.orbit.target), l = arm.length() || 1;
      // (turned while something was shown from afar: near again once it's over)
      this.shot = null;
      this.turned = { dir: arm.divideScalar(l), zoom: l / this.framed() };
      this.hooks.onTurned(this.turned);
    };
    this.orbit.addEventListener("change", () => this.wake());
    this.orbit.addEventListener("start", () => (this.held = true));
    this.orbit.addEventListener("end", () => {
      this.held = false;
      keep();
    });
    on(document, "visibilitychange", () => (document.hidden ? this.stop() : this.wake()));
    this.watch = new IntersectionObserver(([e]) => {
      this.seen = e.isIntersecting;
      if (this.seen) this.wake();
      else this.stop();
    });
    this.watch.observe(box);
    this.sized = new ResizeObserver(() => this.resize());
    this.sized.observe(box);
    this.ammo.className = "rg-ammo";
    this.ammo.append("");
    over.append(this.ammo);
    this.ring.className = "rg-ring";
    this.ring.hidden = true;
    over.append(this.ring);
    for (let i = 0; i < NUMS; i++) {
      const el = document.createElement("span");
      el.className = "rg-num";
      el.hidden = true;
      el.append("");
      over.append(el);
      this.spare.push(el);
    }
    this.setSim(sim);
    this.resize();
  }

  // ---- what's on show -------------------------------------------------------------------------------

  setSim(sim: RangeSim, keepCamera = false) {
    this.sim = sim;
    this.shot = null;
    this.fx.clear();
    this.nums.forEach((n) => this.putAway(n));
    this.nums = [];
    this.guides.forEach((g) => this.drop(g.o));
    this.guides = [];
    for (const p of this.people.values()) this.dropPerson(p);
    this.people.clear();
    for (const p of this.projs.values()) p.fig ? p.fig.dispose() : this.drop(p.o);
    this.projs.clear();
    this.handMove = null;
    this.shake.amp = 0;
    const w = sim.setup.w;
    const kinds = new Set<string>(["muzzle"]), files: string[] = [];
    const texts = sim.setup.cls ? [...sim.setup.cls.abilities.map((a) => a.fx), ...Object.entries(sim.setup.cls.triggers).filter(([k]) => k.startsWith("fx_")).map(([, v]) => v)] : sim.setup.all.flatMap((x) => (x === w || more(w ?? x, "proj_split") === x.name ? Object.entries(x.more ?? {}).filter(([k]) => k.startsWith("fx_")).map(([, v]) => v) : []));
    for (const t of texts) for (const m of t.matchAll(/(?:^|\|)\s*(\w+)|sprite=(\S+)/g)) m[2] ? files.push(m[2]) : kinds.add(m[1]);
    const acts = sim.setup.cls ? [...sim.setup.cls.abilities.map((a) => a.behaviors), ...Object.values(sim.setup.cls.triggers)] : [];
    if (w?.effect === "explode" || acts.some((a) => /\bexplode\b/.test(a))) kinds.add("explosion");
    if (w && Number(more(w, "chain")) > 0) kinds.add("beam");
    if (texts.join().length || w) this.fx.want(kinds, files);
    this.buildSet();
    this.layersOn();
    if (!keepCamera) this.frameCamera();
    this.wake();
  }
  setKits() {
    for (const p of this.people.values()) this.dropPerson(p);
    this.people.clear();
    this.viewFig?.dispose();
    this.viewFig = null;
    this.itemFig?.dispose();
    this.itemFig = null;
    this.wake();
  }
  setView(v: View) {
    this.view = v;
    this.orbit.enabled = v === "side";
    this.spreadOn();
    this.frameCamera();
    this.wake();
  }
  /** a view-model sequence for a move, by the names view models use */
  private handSeq(move: "idle" | "shoot" | "reload" | "draw") {
    const k = this.kits.view;
    return k?.find({ idle: /^idle/i, shoot: /^shoot|^fire/i, reload: /^reload|start_reload/i, draw: /^draw|deploy/i }[move]) ?? null;
  }

  private drop(o: THREE.Object3D) {
    o.removeFromParent();
    o.traverse((x) => {
      const m = x as THREE.Mesh;
      m.geometry?.dispose();
      if (m.material) for (const k of Array.isArray(m.material) ? m.material : [m.material]) k.dispose();
    });
  }
  private dropPerson(p: Person) {
    p.gun?.dispose();
    p.fig.dispose();
    p.bar.remove();
    p.tag.remove();
  }

  /** the floor, the wall behind, lines every 5 m */
  private buildSet() {
    for (const o of [...this.set.children]) this.drop(o);
    const s = this.sim, x1 = s.wall, x0 = -400, wide = Math.max(910, s.wall * 0.6);
    const floor = new THREE.Mesh(new THREE.PlaneGeometry(x1 - x0, wide * 2), new THREE.MeshLambertMaterial({ color: raw(0x77786c) }));
    floor.position.set((x0 + x1) / 2, 0, 0);
    const wall = new THREE.Mesh(new THREE.PlaneGeometry(wide * 2, 260), new THREE.MeshLambertMaterial({ color: raw(0x8d8775), side: THREE.DoubleSide }));
    wall.quaternion.setFromRotationMatrix(new THREE.Matrix4().makeBasis(new THREE.Vector3(0, -1, 0), new THREE.Vector3(0, 0, 1), new THREE.Vector3(-1, 0, 0)));
    wall.position.set(x1, 0, 130);
    const line = (pts: number[], hex: number) => {
      const g = new THREE.BufferGeometry();
      g.setAttribute("position", new THREE.Float32BufferAttribute(pts, 3));
      return new THREE.LineSegments(g, new THREE.LineBasicMaterial({ color: raw(hex) }));
    };
    const faint: number[] = [], strong: number[] = [];
    for (let y = -wide; y <= wide; y += 65) faint.push(x0, y, 0.2, x1, y, 0.2, x1 - 0.2, y, 0, x1 - 0.2, y, 260);
    for (let z = 65; z < 260; z += 65) faint.push(x1 - 0.2, -wide, z, x1 - 0.2, wide, z);
    for (let x = 0; x < x1; x += 39.37) (Math.round(x / 39.37) % 5 ? faint : strong).push(x, -wide, 0.25, x, wide, 0.25);
    const grid = [line(faint, 0x6b6c61), line(strong, 0xa19d86)];
    for (const g of grid) g.userData.grid = true;
    this.set.add(floor, wall, ...grid);
  }

  /** the distance frameCamera would look from */
  private framed() {
    return this.sim.setup.cls ? this.back * ARM : this.base;
  }
  // ---- a class's camera ---------------------------------------------------------------------------

  private shot: { look: THREE.Vector3; dir: THREE.Vector3; back: number; over: number } | null = null;
  private arm = ANGLES.close.clone();
  angle: Angle = "auto";
  private rest() {
    return this.angle === "above" ? 190 : this.angle === "side" ? 160 : this.angle === "close" ? 100 : this.sim.setup.alone ? 122 : 150;
  }
  private restPose() {
    const s = this.sim, a = this.angle;
    return { look: three(add(s.me.pos, [0, s.setup.alone ? 0 : 24, 34])), dir: ANGLES[a === "auto" ? "close" : a], back: this.rest() };
  }
  setAngle(a: Angle) {
    this.angle = a;
    this.shot = null;
    this.turned = null;
    this.hooks.onTurned(null);
    this.wake();
  }
  /** Looks at what's about to be played: all of it in the picture, from where it's seen best. */
  aim(act: Act) {
    const s = this.sim;
    this.shot = null;
    if (!s.setup.cls) return;
    const p = shotOf(s.setup, act);
    this.box.dataset.shot = p.kind;
    // the way it goes, faint, for as long as it takes
    const far = p.path.reduce((m, x) => Math.max(m, len(sub(x, p.path[0]))), 0);
    if (p.kind === "move" && far > 40 && this.on("path")) {
      const o = new THREE.Line(new THREE.BufferGeometry().setFromPoints(p.path.map((x) => new THREE.Vector3(...x))), new THREE.LineDashedMaterial({ color: raw(0xfff3c4), dashSize: 7, gapSize: 6, transparent: true, opacity: 0.7 }));
      o.computeLineDistances();
      this.root.add(o);
      this.guides.push({ o, until: s.t + 0.4 + p.path.length * 0.05 });
    }
    if (this.turned || this.held) return;
    // (close: it goes along with the class)
    if (this.angle === "close" || (this.angle === "auto" && p.kind === "close")) return;
    // (along the way it goes, whichever way has it biggest: from the side in a wide picture, from ahead
    // and to the side in a tall one)
    const dirs = this.angle === "side" || this.angle === "above" ? [ANGLES[this.angle], ANGLES.behind] : p.kind === "area" ? [ANGLES.above] : p.kind === "enemy" ? [ANGLES.enemy, ANGLES.ahead, ANGLES.behind] : [ANGLES.side, ANGLES.ahead, ANGLES.behind];
    const pts = p.points.map(three);
    const look = new THREE.Box3().setFromPoints(pts).getCenter(new THREE.Vector3());
    const c = new THREE.PerspectiveCamera(40, this.w / this.h, 2, 6000);
    const fit = (dir: THREE.Vector3) => {
      for (let d = 150; d < 2400; d += 12) {
      c.position.copy(look).addScaledVector(dir, d);
      // (not through the wall)
      if (c.position.x > s.wall - 30) return 9999;
      c.lookAt(look);
      c.updateMatrixWorld();
      if (pts.every((x) => {
        const v = x.clone().project(c);
        return Math.abs(v.x) < 0.84 && v.y < 0.84 && v.y > -0.76 && v.z < 1;
      })) return d;
      }
      return 2400;
    };
    const [best] = dirs.map((dir) => ({ dir, d: fit(dir) })).sort((a, b) => (a.d > 2400 ? 1 : 0) - (b.d > 2400 ? 1 : 0) || a.d + (a.dir === ANGLES.behind ? 400 : 0) - b.d - (b.dir === ANGLES.behind ? 400 : 0));
    this.shot = { look, dir: best.dir.clone(), back: best.d / ARM, over: 0 };
    this.wake();
  }

  /** back to where the view was framed */
  resetView() {
    this.turned = null;
    this.hooks.onTurned(null);
    this.frameCamera();
    this.wake();
  }
  /** the context went (the view waits) and came back (it draws again) */
  lost() {
    this.out = true;
    this.stop();
  }
  restored() {
    this.out = false;
    this.warmed = "";
    this.wake();
  }

  private frameCamera() {
    const s = this.sim, c = this.cam;
    this.clock = 0;
    if (s.setup.cls) {
      // (what's being shown goes on being looked at)
      const to = this.shot ?? this.restPose();
      this.follow.copy(to.look);
      this.back = to.back;
      this.arm.copy(to.dir);
      c.fov = 40;
      c.position.copy(this.follow).addScaledVector(this.arm, this.back * ARM);
      this.orbit.target.copy(this.follow);
    } else if (this.view === "side") {
      // from the shooter's right, turned a little toward the wall: as close as keeps the shooter and
      // the wall in the picture, whatever its shape
      const item = !!s.item;
      const a = item ? -120 : -10, far = item ? 30 : s.wall;
      c.fov = 40;
      c.updateProjectionMatrix();
      const turn = item ? 0.5 : -0.3;
      const mid = three([a + (far - a) * (item ? 0.5 : 0.56), 0, item ? 34 : 30]);
      const ends = [a, far].flatMap((x) => [0, 92].map((z) => three([x, 0, z])));
      const right = item ? 0.8 : 0.98;
      for (let d = 120; d < 9000; d += 15) {
        c.position.copy(mid).add(new THREE.Vector3(Math.sin(turn) * d, 14 + d * 0.16, Math.cos(turn) * d));
        c.lookAt(mid);
        c.updateMatrixWorld();
        if (ends.every((e) => {
          const p = e.clone().project(c);
          return p.x > -0.9 && p.x < right && Math.abs(p.y) < 0.8 && p.z < 1;
        })) break;
      }
      this.orbit.target.copy(mid);
      this.base = c.position.distanceTo(mid);
    }
    // (turned by hand: that angle stays, whatever is edited)
    if (this.turned && (s.setup.cls || this.view === "side")) c.position.copy(this.turned.dir).multiplyScalar(this.framed() * this.turned.zoom).add(this.orbit.target);
    // (the haze starts past what's looked at, however far that is)
    const fog = this.scene.fog as THREE.Fog, reach = s.setup.cls ? 0 : this.view === "side" ? this.base : s.wall;
    fog.near = Math.max(1600, reach * 1.25);
    fog.far = Math.max(4200, reach * 3);
    c.near = 2;
    c.updateProjectionMatrix();
    if (this.orbit.enabled) this.orbit.update();
    else c.lookAt(this.orbit.target);
  }

  private resize() {
    const w = (this.w = Math.max(1, this.box.clientWidth)), h = (this.h = Math.max(1, this.box.clientHeight));
    this.gl.setSize(w, h, false);
    for (const c of [this.cam, this.handCam]) {
      c.aspect = w / h;
      c.updateProjectionMatrix();
    }
    // (the side view fits its shape; while it's being turned, never under the hand)
    if (this.view === "side" && !this.held) this.frameCamera();
    this.wake();
  }

  // ---- the loop ---------------------------------------------------------------------------------------

  /** draws again, and goes on for as long as something moves */
  wake() {
    if (this.gone || this.out || this.raf || !this.seen || document.hidden) return;
    this.last = 0;
    this.raf = requestAnimationFrame(this.frame);
  }
  private stop() {
    cancelAnimationFrame(this.raf);
    this.raf = 0;
  }

  private frame = (now: number) => {
    this.raf = 0;
    if (this.gone) return;
    // (what's played keeps the clock's time on a slow computer too, the camera's moves with it: the sim
    // takes its own 10 ms steps however long a frame was, so a frame of a quarter second is 25 of them;
    // only a longer stall is cut short. It was 50 ms a frame (the camera's 100 ms): under 20 frames a
    // second everything played in slow motion, at 2 a second a 3 s slow took 30 s, and WebKit drawing
    // 3D without a GPU is that slow.)
    const real = this.last ? Math.min((now - this.last) / 1000, 0.25) : 0.016;
    // a slow computer: fewer particles, then fewer pixels
    if (this.last && now - this.last > 45) {
      if (++this.slow === 30) this.fx.quality = 0.5;
      if (this.slow === 60) (this.gl.setPixelRatio(1), this.resize());
    }
    this.last = now;
    const busy = this.sim.busy;
    const dt = real * this.speed;
    if (busy || this.sim.strolls || this.fx.busy || this.nums.length || this.guides.length || this.handMove) {
      this.sim.advance(dt);
      this.clock += dt;
    }
    this.events();
    const moving = this.update(dt, real) || this.sim.busy || this.sim.strolls || this.fx.busy || this.nums.length > 0 || this.guides.length > 0 || !!this.handMove;
    this.ammoText();
    this.ringNow();
    this.measureNow();
    this.render();
    this.warm();
    if (now - this.tickAt > 90 || !moving) {
      this.tickAt = now;
      this.hooks.onTick();
    }
    this.box.dataset.eye = this.sim.setup.w ? this.sim.eye()[2].toFixed(0) : "";
    this.box.dataset.cam = this.cam.position.toArray().map((v) => v.toFixed(1)).join(" ");
    this.box.dataset.state = moving ? "playing" : "idle";
    this.box.dataset.frames = String(Number(this.box.dataset.frames ?? 0) + 1);
    if (moving && this.seen && !document.hidden) this.raf ||= requestAnimationFrame(this.frame);
  };

  private events() {
    const s = this.sim;
    for (const e of s.out.splice(0)) {
      if (e.t === "fx") {
        const f = e.fx;
        if (f.kind === "shake" || f.kind === "fade") {
          const mine = f.who === "self" || e.target === s.me.id || (f.who === "near" && len(sub(e.at, add(s.me.pos, [0, 0, MID]))) <= 300);
          if (!mine) this.hooks.onNote({ t: "note", key: `their.${f.kind}` });
          else if (this.calm) this.hooks.onNote({ t: "note", key: `your.${f.kind}` });
          else if (f.kind === "shake") this.shake = { amp: f.size, at: s.t, life: f.life };
          else this.flash(f.rgb, f.size / 255, f.life);
          // seen in the side view too: the words say it
          if (mine && this.view === "side") this.hooks.onNote({ t: "note", key: `your.${f.kind}` });
        } else this.fx.play(f, e.gun ? this.muzzle(e.to) : e.at, e.to, e.normal);
      } else if (e.t === "tracer") this.fx.tracer(e.gun ? this.muzzle(e.to) : e.at, e.to);
      else if (e.t === "decal") this.on("hits") && this.fx.decal(e.at, e.normal, !!e.scorch);
      else if (e.t === "boom") this.fx.explosion(e.at, 2, 15);
      else if (e.t === "blast") this.blast(e.at, e.r);
      else if (e.t === "hit") this.number(e.at, String(Math.max(1, Math.round(e.n))), e.kill ? "kill" : e.part === "head" ? "head" : "hit");
      else if (e.t === "heal") this.number(e.at, `+${Math.max(1, Math.round(e.n))}`, "heal");
      else if (e.t === "rope") this.fx.beam(s.setup.w ? this.muzzle(e.at) : add(s.me.pos, [0, 0, 40]), e.at, [0.8, 0.8, 0.8], 1, 0.25, { alpha: 0.65 });
      else if (e.t === "view") {
        const seq = this.handSeq(e.move);
        if (seq != null) this.handMove = { seq, at: s.t };
      } else if (e.t === "muzzle") {
        if (this.kits.view && !s.item) {
          this.fx.puff("sprites/muzzleflash1.spr", this.muzzle(), { size: this.view === "fp" ? 20 : 18, life: 0.05, rgb: [1, 0.85, 0.5] });
        }
      } else if (e.t === "said") this.number(e.at, this.hooks.words(e.key, e.n), "said");
      else if (e.t === "sound") this.hooks.onSound(e.file);
      else if (e.t === "note") this.hooks.onNote(e);
    }
  }

  /** the end of the gun, where a shot is seen to start (what it hits is worked out from the eye); nearer
   *  the eye when what it goes to is close, as the game's */
  private muzzle(to?: V3): V3 {
    const s = this.sim, eye = s.eye(), d = s.aimDir();
    const k = to ? Math.min(1, len(sub(to, eye)) / 80) : 1;
    return this.view === "fp" ? add(add(eye, d, 44 * k), [0, -12.5, -5], k) : add(add(eye, d, 34 * k), [0, -7, -6], k);
  }

  private flash(rgb: [number, number, number], alpha: number, life: number) {
    const el = document.createElement("div");
    el.className = "rg-flash";
    el.style.background = `rgb(${rgb.join(",")})`;
    this.over.prepend(el);
    el.animate([{ opacity: alpha }, { opacity: 0 }], { duration: (life * 1000) / this.speed }).onfinish = () => el.remove();
  }
  private number(at: V3, text: string, kind: string) {
    if (kind !== "heal" && kind !== "said" && this.on("hits")) this.fx.puff("", at, { size: 7, life: 0.5, rgb: [1, 0.25, 0.1], fade: true });
    if (!this.on(kind === "said" ? "labels" : "numbers")) return;
    if (this.nums.length >= NUMS) this.putAway(this.nums.shift()!);
    const el = this.spare.pop()!;
    el.className = `rg-num rg-${kind}`;
    (el.firstChild as Text).data = text;
    el.hidden = false;
    // (beside each other, not on top: left and right by turns)
    const k = this.nums.filter((n) => this.sim.t - n.born < 0.6 && len(sub(n.at, at)) < 60).length;
    this.nums.push({ el, at, born: this.sim.t, dx: (k % 2 ? 1 : -1) * Math.ceil(k / 2) * 24 });
  }
  /** a blast's reach: a ring on the floor and a faint ball (a guide, not the game's) */
  private blast(at: V3, r: number) {
    this.hooks.onNote({ t: "note", key: "blast", vars: { r: Math.round(r), m: (r * 0.0254).toFixed(1) } });
    if (!this.on("circles")) return;
    const g = new THREE.Group();
    const circle = new THREE.BufferGeometry().setFromPoints(Array.from({ length: 65 }, (_, i) => new THREE.Vector3(Math.cos((i / 32) * Math.PI) * r, Math.sin((i / 32) * Math.PI) * r, 0)));
    const line = new THREE.Line(circle, new THREE.LineDashedMaterial({ color: raw(0xffc14d), dashSize: 9, gapSize: 6 }));
    line.computeLineDistances();
    line.position.z = 1 - at[2];
    const ball = new THREE.Mesh(new THREE.SphereGeometry(r, 24, 14), new THREE.MeshBasicMaterial({ color: raw(0xff9a2a), transparent: true, opacity: 0.1, depthWrite: false }));
    g.add(line, ball);
    g.position.set(...at);
    this.root.add(g);
    if (this.guides.length > 5) this.drop(this.guides.shift()!.o);
    this.guides.push({ o: g, until: this.sim.t + 1.4 });
  }
  private auraGuide: THREE.Line | null = null;
  private spreadGuide = new THREE.Group();
  /** Where the shots can land: a circle around the aim at the target's distance, and the cone's edges
   *  from the side. A guide, not the game's. */
  private spreadOn() {
    const s = this.sim, w = s.setup.w, g = this.spreadGuide;
    for (const o of [...g.children]) this.drop(o);
    const deg = w && !s.item ? s.spreadNow() : 0;
    this.box.dataset.spread = deg.toFixed(2);
    if (!w || deg <= 0 || !this.on("spread")) return;
    const eye = s.eye(), f = new THREE.Vector3(...sub(s.aimAt(), eye)), l = f.length();
    f.normalize();
    const right = new THREE.Vector3(f.y, -f.x, 0).normalize(), up = new THREE.Vector3().crossVectors(right, f);
    const r = Math.max(1.5, Math.tan((Math.min(deg, 60) * Math.PI) / 180) * l), at = new THREE.Vector3(...eye).addScaledVector(f, l - 6);
    const ring = Array.from({ length: 65 }, (_, i) => at.clone().addScaledVector(right, Math.cos((i / 32) * Math.PI) * r).addScaledVector(up, Math.sin((i / 32) * Math.PI) * r));
    const mat = (opacity: number) => new THREE.LineBasicMaterial({ color: raw(0xfff2b0), transparent: true, opacity, depthTest: false });
    const line = new THREE.Line(new THREE.BufferGeometry().setFromPoints(ring), mat(0.75));
    line.renderOrder = 5;
    g.add(line);
    if (this.view !== "side") return;
    const m = new THREE.Vector3(...eye);
    g.add(new THREE.LineSegments(new THREE.BufferGeometry().setFromPoints([ring[16], ring[48], ring[0], ring[32]].flatMap((p) => [m, p])), mat(0.35)));
  }
  /** whether a layer is shown (layers.ts) */
  private on(l: Layer) {
    return isOn(this.sim.setup.cls ? "class" : "weapon", l);
  }
  /** a layer was switched */
  layersOn() {
    for (const o of this.set.children) if (o.userData.grid) o.visible = this.on("grid");
    this.ammo.hidden = !this.on("ammo");
    this.spreadOn();
    if (!this.on("circles") && this.auraGuide) {
      this.drop(this.auraGuide);
      this.auraGuide = null;
    }
    for (const [l, kinds] of [["numbers", /rg-(hit|head|kill|heal)/], ["labels", /rg-said/]] as [Layer, RegExp][])
      if (!this.on(l))
        this.nums = this.nums.filter((n) => {
          if (!kinds.test(n.el.className)) return true;
          this.putAway(n);
          return false;
        });
    if (!this.on("hits")) this.fx.noDecals();
    this.measureOn();
    this.box.dataset.layers = [...LAYERS, ...MEASURES].filter((l) => this.on(l)).join(" ");
    this.wake();
  }
  // ---- the measurements ------------------------------------------------------------------------------

  private marks = new THREE.Group();
  private says: { el: HTMLSpanElement; s: Say }[] = [];
  private read: HTMLPreElement | null = null;
  /** Draws the ones that are on again (a setting changed, or one was switched); off, nothing is kept. */
  private measureOn() {
    for (const o of [...this.marks.children]) this.drop(o);
    const some = MEASURES.filter((l) => this.on(l));
    if (!some.length) {
      this.says.forEach((x) => x.el.remove());
      this.says = [];
      this.read?.remove();
      this.read = null;
      delete this.box.dataset.says;
      return;
    }
    if (!this.marks.parent) this.root.add(this.marks);
    const { marks, says } = measure(this.sim, (l) => this.on(l), this.hooks.measure);
    for (const m of marks) {
      const o = new THREE.Line(new THREE.BufferGeometry().setFromPoints(m.pts.map((p) => new THREE.Vector3(...p))), new THREE.LineBasicMaterial({ color: raw(m.color), transparent: true, opacity: m.faint ? 0.4 : 0.9, depthTest: false, fog: false }));
      o.renderOrder = 6;
      o.userData.who = m.who;
      this.marks.add(o);
    }
    // (their elements are kept and their words changed: see `spare`)
    while (this.says.length > says.length) this.says.pop()!.el.remove();
    says.forEach((s, i) => {
      let x = this.says[i];
      if (!x) {
        const el = document.createElement("span");
        el.className = "rg-say";
        el.append("");
        this.over.append(el);
        this.says.push((x = { el, s }));
      }
      x.s = s;
      (x.el.firstChild as Text).data = s.text;
      x.el.style.color = `#${s.color.toString(16).padStart(6, "0")}`;
    });
    this.box.dataset.says = says.map((s) => s.text).join("|");
    if (this.on("readout") && !this.read) {
      this.read = document.createElement("pre");
      this.read.className = "rg-read";
      this.read.append("");
      this.over.append(this.read);
    } else if (!this.on("readout")) {
      this.read?.remove();
      this.read = null;
    }
  }
  private measureNow() {
    const s = this.sim;
    if (this.read) {
      const w = s.setup.w, kill = s.killedIn, wait = s.waitNow;
      const sp = Math.hypot(s.target.vel[0], s.target.vel[1]), fly = s.projs.find((p) => !p.gone && !p.stopped);
      const rows: [string, string | null][] = [
        ["shots", w && !s.item ? String(s.shots) : null],
        ["hits", w && !s.item ? `${s.landed} / ${Math.max(s.bullets, s.landed)}` : null],
        ["dealt", String(Math.round(s.dealt))],
        ["kill", kill == null ? null : kill.toFixed(2)],
        ["away", meters(len(sub(s.target.pos, s.me.pos)))],
        ["speed", fly ? String(Math.round(len(fly.vel))) : sp > 5 ? String(Math.round(sp)) : null],
        ["wait", wait == null ? null : `${Math.round(wait * 100)}%`],
      ];
      const t = rows.filter((r) => r[1] != null).map(([k, v]) => this.hooks.measure(`read.${k}`, { v: v! })).join("\n");
      const n = this.read.firstChild as Text;
      if (n.data !== t) n.data = t;
    }
    if (!this.says.length) return;
    for (const o of this.marks.children) if (o.userData.who) {
      const a = s.byId(o.userData.who);
      if (a) o.position.set(...a.pos);
    }
    // each word where it belongs, or the nearest free place under or over it; none there: not shown
    const taken: [number, number, number, number][] = this.read ? [[8, 48, 190, 48 + this.read.textContent!.split("\n").length * 18 + 8]] : [];
    const L = 18;
    for (const { el, s: w } of this.says) {
      const a = w.who ? s.byId(w.who) : null;
      const at = this.project(a ? add(a.pos, w.at) : w.at);
      const wide = w.text.length * 6.6 + 12;
      const x = Math.max(4, Math.min(this.w - wide - 4, w.left ? at.x - wide - 6 : at.x + 6));
      let y = 0, ok = at.ok;
      if (ok) {
        ok = false;
        for (const k of [0, -1, 1, -2, 2, -3, 3]) {
          y = Math.max(46, Math.min(this.h - 46, at.y + k * L)) - L / 2;
          if (taken.every((r) => x > r[2] || x + wide < r[0] || y > r[3] || y + L < r[1])) {
            ok = true;
            break;
          }
        }
      }
      if (ok) taken.push([x, y, x + wide, y + L]);
      if (el.hidden === ok) el.hidden = !ok;
      if (ok) el.style.transform = `translate(${x.toFixed(0)}px, ${y.toFixed(0)}px)`;
    }
  }

  /** a moment of the new stance, so it's seen */
  poke() {
    this.poseUntil = performance.now() + 2500;
    this.wake();
  }
  private poseUntil = 0;
  private bob = 0;
  /** rounds left, written straight into the layer over the picture (as React's, each shot drew the page
   *  beside it again: a 50 ms frame at the first one) */
  private ammo = document.createElement("span");
  private ammoText() {
    const s = this.sim, w = s.setup.w;
    const t = !w || s.item ? "" : s.reloading > s.t ? this.hooks.words("reload", Math.ceil((s.reloading - s.t) * 10) / 10) : more(w, "ammo_use") === "0" ? "∞" : `${s.ammo} / ${s.spare}`;
    const n = this.ammo.firstChild as Text;
    if (n.data !== t) n.data = t;
  }
  /** the wait for the next shot: a thin ring that fills around the aim (from the side there's no aim to be
   *  around: it hung in the air) */
  private ring = document.createElement("i");
  private ringNow() {
    const s = this.sim, k = this.view === "fp" && this.on("wait") ? s.waitNow : null;
    if (this.ring.hidden !== (k == null)) this.ring.hidden = k == null;
    if (k == null) return;
    this.ring.style.transform = `translate(${(this.w / 2).toFixed(1)}px, ${(this.h / 2).toFixed(1)}px) translate(-50%, -50%)`;
    this.ring.style.setProperty("--k", `${(k * 360).toFixed(0)}deg`);
  }
  private strideT = 0;

  // ---- a frame's places and poses -------------------------------------------------------------------

  private person(a: Actor): Person {
    let p = this.people.get(a.id);
    if (p) return p;
    const kit = a.role === "stock" ? this.kits.stock ?? this.kits.me : a.role === "me" ? this.kits.me ?? this.kits.target : this.kits.target ?? this.kits.me;
    const use = a.role === "extra" && a.team === "mine" ? this.kits.me ?? kit : kit;
    const fig = new Figure(use!);
    this.root.add(fig.group);
    const bar = document.createElement("div");
    bar.className = `rg-bar${a.team === "mine" ? " rg-mine" : ""}${a.role === "extra" ? " rg-extra" : ""}`;
    const fill = document.createElement("i"), txt = document.createElement("b");
    txt.append("");
    bar.append(fill, txt);
    this.over.append(bar);
    const gun = a.role === "me" && this.kits.gun ? new Figure(this.kits.gun) : null;
    if (gun) fig.group.add(gun.group);
    const tag = document.createElement("span");
    tag.append("");
    tag.className = "rg-tag";
    tag.hidden = true;
    this.over.append(tag);
    p = { fig, gun, bar, fill, hp: -1, tag, said: "" };
    this.people.set(a.id, p);
    return p;
  }

  /** the player model's sequence for what it's doing */
  private actorSeq(a: Actor, k: Kit): { seq: number | null; t: number; loop: boolean } {
    const t = this.sim.t;
    if (a.hp <= 0 && a.diedAt >= 0) return { seq: k.pick(5) ?? k.find(/^death|^die/i), t: t - a.diedAt, loop: false };
    if (!a.ground) return { seq: k.find(/^jump$/i) ?? k.pick(0), t: 0.35 + Math.max(0, t) % 0.4, loop: true };
    const sp = Math.hypot(a.vel[0], a.vel[1]);
    if (a.frozen > t) return { seq: k.pick(0), t: 0, loop: true };
    if (sp > 140) return { seq: k.pick(2) ?? k.pick(1), t: t * Math.min(1.6, sp / 250), loop: true };
    // (slowly: the same run, slower. A Counter-Strike model's own walk moves only its legs, its arms out)
    if (sp > 12 && (a.run || a.pace || (a.role === "target" && this.sim.strolls))) return { seq: k.pick(2) ?? k.pick(1), t: t * Math.max(0.35, sp / 250), loop: true };
    return { seq: k.pick(0) ?? k.find(/^idle/i), t, loop: true };
  }

  private project(p: V3): { x: number; y: number; ok: boolean } {
    const v = three(p).project(this.cam);
    return { x: ((v.x + 1) / 2) * this.w, y: ((1 - v.y) / 2) * this.h, ok: v.z < 1 && Math.abs(v.x) < 1.1 && Math.abs(v.y) < 1.2 };
  }

  /** returns whether something is still settling */
  private update(dt: number, real: number): boolean {
    const s = this.sim, t = s.t, fp = this.view === "fp" && !s.setup.cls;
    let moving = !this.calm && performance.now() < this.poseUntil;
    // the camera
    if (fp) {
      const eye = s.eye(), d = s.setup.w && !s.item ? s.aimDir() : ([1, 0, 0] as V3);
      const look = s.item ? add(eye, [100, 0, -22]) : add(eye, this.kicked([d[0], d[1], Math.max(-0.5, Math.min(0.35, d[2]))]), 100);
      // (walking: the view's own sway, at the weapon's walking speed)
      const sway = s.setup.stance === "moving" && !this.calm && (moving || s.busy);
      if (sway) this.bob += real * (s.walk / 250) * 9;
      const off: V3 = sway ? [0, Math.sin(this.bob) * 2.2, Math.abs(Math.cos(this.bob)) * 1.6] : [0, 0, 0];
      this.cam.position.copy(three(add(eye, off)));
      this.cam.lookAt(three(add(look, off, 0.5)));
      const want = ZOOM[Math.min(s.zoom, 2)];
      if (Math.abs(this.cam.fov - want) > 0.1) {
        this.cam.fov = want;
        this.cam.updateProjectionMatrix();
      }
    } else if (s.setup.cls) {
      if (this.turned || this.held) {
        // turned by hand: it goes along with the class, as near as it was put
        const k = 1 - Math.exp(-real * 5);
        const want = three(add(s.me.pos, [0, s.setup.alone ? 0 : 24, 34 + Math.min(10, s.me.pos[2] * 0.1)]));
        const delta = want.sub(this.follow).multiplyScalar(k);
        this.follow.add(delta);
        this.cam.position.add(delta);
        const arm = this.cam.position.clone().sub(this.follow), was = this.back;
        this.back += (this.rest() - this.back) * k;
        if (Math.abs(was - this.back) > 0.05) arm.multiplyScalar(this.back / was);
        this.cam.position.copy(this.follow).add(arm);
        if (delta.length() > 0.05 || Math.abs(this.rest() - this.back) > 1) moving = true;
      } else {
        // there before it starts, still while it goes on, and back a moment after
        if (this.shot && !s.busy) this.shot.over += real;
        if (this.shot && this.shot.over > 0.7) this.shot = null;
        const to = this.shot ?? this.restPose();
        const q = this.calm ? 1 : 1 - Math.exp(-real * (this.shot ? 9 : 4));
        this.follow.lerp(to.look, q);
        this.arm.lerp(to.dir, q).normalize();
        const was = this.back;
        this.back += (to.back - this.back) * q;
        this.cam.position.copy(this.follow).addScaledVector(this.arm, this.back * ARM);
        if (this.shot || this.follow.distanceTo(to.look) > 0.1 || this.arm.distanceTo(to.dir) > 0.002 || Math.abs(was - this.back) > 0.02) moving = true;
      }
      this.orbit.target.copy(this.follow);
      this.cam.lookAt(this.follow);
    }
    if (this.shake.amp > 0) {
      const k = (t - this.shake.at) / this.shake.life;
      if (k >= 1) this.shake.amp = 0;
      else if (fp || s.setup.cls) {
        const a = this.shake.amp * (1 - k) * 0.35;
        this.cam.position.add(new THREE.Vector3(Math.sin(t * 91) * a, Math.sin(t * 77) * a, Math.sin(t * 103) * a));
      }
      moving = true;
    }
    this.cam.updateMatrixWorld();

    // the players
    // (nobody yet while the player models load)
    for (const a of this.kits.me || this.kits.target ? s.actors : []) {
      const p = this.person(a), o = p.fig.group;
      const stance = a.role === "me" && s.setup.w && !s.item && a.hp > 0 && a.ground ? s.setup.stance : "still";
      o.position.set(a.pos[0], a.pos[1], a.pos[2] + (stance === "ducking" || s.low(a) ? DUCK_MID : stance === "air" ? MID + AIR : MID));
      // (a hit jolts the body back; the game blends its flinch over the walk, which alone looks odd)
      const jolt = a.hp > 0 && t - a.flinch < 0.25 ? Math.sin(((t - a.flinch) / 0.25) * Math.PI) * 0.22 : 0;
      o.rotation.set(0, -jolt, (a.yaw * Math.PI) / 180, "ZYX");
      o.visible = !(fp && a.role === "me") && !(a.role === "stock" && !this.on("stock")) && !(a.role === "target" && !!s.setup.cls && !this.targetShown()) && !(s.item && a.role === "target") && !(s.setup.alone && s.setup.cls && ((a.role === "stock" && !(s.busy && s.versus)) || (a.role === "extra" && !s.friend)));
      const k = p.fig.kit;
      const held =
        stance === "ducking" || (s.low(a) && a.hp > 0) ? { seq: k.find(/^crouch_?idle/i) ?? k.find(/^crouch/i), t, loop: true }
        : stance === "air" ? { seq: k.find(/^jump$/i) ?? k.find(/^jump/i), t: 0.45, loop: false }
        : stance === "moving" ? { seq: k.pick(2) ?? k.find(/^run/i), t: this.strideT, loop: true }
        : null;
      if (stance === "moving" && !this.calm) this.strideT += real * (s.walk / 250);
      const m = held?.seq != null ? { ...held, seq: held.seq } : this.actorSeq(a, k);
      p.fig.pose(m.seq, m.t, m.loop);
      // (one look at a time, as the game has it: a glow, else see-through, else slowed's pale glow)
      const shell = a.shell && a.shell.until > t ? a.shell.rgb : null;
      const chill = !shell && a.alpha >= 1 && a.chill && t >= a.chill.from && a.chill.until > t;
      p.fig.glow(this.on("glows") ? (shell ?? (chill ? SLOW_RGB : null)) : null);
      p.fig.fade(shell ? 1 : a.alpha);
      p.gun?.pose(0, 0, true, (n) => p.fig.bone(n));
      const at = this.project(add(a.pos, [0, 0, s.low(a) ? 58 : 84]));
      const show = this.on("bars") && o.visible && at.ok && (a.role !== "stock" || a.hp < a.max) && (a.role !== "me" || (a.hp < a.max && (s.busy || !s.setup.cls)) || !!s.item);
      if (p.bar.hidden === show) p.bar.hidden = !show;
      const tag = this.on("labels") && o.visible && at.ok && a.tag && t >= a.tag.from ? a.tag : null;
      if (p.tag.hidden === !!tag) p.tag.hidden = !tag;
      if (tag) {
        const said = this.hooks.tag(tag.key, tag.vars);
        if (p.said !== said) {
          (p.tag.firstChild as Text).data = p.said = said;
          p.tag.style.color = TAGS[tag.key] ?? "#ffe08a";
        }
        p.tag.style.transform = `translate(${Math.max(60, Math.min(this.w - 60, at.x)).toFixed(1)}px, ${Math.max(72, at.y - 17).toFixed(1)}px) translate(-50%, -100%)`;
      }
      if (show) {
        p.bar.style.transform = `translate(${Math.max(34, Math.min(this.w - 34, at.x)).toFixed(1)}px, ${Math.max(s.setup.cls ? 52 : 16, at.y).toFixed(1)}px) translate(-50%, -100%)`;
        const hp = Math.ceil(a.hp);
        if (p.hp !== hp) {
          p.hp = hp;
          p.fill.style.width = `${Math.max(0, Math.min(100, (a.hp / a.max) * 100))}%`;
          (p.bar.lastElementChild!.firstChild as Text).data = String(hp);
        }
      }
    }

    // the projectiles
    for (const p of s.projs) {
      let x = this.projs.get(p.id);
      if (!x) {
        x = this.makeProj(p);
        this.projs.set(p.id, x);
        if (this.on("path")) for (const f of p.trail) this.fx.trail(p.id, { rgb: [f.rgb[0] / 255, f.rgb[1] / 255, f.rgb[2] / 255], width: f.size, life: f.life, alpha: f.bright / 255 });
        if (p.glow && this.on("path")) this.fx.trail(p.id, { rgb: p.w.projectile === "plasma" ? [0.31, 0.78, 1] : [0.86, 0.78, 0.63], width: 3, life: 0.8, alpha: 0.7 });
      }
      x.o.position.set(...p.pos);
      const spin = Number(more(p.w, "proj_spin")) || 0;
      if (spin) {
        x.spin += spin * dt * (Math.PI / 180) * (p.stopped ? 0 : 1);
        x.o.rotation.set(0, 0, x.spin);
      } else if (!p.stopped && len(p.vel) > 1) x.o.rotation.set(0, -Math.atan2(p.vel[2], Math.hypot(p.vel[0], p.vel[1])), Math.atan2(p.vel[1], p.vel[0]), "ZYX");
    }
    for (const [id, x] of this.projs)
      if (!s.projs.some((p) => p.id === id && !p.gone)) {
        x.fig ? x.fig.dispose() : this.drop(x.o);
        this.projs.delete(id);
      }

    // an item on the floor
    if (s.item && this.kits.item) {
      this.itemFig ??= new Figure(this.kits.item);
      if (!this.itemFig.group.parent) this.root.add(this.itemFig.group);
      this.itemFig.group.position.set(...s.item.pos);
      this.itemFig.group.visible = s.item.taken < 0;
      this.itemFig.pose(0, 0, true);
    } else if (this.itemFig) this.itemFig.group.visible = false;

    // guides: blasts, and an aura's reach
    this.guides = this.guides.filter((g) => {
      if (g.until > t) return true;
      this.drop(g.o);
      return false;
    });
    const au = s.aura && s.aura.until > t && this.on("circles") ? s.aura : null;
    if (au && !this.auraGuide) {
      const g = new THREE.BufferGeometry().setFromPoints(Array.from({ length: 65 }, (_, i) => new THREE.Vector3(Math.cos((i / 32) * Math.PI), Math.sin((i / 32) * Math.PI), 0)));
      this.auraGuide = new THREE.Line(g, new THREE.LineDashedMaterial({ color: raw(au.hps >= 0 ? cvdHex("heal", 0x7be08a) : cvdHex("hurt", 0xff8060)), dashSize: au.hps >= 0 || !cvdOn() ? 0.06 : 0.025, gapSize: au.hps >= 0 || !cvdOn() ? 0.04 : 0.025 }));
      this.auraGuide.computeLineDistances();
      this.root.add(this.auraGuide);
    }
    if (!au && this.auraGuide) {
      this.drop(this.auraGuide);
      this.auraGuide = null;
    }
    if (au) {
      this.auraGuide!.position.set(s.me.pos[0], s.me.pos[1], s.me.pos[2] + 1);
      this.auraGuide!.scale.set(au.r, au.r, 1);
    }

    // the effects
    const e = this.cam.position;
    this.fx.update(t, dt, [e.x, -e.z, e.y], (id) => s.projs.find((p) => p.id === id && !p.gone)?.pos ?? null);

    // numbers: up and gone in 1.2 seconds
    this.nums = this.nums.filter((n) => {
      const age = t - n.born;
      if (age > 1.2 || age < 0) {
        this.putAway(n);
        return false;
      }
      const at = this.project(add(n.at, [0, 0, 6]));
      if (n.el.hidden === at.ok) n.el.hidden = !at.ok;
      n.el.style.transform = `translate(${(at.x + n.dx).toFixed(1)}px, ${(at.y - (this.calm ? 22 : 22 + age * 26)).toFixed(1)}px) translate(-50%, -100%)`;
      n.el.style.opacity = String(Math.min(1, (1.2 - age) * 3));
      return true;
    });

    // the hands
    if (this.kits.view && !this.viewFig) {
      this.viewFig = new Figure(this.kits.view);
      this.handRoot.add(this.viewFig.group);
      // (read before they're needed)
      for (const m of ["shoot", "reload", "draw"] as const) this.kits.view.anim(this.handSeq(m));
      for (const k of [this.kits.target, this.kits.me]) for (const i of [0, 1, 2, 5]) k?.anim(k.pick(i));
      this.kits.me?.anim(this.kits.me.find(/^jump$/i));
    }
    if (this.viewFig) {
      if (this.handMove) {
        const a = this.kits.view!.anim(this.handMove.seq);
        const age = t - this.handMove.at;
        if (a && age * (a.fps || 30) >= a.frames - 1) this.handMove = null;
        else if (!a && age > 1) this.handMove = null;
        else this.viewFig.pose(this.handMove.seq, age, false);
      }
      if (!this.handMove) this.viewFig.pose(this.handSeq("idle") ?? 0, 0, true);
    }
    return moving;
  }

  private kicked(d: V3): V3 {
    const p = Math.asin(d[2]) + (this.sim.kick * Math.PI) / 180, h = Math.hypot(d[0], d[1]) || 1;
    return [(d[0] / h) * Math.cos(p), (d[1] / h) * Math.cos(p), Math.sin(p)];
  }
  /** a class's range shows the enemy only while something reaches for one */
  private targetShown() {
    return this.sim.target.pos[0] !== this.sim.target.home[0] || this.sim.target.hp < this.sim.target.max || !!this.sim.target.tag || (this.sim.busy && !this.sim.setup.alone);
  }

  private makeProj(p: Proj): { o: THREE.Object3D; fig?: Figure; spin: number } {
    const file = p.w.proj_model.trim() || "models/rpgrocket.mdl";
    if (/\.spr$/i.test(file)) {
      const sheet = this.fx.sheet(file);
      const s = new THREE.Sprite(new THREE.SpriteMaterial({ map: sheet.frames[0], blending: THREE.AdditiveBlending, transparent: true, depthWrite: false }));
      const im = sheet.frames[0].image as { width: number; height: number };
      s.scale.set(sheet.real ? im.width * 0.5 : 14, sheet.real ? im.height * 0.5 : 14, 1);
      // (its material only: the sprite's shape is three's own, shared)
      s.geometry = s.geometry.clone();
      this.root.add(s);
      return { o: s, spin: 0 };
    }
    const kit = this.kits.proj.get(file);
    if (kit) {
      const fig = new Figure(kit);
      fig.pose(0, 0, true);
      this.root.add(fig.group);
      return { o: fig.group, fig, spin: 0 };
    }
    const m = new THREE.Mesh(new THREE.SphereGeometry(3, 12, 8), new THREE.MeshLambertMaterial({ color: raw(0x9aa08c) }));
    this.root.add(m);
    return { o: m, spin: 0 };
  }

  /** What the first shot needs, made ready while nothing happens: the effects' shaders and textures,
   *  the models' animations (making them at the shot froze it for a tenth of a second). */
  private warm() {
    if (this.sim.busy || this.fx.busy) return;
    const key = `${this.fx.ready}|${!!this.kits.me}|${!!this.kits.view}|${[...this.kits.proj.values()].filter(Boolean).length}`;
    if (key === this.warmed) return;
    this.warmed = key;
    for (const k of [this.kits.target, this.kits.me]) for (const i of [0, 1, 2, 5]) k?.anim(k.pick(i));
    this.kits.me?.anim(this.kits.me.find(/^jump$/i));
    // (a projectile drawn once, far below the floor)
    const figs = [...this.kits.proj.values()].flatMap((k) => (k ? [new Figure(k)] : []));
    for (const f of figs) {
      f.group.position.set(0, 0, -9000);
      this.root.add(f.group);
    }
    this.fx.warm(this.gl, () => this.gl.compile(this.scene, this.cam));
    for (const k of this.kits.proj.values()) k?.textures.forEach((t) => t.image && this.gl.initTexture(t));
    figs.forEach((f) => f.dispose());
  }

  private render() {
    const { gl, w, h } = this;
    gl.setViewport(0, 0, w, h);
    gl.clear();
    gl.render(this.scene, this.cam);
    if (this.view === "fp" && this.viewFig && !this.sim.item && this.sim.zoom < 1) {
      gl.clearDepth();
      gl.render(this.hands, this.handCam);
    }
    // the target close up, in the corner
    if (this.inset && this.sim.target && this.on("inset")) {
      const iw = Math.round(Math.min(150, w * 0.26)), ih = Math.round(iw * 1.15);
      const t = this.sim.target.pos;
      this.close.aspect = iw / ih;
      this.close.position.copy(three([t[0] - 150, t[1] - 70, t[2] + 62]));
      this.close.lookAt(three([t[0], t[1], t[2] + 38]));
      this.close.updateProjectionMatrix();
      gl.setScissorTest(true);
      // top right in first person (the gun is below), bottom right from the side
      const x = w - iw - 10, y = this.view === "fp" ? h - ih - 44 : 34;
      gl.setScissor(x, y, iw, ih);
      gl.setViewport(x, y, iw, ih);
      gl.clear();
      gl.render(this.scene, this.close);
      gl.setScissorTest(false);
    }
  }

  dispose() {
    this.gone = true;
    this.stop();
    this.offs.forEach((f) => f());
    this.watch.disconnect();
    this.sized.disconnect();
    this.orbit.dispose();
    for (const p of this.people.values()) this.dropPerson(p);
    for (const p of this.projs.values()) p.fig ? p.fig.dispose() : this.drop(p.o);
    this.guides.forEach((g) => this.drop(g.o));
    if (this.auraGuide) this.drop(this.auraGuide);
    this.drop(this.spreadGuide);
    this.drop(this.marks);
    for (const o of [...this.set.children]) this.drop(o);
    this.drop(this.kept);
    this.viewFig?.dispose();
    this.itemFig?.dispose();
    this.fx.dispose();
    this.over.replaceChildren();
    this.gl.dispose();
    // (the context goes now: a browser only keeps a few)
    this.gl.forceContextLoss();
  }
}
