// The Team tab's stage in 3D (loaded with three when the tab is shown): the five in one canvas,
// standing in a row in front of a cinder-block wall with the clan's name and spray painted on
// it, crates at the sides, lit from above. The wall, floor and crates use textures from the
// player's own Half-Life files when they're there (halflife.wad, read through the assets
// routes at run time; nothing is shipped), else an original procedural wall. The page puts its
// own buttons over the figures (clicks, focus, labels): this only draws, and says where each
// head is for the relationship lines. After a swap the two walk to their new places (one off
// the bench walks in from the side); the heads are said again once they stand.
import { useEffect, useRef } from "react";
import * as THREE from "three";
import { wadTextureUrl } from "../tools/assets/assetsApi";
import { crestFile, type Logo } from "./art";
import { canDraw, lights, makeFigure, raw, type Figure } from "./models3d";

export type StagePerson = { id: string; model: string; gun: string; x: number; front: boolean };
export type Heads = Record<string, { x: number; y: number }>;
type Props = {
  people: StagePerson[];
  game: string;
  name: string;
  logo: Logo;
  tag: string;
  paint: string;
  selected: string | null;
  hover: string | null;
  /** while swapping: who's being swapped and where the drop would land (lit), who can't be
   *  picked (dimmed) */
  marked: string[];
  dimmed: string[];
  /** the figures' height on screen (CSS px) and how far their feet stand above the bottom */
  tall: number;
  feet: number;
  /** where each drawn head is (CSS px in the stage), and which people couldn't be drawn */
  onHeads: (h: Heads, missing: string[]) => void;
  /** 3D can't draw here at all */
  onFail: () => void;
};

const HL = "halflife.wad";
const FOV = 18;
const WALL = 46;

function img(src: string): Promise<HTMLImageElement | null> {
  return new Promise((done) => {
    const i = new Image();
    i.crossOrigin = "anonymous";
    i.onload = () => done(i.naturalWidth > 0 ? i : null);
    i.onerror = () => done(null);
    i.src = src;
  });
}

/** an original cinder-block wall, for when the game's textures aren't there */
function blocks(w: number, h: number) {
  const cv = document.createElement("canvas");
  cv.width = w;
  cv.height = h;
  const g = cv.getContext("2d")!;
  g.fillStyle = "#8d8a74";
  g.fillRect(0, 0, w, h);
  const bw = 64, bh = 32;
  for (let y = 0, r = 0; y < h; y += bh, r++) {
    for (let x = r % 2 ? -bw / 2 : 0; x < w; x += bw) {
      const v = 128 + ((Math.sin(x * 12.9 + y * 78.2) * 43758.5) % 1) * 18;
      g.fillStyle = `rgb(${v},${v - 4},${v - 22})`;
      g.fillRect(x + 2, y + 2, bw - 4, bh - 4);
    }
  }
  return cv;
}

/** The wall as one picture the size of the view: the blocks tinted warm, the clan's name in
 *  stencil paint with a rough edge, and its spray */
