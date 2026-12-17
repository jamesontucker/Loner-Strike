// 2.0 (editor parity with Hammer 3.5 and J.A.C.K.): what the editor's views draw on top of the
// brushes and entity boxes:
// - sprites as their real picture (env_sprite, env_glow, cycler_sprite and any FGD class with
//   sprite() or iconsprite()), blended by the entity's render mode, instead of a colored glow;
// - decals (infodecal) on the surface they land on, at the size the game draws them;
// - the sky box: on the map's sky faces and behind everything in the 3D view (View > Sky box).
// The Decal tool's click lives here too.

import { Billboard } from "@react-three/drei";
import { useFrame, useThree } from "@react-three/fiber";
import { useEffect, useMemo, useState } from "react";
import { create } from "zustand";
import * as THREE from "three";
import type { Vec3 } from "../viewer/coords";
import type { MapMaterials } from "../viewer/materials";
import { loadSky, renderOf, SkyMaterial } from "../viewer/gameLook";
import { spriteInfo, spriteUrl, type SpriteInfo } from "./contentApi";
import type { DocEntity } from "./editorApi";
import { fgdNow, useFgd } from "./fgd";
import { useP5 } from "./p5store";
import { redrawAll } from "./paneRedraw";
import { decalsByName, decalUrl, placeDecal, SKY_SIDES, skyUrl, useDecal, useSkyView, type Decal } from "./parityApi";
import { keyOf, originOf, useEditor, type BrushGeo } from "./store";
import { tr } from "../../../i18n";

// ---- sprites --------------------------------------------------------------------------------

const FOLDERS = ["project", "cstrike", "cstrike_downloads", "czero", "valve"];

/** The sprite a point entity shows (null: none): its own .spr model key (env_sprite, env_glow,
 *  cycler_sprite, or a class whose FGD says sprite()), else its FGD's sprite("...") or
 *  iconsprite("..."). */
export function spriteOf(e: DocEntity): string | null {
  const own = keyOf(e.keys, "model")?.trim().replace(/\\/g, "/").replace(/^\/+/, "");
  const ok = (p: string | undefined | null) => !!p && /\.spr$/i.test(p) && !p.includes("..") && !p.includes(":");
  const def = fgdNow()?.get(e.classname);
  if (ok(own) && (/^(env_sprite|env_glow|cycler_sprite)$/.test(e.classname) || def?.sprite != null)) return own!;
  if (def?.sprite && ok(def.sprite)) return def.sprite;
  if (def?.iconsprite && ok(def.iconsprite)) return def.iconsprite;
  return null;
}

type Loaded = { item: { folder: string; path: string }; info: SpriteInfo; tex: THREE.Texture };
const spriteCache = new Map<string, Promise<Loaded | null>>();
/** Which sprites have loaded (EntityBatch hides an entity's box behind its sprite once it has). */
export const useSprites = create<{ ok: Set<string> }>(() => ({ ok: new Set() }));
const texLoader = new THREE.TextureLoader();

function loadSprite(path: string): Promise<Loaded | null> {
  const key = path.toLowerCase();
  let p = spriteCache.get(key);
  if (!p) {
    p = (async () => {
      for (const folder of FOLDERS) {
        const item = { folder, path };
        try {
          const info = await spriteInfo(item);
          if (info.error || !info.width) continue;
          const tex = await texLoader.loadAsync(spriteUrl(item, 0));
          tex.colorSpace = THREE.NoColorSpace;
          tex.magFilter = THREE.LinearFilter;
          const ok = new Set(useSprites.getState().ok);
          ok.add(key);
          useSprites.setState({ ok });
          return { item, info, tex };
        } catch {
          /* the next folder */
        }
      }
      return null;
    })();
    spriteCache.set(key, p);
  }
  return p;
}