async function wallPicture(w: number, h: number, name: string, color: string, logo: Logo, tag: string) {
  const cv = document.createElement("canvas");
  cv.width = w;
  cv.height = h;
  const g = cv.getContext("2d")!;
  const tile = await img(wadTextureUrl("valve", HL, "c1a3wall05"));
  const src: CanvasImageSource = tile ?? blocks(256, 256);
  const s = (h / 496) * 1.6;
  const pat = g.createPattern(src, "repeat")!;
  pat.setTransform(new DOMMatrix().scale(s, s));
  g.fillStyle = pat;
  g.fillRect(0, 0, w, h);
  // (warm paint over the grey blocks: the basement's yellow)
  g.globalCompositeOperation = "multiply";
  g.fillStyle = "#e1c98a";
  g.fillRect(0, 0, w, h);
  g.globalCompositeOperation = "source-over";
  // the name, sized to fit as the mockup's .paint (170px on a 496px stage, centred, 9.5% down)
  const font = "Big Shoulders Stencil Display";
  await document.fonts?.load(`800 100px "${font}"`).catch(() => null);
  let size = h * (170 / 496);
  g.font = `800 ${size}px "${font}", Impact, sans-serif`;
  const fit = w * 0.84;
  const tw = g.measureText(name).width;
  if (tw > fit) {
    size *= fit / tw;
    g.font = `800 ${size}px "${font}", Impact, sans-serif`;
  }
  const paint = document.createElement("canvas");
  paint.width = w;
  paint.height = h;
  const p = paint.getContext("2d")!;
  p.font = g.font;
  p.textAlign = "center";
  p.textBaseline = "top";
  p.fillStyle = color;
  const narrow = w / h < 1.6;
  // the spray: the crest, tilted, top left (as .team .spray)
  const crest = await img(`data:image/svg+xml;charset=utf-8,${encodeURIComponent(crestFile(logo, tag, 256))}`);
  if (crest && !narrow) {
    const cs = h * 0.22;
    p.save();
    p.translate(w * 0.045 + cs / 2, h * 0.07 + cs / 2);
    p.rotate((-7 * Math.PI) / 180);
    p.globalAlpha = 0.85;
    p.drawImage(crest, -cs / 2, -cs / 2, cs, cs);
    p.restore();
  }
  p.fillText(name, w / 2, h * (narrow ? 0.04 : 0.095) - size * 0.05);
  // a rough, sprayed edge: speckles out of the paint
  p.globalCompositeOperation = "destination-out";
  let seed = 7;
  const rnd = () => ((seed = (seed * 16807) % 2147483647) / 2147483647);
  const dots = Math.round((w * h) / 90);
  for (let i = 0; i < dots; i++) {
    p.globalAlpha = 0.25 + rnd() * 0.6;
    p.fillRect(rnd() * w, rnd() * h, 1 + rnd() * 2.2, 1 + rnd() * 2.2);
  }
  g.globalAlpha = 0.86;
  g.drawImage(paint, 0, 0);
  g.globalAlpha = 1;
  const t = new THREE.CanvasTexture(cv);
  t.anisotropy = 4;
  return t;
}

async function texture(tex: string, repeat: [number, number], fallback: () => HTMLCanvasElement) {
  const i = await img(wadTextureUrl("valve", HL, tex));
  const t = i ? new THREE.Texture(i) : new THREE.CanvasTexture(fallback());
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.repeat.set(...repeat);
  t.anisotropy = 4;
  t.needsUpdate = true;
  return t;
}

function plain(color: string) {
  return () => {
    const cv = document.createElement("canvas");
    cv.width = cv.height = 64;
    const g = cv.getContext("2d")!;
    g.fillStyle = color;
    g.fillRect(0, 0, 64, 64);
    g.strokeStyle = "rgba(0,0,0,.45)";
    g.lineWidth = 4;
    g.strokeRect(2, 2, 60, 60);
    return cv;
  };
}

/** a soft round shadow for under the feet */
function blob() {
  const cv = document.createElement("canvas");
  cv.width = cv.height = 64;
  const g = cv.getContext("2d")!;
  const r = g.createRadialGradient(32, 32, 0, 32, 32, 32);
  r.addColorStop(0, "rgba(0,0,0,.75)");
  r.addColorStop(1, "rgba(0,0,0,0)");
  g.fillStyle = r;
  g.fillRect(0, 0, 64, 64);
  return new THREE.CanvasTexture(cv);
}

type Ctx = {
  figs: Map<string, Figure>;
  shadows: Map<string, THREE.Mesh>;
  row: THREE.Group;
  shadowTex: THREE.Texture;
  /** `from`: where the figures stood before a change, for them to walk from there */
  layout: (from?: Map<string, THREE.Vector3>) => void;
  relayout: () => void;
  draw: () => void;
};