/** How the game blends a sprite: by the entity's render mode, else the sprite's own format. */
function spriteLook(e: DocEntity, info: SpriteInfo) {
  const r = renderOf(Object.fromEntries(e.keys));
  const additive = r.mode === 3 || r.mode === 5 || (r.mode === 0 && info.format === "additive");
  const amt = r.mode === 0 || r.mode === 4 ? 1 : Math.max(0, Math.min(1, r.amt / 255));
  // (the see-through modes take the entity's Tint color, as env_sprite's colored glows do; 0 0 0 is no tint)
  const tinted = r.mode !== 0 && r.mode !== 4 && r.colour.some((c) => c > 0);
  const tint = tinted ? new THREE.Color(r.colour[0] / 255, r.colour[1] / 255, r.colour[2] / 255) : new THREE.Color(1, 1, 1);
  const cut = r.mode === 4 || info.format === "alphatest";
  return { additive, amt, tint, cut, hidden: r.mode !== 0 && r.amt <= 0 };
}

function SpriteMesh({ e, path }: { e: DocEntity; path: string }) {
  const [got, setGot] = useState<Loaded | null>(null);
  const invalidate = useThree((s) => s.invalidate);
  useEffect(() => {
    let live = true;
    void loadSprite(path).then((g) => {
      if (!live) return;
      setGot(g);
      invalidate();
      redrawAll();
    });
    return () => {
      live = false;
    };
  }, [path, invalidate]);
  const o = originOf(e.keys);
  if (!got || !o) return null;
  const look = spriteLook(e, got.info);
  if (look.hidden) return null;
  const scale = Math.max(0.05, Math.min(16, Number(keyOf(e.keys, "scale") ?? 1) || 1));
  const icon = !keyOf(e.keys, "model")?.toLowerCase().endsWith(".spr") && fgdNow()?.get(e.classname)?.iconsprite != null;
  const [w, h] = [got.info.width * (icon ? 0.25 : scale), got.info.height * (icon ? 0.25 : scale)];
  return (
    <group position={o}>
      <Billboard>
        <mesh raycast={() => null} renderOrder={4}>
          <planeGeometry args={[w, h]} />
          <meshBasicMaterial map={got.tex} color={look.tint} transparent={!look.cut || look.amt < 1} opacity={look.amt} alphaTest={look.cut ? 0.5 : 0} depthWrite={!look.additive && look.cut} blending={look.additive ? THREE.AdditiveBlending : THREE.NormalBlending} side={THREE.DoubleSide} />
        </mesh>
      </Billboard>
    </group>
  );
}

// ---- decals ---------------------------------------------------------------------------------

const decalTex = new Map<string, THREE.Texture>();
function decalTexture(name: string) {
  const k = name.toLowerCase();
  let t = decalTex.get(k);
  if (!t) {
    t = texLoader.load(decalUrl(k), () => redrawAll());
    t.flipY = false;
    t.colorSpace = THREE.NoColorSpace;
    decalTex.set(k, t);
  }
  return t;
}

const v3 = (a: Vec3) => new THREE.Vector3(a[0], a[1], a[2]);

/** Where a decal at `o` lands: the closest face it sits on (within 8 units, inside the face), with
 *  the face's texture axes and scale (the game sizes a decal by the surface's texture scale). */
export function decalSpot(o: Vec3, brushes: Iterable<BrushGeo>): { at: THREE.Vector3; n: THREE.Vector3; u: THREE.Vector3; v: THREE.Vector3; su: number; sv: number } | null {
  const P = v3(o);
  let best: ReturnType<typeof decalSpot> = null;
  let bestD = 8.01;
  for (const b of brushes) {
    if (b.min.some((m, i) => o[i] < m - 8) || b.max.some((m, i) => o[i] > m + 8)) continue;
    for (const f of b.faces) {
      if (/^(sky|null|clip|origin|aaatrigger|hint|skip|bevel)$/i.test(f.texture)) continue;
      const poly = b.polys.get(f.face);
      if (!poly || poly.length < 3) continue;
      const n = v3(f.normal).normalize();
      const d = n.dot(P) - n.dot(v3(poly[0]));
      if (Math.abs(d) >= bestD) continue;
      const q = P.clone().addScaledVector(n, -d);
      // inside the polygon (convex: on the inner side of every edge)
      let inside = true;
      for (let i = 0; i < poly.length && inside; i++) {
        const a = v3(poly[i]);
        const e = v3(poly[(i + 1) % poly.length]).sub(a);
        inside = new THREE.Vector3().crossVectors(e, q.clone().sub(a)).dot(n) >= -0.01;
      }
      if (!inside) continue;
      const al = f.align;
      const u = al ? new THREE.Vector3(al[0], al[1], al[2]) : new THREE.Vector3(1, 0, 0);
      const v = al ? new THREE.Vector3(al[4], al[5], al[6]) : new THREE.Vector3(0, 0, -1);
      // (onto the face's plane, as the game projects them)
      u.addScaledVector(n, -u.dot(n));
      v.addScaledVector(n, -v.dot(n));
      if (u.lengthSq() < 1e-6 || v.lengthSq() < 1e-6) continue;
      bestD = Math.abs(d);
      best = { at: q, n, u: u.normalize(), v: v.normalize(), su: Math.abs(al?.[9] || 1), sv: Math.abs(al?.[10] || 1) };
    }
  }
  return best;
}

function DecalMesh({ e, decals }: { e: DocEntity; decals: Map<string, Decal> }) {
  const brushes = useEditor((s) => s.brushes);
  const name = (keyOf(e.keys, "texture") ?? "").trim().toLowerCase();
  const o = originOf(e.keys);
  const d = decals.get(name);
  const geo = useMemo(() => {
    if (!o || !d) return null;
    const spot = decalSpot(o, brushes.values());
    if (!spot) return null;
    const [hw, hh] = [(d.width * spot.su) / 2, (d.height * spot.sv) / 2];
    const c = spot.at.clone().addScaledVector(spot.n, 0.6);
    const corner = (x: number, y: number) => c.clone().addScaledVector(spot.u, x).addScaledVector(spot.v, y);
    const pts = [corner(-hw, -hh), corner(hw, -hh), corner(hw, hh), corner(-hw, hh)];
    const g = new THREE.BufferGeometry();
    g.setAttribute("position", new THREE.Float32BufferAttribute(pts.flatMap((p) => [p.x, p.y, p.z]), 3));
    g.setAttribute("uv", new THREE.Float32BufferAttribute([0, 0, 1, 0, 1, 1, 0, 1], 2));
    g.setIndex([0, 1, 2, 0, 2, 3]);
    return g;
  }, [o?.[0], o?.[1], o?.[2], d, brushes]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => () => geo?.dispose(), [geo]);
  if (!geo) return null;
  return (
    <mesh geometry={geo} raycast={() => null} renderOrder={3}>
      <meshBasicMaterial map={decalTexture(name)} transparent depthWrite={false} polygonOffset polygonOffsetFactor={-2} side={THREE.DoubleSide} />
    </mesh>
  );
}

/** The decals the game has, once read (EntityBatch hides an infodecal's box behind its decal). */
export const useDecalsKnown = create<{ names: Set<string> }>(() => ({ names: new Set() }));

/** Sprites and decals for the map's point entities (hidden ones too are skipped). */
export function ParityLayers() {
  const ents = useEditor((s) => s.doc?.entities);
  const hidden = useEditor((s) => s.hidden.entities);
  const showModels = useP5((s) => s.showModels);
  const fgd = useFgd(); // (FGD helpers arrive later than the document)
  const [decals, setDecals] = useState<Map<string, Decal> | null>(null);
  const anyDecal = !!ents?.some((e) => e.classname === "infodecal");
  useEffect(() => {
    if (anyDecal && !decals)
      void decalsByName().then((m) => {
        setDecals(m);
        useDecalsKnown.setState({ names: new Set(m.keys()) });
      });
  }, [anyDecal, decals]);
  const sprites = useMemo(() => (showModels ? (ents ?? []).filter((e) => !e.brushes.length && !hidden.has(e.id)).map((e) => [e, spriteOf(e)] as const).filter(([, p]) => p) : []), [ents, hidden, showModels, fgd]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <group name="parity-layers">
      {sprites.map(([e, p]) => (
        <SpriteMesh key={`${e.id}:${p}`} e={e} path={p!} />
      ))}
      {decals && (ents ?? []).filter((e) => e.classname === "infodecal" && !hidden.has(e.id)).map((e) => <DecalMesh key={e.id} e={e} decals={decals} />)}
    </group>
  );
}