export default function Lineup3D(p: Props) {
  const box = useRef<HTMLDivElement>(null);
  const canvas = useRef<HTMLCanvasElement>(null);
  const live = useRef<Ctx | null>(null);
  const latest = useRef(p);
  latest.current = p;
  const peopleKey = p.people.map((x) => `${x.id}:${x.model}:${x.gun}:${x.x}:${x.front}`).join(",");

  // the room: renderer, wall, floor, crates, lights (kept while the people change)
  useEffect(() => {
    const el = canvas.current, host = box.current;
    if (!el || !host) return;
    if (!canDraw()) {
      latest.current.onFail();
      return;
    }
    let gone = false;
    let renderer: THREE.WebGLRenderer;
    try {
      renderer = new THREE.WebGLRenderer({ canvas: el, antialias: true, alpha: false, preserveDrawingBuffer: true });
    } catch {
      latest.current.onFail();
      return;
    }
    renderer.outputColorSpace = THREE.LinearSRGBColorSpace;
    renderer.toneMapping = THREE.NoToneMapping;
    renderer.setPixelRatio(Math.min(2, window.devicePixelRatio || 1));
    const scene = new THREE.Scene();
    scene.background = raw(0x23281c);
    lights(scene);
    // a pool of warm light on the wall behind the middle
    const spot = new THREE.SpotLight(raw(0xffe2a6), 3.2, 0, 0.62, 0.75, 0);
    scene.add(spot, spot.target);
    const cam = new THREE.PerspectiveCamera(FOV, 1, 1, 5000);
    const wallMat = new THREE.MeshLambertMaterial({ color: raw(0xffffff) });
    const wall = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), wallMat);
    wall.visible = false;
    scene.add(wall);
    const floorMat = new THREE.MeshLambertMaterial({ color: raw(0x6f6a58) });
    const floor = new THREE.Mesh(new THREE.PlaneGeometry(1, 1), floorMat);
    floor.rotation.x = -Math.PI / 2;
    scene.add(floor);
    const crateMat = new THREE.MeshLambertMaterial({ color: raw(0x9c8a6e) });
    const crates = new THREE.Group();
    scene.add(crates);
    const shadowTex = blob();
    const row = new THREE.Group();
    scene.add(row);
    const figs = new Map<string, Figure>();
    const shadows = new Map<string, THREE.Mesh>();
    let size = { w: 0, h: 0 };
    let wallKey = "";
    const heads = () => {
      const out: Heads = {};
      const v = new THREE.Vector3();
      for (const [id, f] of figs) {
        f.group.updateWorldMatrix(true, false);
        v.copy(f.head).applyMatrix4(f.group.matrixWorld).project(cam);
        out[id] = { x: ((v.x + 1) / 2) * size.w, y: ((1 - v.y) / 2) * size.h };
      }
      return out;
    };
    // (drawn on the next frame: several changes at once draw once)
    let frame = 0;
    const draw = () => {
      if (!frame) frame = requestAnimationFrame(paint);
    };
    const paint = () => {
      frame = 0;
      if (gone || !size.w) return;
      const q = latest.current;
      for (const [id, f] of figs) {
        const lit = q.selected === id || q.marked.includes(id);
        f.glow(lit);
        f.tint(q.dimmed.includes(id) ? 0.42 : q.hover === id ? 1.12 : lit ? 1.08 : 1);
      }
      renderer.render(scene, cam);
    };
    // lays the scene out for the stage's size: units per pixel from the figures' height, the
    // camera so the feet stand `feet` px above the bottom, the wall filling the view behind
    let walk = 0;
    const layout = (from?: Map<string, THREE.Vector3>) => {
      const w = host.clientWidth, h = host.clientHeight;
      if (!w || !h || gone) return;
      cancelAnimationFrame(walk);
      walk = 0;
      size = { w, h };
      renderer.setSize(w, h, false);
      const q = latest.current;
      const upp = 72 / (q.tall * 0.93);
      const visH = h * upp;
      const D = visH / 2 / Math.tan((FOV * Math.PI) / 360);
      const camY = (h / 2 - q.feet) * upp;
      cam.aspect = w / h;
      cam.position.set(0, camY, D);
      cam.lookAt(0, camY, 0);
      cam.updateProjectionMatrix();
      const k = (D + WALL) / D;
      wall.scale.set(w * upp * k, visH * k, 1);
      wall.position.set(0, camY, -WALL);
      floor.scale.set(w * upp * 2, D + WALL, 1);
      floor.position.set(0, 0.02, (D - WALL) / 2);
      spot.position.set(0, camY + visH * 0.9, D * 0.35);
      spot.target.position.set(0, camY * 0.6, -WALL);
      const moves: { holder: THREE.Object3D; shadow?: THREE.Mesh; a: THREE.Vector3; b: THREE.Vector3 }[] = [];
      const still = !from || matchMedia("(prefers-reduced-motion: reduce)").matches;
      for (const pp of q.people) {
        const f = figs.get(pp.id);
        const b = new THREE.Vector3((pp.x - 0.5) * w * upp, 0, pp.front ? 10 : 0);
        const s = shadows.get(pp.id);
        if (!f) continue;
        // (someone new comes in from the nearer side, off the edge of the view)
        const a = still ? b : (from?.get(pp.id) ?? new THREE.Vector3(Math.sign(b.x || 1) * ((w / 2) * upp + 40), 0, b.z));
        if (a.distanceTo(b) > 0.5) moves.push({ holder: f.group.parent!, shadow: s, a, b });
        f.group.parent!.position.copy(still ? b : a);
        s?.position.set(f.group.parent!.position.x, 0.05, f.group.parent!.position.z);
      }
      // crates: two stacked at the left edge and a small one, two at the right, against the wall
      crates.children.forEach((m) => (m as THREE.Mesh).geometry.dispose());
      crates.clear();
      const edge = (w / 2) * upp * k * 0.96;
      const c = 34;
      const put = (x: number, y: number, z: number, s: number) => {
        const m = new THREE.Mesh(new THREE.BoxGeometry(s, s, s), crateMat);
        m.position.set(x, y + s / 2, z);
        crates.add(m);
      };
      put(-edge + c * 0.3, 0, -WALL + c / 2 + 2, c);
      put(-edge + c * 0.15, c, -WALL + c / 2 + 2, c * 0.9);
      put(-edge + c * 1.3, 0, -WALL + c / 2 + 6, c * 0.8);
      put(edge - c * 0.4, 0, -WALL + c / 2 + 2, c);
      put(edge - c * 0.2, c, -WALL + c / 2 + 2, c * 0.85);
      const key = `${w}x${h}:${q.name}:${q.paint}:${q.tag}:${JSON.stringify(q.logo)}`;
      if (key !== wallKey) {
        wallKey = key;
        const dpr = Math.min(2, window.devicePixelRatio || 1);
        void wallPicture(Math.round(w * dpr), Math.round(h * dpr), q.name, q.paint, q.logo, q.tag).then((t) => {
          if (gone || key !== wallKey) return t.dispose();
          wallMat.map?.dispose();
          wallMat.map = t;
          wallMat.needsUpdate = true;
          wall.visible = true;
          draw();
          report();
        }, () => {
          wall.visible = true;
          report();
        });
      }
      paint();
      if (!moves.length) return report();
      // the walk: eased, the one going right passes in front, the one going left behind
      const t0 = performance.now();
      const step = (now: number) => {
        const k = Math.min(1, (now - t0) / 560);
        const e = 1 - Math.pow(1 - k, 3);
        for (const m of moves) {
          m.holder.position.lerpVectors(m.a, m.b, e);
          m.holder.position.z += Math.sin(Math.PI * e) * (m.b.x > m.a.x ? 26 : -22);
          m.shadow?.position.set(m.holder.position.x, 0.05, m.holder.position.z);
        }
        paint();
        if (k < 1) walk = requestAnimationFrame(step);
        else {
          walk = 0;
          report();
        }
      };
      walk = requestAnimationFrame(step);
    };
    // (the page hears where the heads are once the people and the wall are in)
    let peopleIn = false;
    const report = () => {
      if (!peopleIn || !wall.visible) return;
      const q = latest.current;
      q.onHeads(heads(), q.people.filter((x) => !figs.has(x.id)).map((x) => x.id));
    };
    live.current = {
      figs,
      shadows,
      row,
      shadowTex,
      draw,
      relayout: () => layout(),
      layout: (from) => {
        peopleIn = true;
        layout(from);
      },
    };
    // the floor and crates from the game's files (or plain ones)
    void Promise.all([texture("crete4_flr01", [8, 4], plain("#5d594a")), texture("crate02", [1, 1], plain("#8a6a3c"))]).then(([fl, cr]) => {
      if (gone) return (fl.dispose(), cr.dispose());
      floorMat.map = fl;
      floorMat.needsUpdate = true;
      crateMat.map = cr;
      crateMat.color = raw(0xc8b89a);
      crateMat.needsUpdate = true;
      draw();
    });
    const ro = new ResizeObserver(() => layout());
    ro.observe(host);
    layout();
    return () => {
      gone = true;
      cancelAnimationFrame(frame);
      cancelAnimationFrame(walk);
      ro.disconnect();
      live.current = null;
      figs.forEach((f) => f.dispose());
      shadows.forEach((s) => (s.geometry.dispose(), (s.material as THREE.Material).dispose()));
      crates.children.forEach((m) => (m as THREE.Mesh).geometry.dispose());
      [wallMat, floorMat, crateMat].forEach((m) => (m.map?.dispose(), m.dispose()));
      shadowTex.dispose();
      wall.geometry.dispose();
      floor.geometry.dispose();
      renderer.dispose();
    };
  }, [p.game]); // eslint-disable-line react-hooks/exhaustive-deps

  // a new size for the figures (the phone's, a narrower window's): the same scene, laid out again
  useEffect(() => {
    live.current?.relayout();
  }, [p.tall, p.feet]);

  // the five: built, then put in place of the last ones all at once (no empty stage between)
  useEffect(() => {
    const ctx = live.current;
    if (!ctx) return;
    let gone = false;
    const people = latest.current.people;
    void Promise.all(people.map((pp) => makeFigure(pp.model, latest.current.game, pp.gun).catch(() => null))).then((made) => {
      if (gone || live.current !== ctx) return made.forEach((f) => f?.dispose());
      // (where everyone stood, for the walk to the new places; nothing on the first build)
      const was = new Map([...ctx.figs].map(([id, f]) => [id, f.group.parent!.position.clone()]));
      ctx.figs.forEach((f) => f.dispose());
      ctx.figs.clear();
      ctx.shadows.forEach((s) => (s.removeFromParent(), s.geometry.dispose(), (s.material as THREE.Material).dispose()));
      ctx.shadows.clear();
      ctx.row.clear();
      made.forEach((f, i) => {
        if (!f) return;
        const pp = people[i];
        f.group.rotation.set(-Math.PI / 2, 0, 0);
        f.group.position.set(0, -f.feet, 0);
        const holder = new THREE.Group();
        // (facing the camera, turned a little toward the middle)
        holder.rotation.y = -Math.PI / 2 + (0.5 - pp.x) * 0.9;
        holder.add(f.group);
        ctx.row.add(holder);
        ctx.figs.set(pp.id, f);
        const sh = new THREE.Mesh(new THREE.PlaneGeometry(44, 22), new THREE.MeshBasicMaterial({ map: ctx.shadowTex, transparent: true, depthWrite: false }));
        sh.rotation.x = -Math.PI / 2;
        ctx.row.add(sh);
        ctx.shadows.set(pp.id, sh);
      });
      ctx.layout(was.size ? was : undefined);
    });
    return () => {
      gone = true;
    };
  }, [peopleKey, p.game]); // eslint-disable-line react-hooks/exhaustive-deps

  // selection and hover without a new scene
  useEffect(() => {
    live.current?.draw();
  }, [p.selected, p.hover, p.marked.join(","), p.dimmed.join(",")]); // eslint-disable-line react-hooks/exhaustive-deps

  return (
    <div ref={box} className="team-3d">
      <canvas ref={canvas} aria-hidden="true" data-testid="team-canvas" />
    </div>
  );
}