// ---- the Decal tool ---------------------------------------------------------------------------

/** A click on a surface with the Decal tool: the picked decal goes there (one undo step). */
export async function decalClick(hit: { kind: string; point: Vec3 } | null) {
  const s = useEditor.getState();
  if (!hit || hit.kind !== "brush") return s.notify(tr("editorParity:decals.clickASurface"), true);
  const r = await placeDecal(hit.point.map((x) => Math.round(x)) as Vec3, useDecal.getState().decal);
  if (r.created?.entities.length) s.select({ brushes: [], entities: r.created.entities, face: null });
}

// ---- the sky box ------------------------------------------------------------------------------

/** The loaded sky box (shared by every pane and the materials). */
export const useSkyBox = create<{ name: string | null; tex: THREE.Texture | null }>(() => ({ name: null, tex: null }));

/** Loads the map's sky box when its sky or View > Sky box changes, and gives it to the materials
 *  (sky faces draw it). Mounted once, with the materials. */
export function SkyLoader({ mats }: { mats: MapMaterials }) {
  const sky = useEditor((s) => (s.doc?.world.keys.find(([k]) => k === "skyname")?.[1] ?? "").trim().toLowerCase() || "desert");
  const on = useSkyView((s) => s.on);
  useEffect(() => {
    let live = true;
    if (!on) {
      mats.setSky(null);
      useSkyBox.setState({ name: null, tex: null });
      return;
    }
    void loadSky(SKY_SIDES.map((side) => skyUrl(sky, side))).then((t) => {
      if (!live) return void t?.dispose();
      mats.setSky(t);
      useSkyBox.setState({ name: t ? sky : null, tex: t });
      redrawAll();
    });
    return () => {
      live = false;
    };
  }, [sky, on, mats]);
  return null;
}

/** The sky box behind everything in a 3D pane (a big box round the camera, drawn first). */
export function SkyBackdrop() {
  const tex = useSkyBox((s) => s.tex);
  const camera = useThree((s) => s.camera);
  const mesh = useMemo(() => {
    const m = new SkyMaterial("#22271e");
    m.side = THREE.BackSide;
    m.depthWrite = false;
    m.depthTest = false;
    // (a unit box, sized each frame to sit well inside the camera's near and far planes: at a
    // fixed 30000 its corners, 26000 away, were past the 3D view's far plane (20000), so looking
    // toward a corner of the box (the usual three-quarter look down) cut a triangle out of the sky)
    const box = new THREE.Mesh(new THREE.BoxGeometry(1, 1, 1), m);
    box.renderOrder = -10;
    box.frustumCulled = false;
    box.raycast = () => null;
    return box;
  }, []);
  useEffect(() => {
    const m = mesh.material as SkyMaterial;
    m.uniforms.sky.value = tex;
    m.uniforms.hasSky.value = !!tex;
    if (tex) m.uniforms.faceInset.value = 0.5 / (tex.userData.side || 256);
    mesh.visible = !!tex;
    redrawAll();
  }, [tex, mesh]);
  useEffect(() => () => {
    mesh.geometry.dispose();
    (mesh.material as THREE.Material).dispose();
  }, [mesh]);
  useFrame(() => {
    mesh.position.copy(camera.position);
    // half a side = a quarter of the far distance: corners at 0.43 x far, faces past 4 x near
    const c = camera as THREE.PerspectiveCamera;
    const half = Math.max((c.near || 1) * 4, (c.far || 20000) * 0.25);
    if (mesh.scale.x !== half * 2) mesh.scale.setScalar(half * 2);
  });
  return <primitive object={mesh} />;
}
