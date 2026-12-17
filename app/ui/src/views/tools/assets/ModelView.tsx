// The 3D model viewer: one mesh per model with a material per draw (its skin's texture),
// the body parts chosen, an orbit camera that frames the model, and animations played by
// moving each vertex with its bone (models have a few thousand vertices: cheap on the CPU).

import { holdPointer } from "../common/pointerHold";
import { OrbitControls } from "@react-three/drei";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { useEffect, useMemo, useRef, useState, type MutableRefObject } from "react";
import type { ElementRef } from "react";
import * as THREE from "three";
import { ROOT_ROTATION } from "../viewer/coords";
import { modelTextureUrl, type Animation, type ModelBundle } from "./assetsApi";
import { tr } from "../../../i18n";
import { Stopped, useRevive } from "./context3d";
import { canDraw, modelGeometry, modelMaterials, pose, raw, surfaceMap } from "./modelMesh";

type Props = {
  item: { folder: string; path: string };
  bundle: ModelBundle;
  skin: number;
  body: number[];
  anim: Animation | null;
  playing: boolean;
  wire: boolean;
  /** remembers the angle and zoom under this name, for as long as the app is open (a view taken
   *  down and put back, another tab, another item) */
  camera?: string;
  /** "firstperson": the game's own view-model camera (a v_ model as you hold it); else the orbit
   *  camera that turns round the model */
  view?: "orbit" | "firstperson";
  /** frame the model as posed by `anim`'s first frame (Skin Studio's view models), not the
   *  bundle's box (Weapon Studio plays animations in a frame that stays put) */
  framePose?: boolean;
  /** first person: held in the right hand like the game's default (cl_righthand 1 mirrors the
   *  model, which is made left-handed); false shows it as made (cl_righthand 0) */
  rightHand?: boolean;
  /** go round again at the end (default: the sequence's own loop flag); off, it plays once
   *  and holds the last frame */
  loop?: boolean;
  /** playback speed (1 = the sequence's own frame rate) */
  speed?: number;
  /** a played-once animation reached its last frame */
  onEnded?: () => void;
  /** Creature Studio: the entity's scale (pev->scale) and a kRenderFxGlowShell colour (rgb 0-255) with its renderamt */
  scale?: number;
  shell?: { color: [number, number, number]; amount: number } | null;
  /** Weapon Studio: a new number plays the animation from its start again (test-fire shots) */
  restart?: number;
  /** Skin Studio: pictures drawn instead of the model's own textures (per texture index) */
  textureUrls?: (string | undefined)[];
  /** Skin Studio: finds the model's surface under a point of the page (set while the view is up) */
  pickRef?: MutableRefObject<Pick | null>;
  /** Skin Studio: while on, a press on the model drags the selected sticker over its surface
   *  (the view doesn't turn); a press beside the model still turns it */
  sticker?: { drag: boolean; onMove: (h: SurfaceHit) => void; onEnd?: () => void };
  /** Skin Studio: a picture file dropped on the view, with the surface under it */
  onDropFile?: (f: File, hit: SurfaceHit | null) => void;
  /** Skin Studio: the selected sticker's corners on the model (model space) */
  outline?: number[][] | null;
};

/** A point of the model's surface in model space (GoldSrc axes), with its outward normal, and
 *  the texture there (its index and texel: Skin Studio picks the part under a click). */
export type SurfaceHit = { point: [number, number, number]; normal: [number, number, number]; texture?: number; texel?: [number, number] };
export type Pick = (clientX: number, clientY: number) => SurfaceHit | null;

const BACKGROUND = raw(0x3a4136);

/** Where the user left the camera, in terms of the model it looks at (so it fits the next one). */
type Cam = { dir: THREE.Vector3; pan: THREE.Vector3 };
const CAMERAS = new Map<string, Cam>();
const HOME: () => Cam = () => ({ dir: new THREE.Vector3(0.8, 0.25, -0.55), pan: new THREE.Vector3() });

export function ModelView(p: Props) {
  const revive = useRevive();
  const cam = useRef<Cam>((p.camera && CAMERAS.get(p.camera)) || HOME());
  const [turned, setTurned] = useState(() => !!p.camera && CAMERAS.has(p.camera));
  const [home, setHome] = useState(0);
  const onTurn = () => {
    setTurned(true);
    if (p.camera) CAMERAS.set(p.camera, cam.current);
  };
  const reset = () => {
    cam.current = HOME();
    if (p.camera) CAMERAS.delete(p.camera);
    setTurned(false);
    setHome((n) => n + 1);
  };
  // a posed model (an animation's frame) shows its surface elsewhere than the model's own pose, where
  // stickers are placed: picks and the sticker's outline go through this
  const map = useMemo(() => surfaceMap(p.bundle, p.anim), [p.bundle, p.anim]);
  const bounds = useMemo(() => (p.framePose ? map.bounds() : p.bundle.bounds), [map, p.framePose, p.bundle]);
  const outline = useMemo(() => p.outline?.map((c) => map.toShown(new THREE.Vector3(c[0], c[1], c[2])).toArray()) ?? null, [p.outline, map]);
  // (without 3D the view would take the whole page down)
  if (!canDraw()) return <p className="muted cs-preview-wait">{tr("assets:no3d")}</p>;
  if (revive.stopped) return <Stopped onRetry={revive.retry} />;
  const fp = p.view === "firstperson";
  const k = p.scale ?? 1;
  const st = p.sticker;
  const pick = p.pickRef;
  return (
    <div
      className="v3d-wrap"
      style={{ display: "contents" }}
      onPointerDownCapture={(e) => {
        // (before the view's own handlers: a press on the model with a sticker selected moves it)
        if (!st?.drag || !pick?.current || e.button !== 0) return;
        const hit = pick.current(e.clientX, e.clientY);
        if (!hit) return;
        const controls = controlsOf.get(pick);
        if (controls) controls.enabled = false;
        st.onMove(hit);
        const move = (ev: PointerEvent) => {
          const h = pick.current?.(ev.clientX, ev.clientY);
          if (h) st.onMove(h);
        };
        // (ends however the press does: the sticker stays where it got to, as one step, and the
        // camera is free again)
        holdPointer(e.nativeEvent, {
          move,
          end: () => {
            if (controls) controls.enabled = true;
            st.onEnd?.();
          },
        });
      }}
      onDragOver={p.onDropFile ? (e) => e.preventDefault() : undefined}
      onDrop={
        p.onDropFile
          ? (e) => {
              const f = e.dataTransfer.files?.[0];
              if (!f) return;
              e.preventDefault();
              p.onDropFile?.(f, pick?.current?.(e.clientX, e.clientY) ?? null);
            }
          : undefined
      }
    >
    <Canvas
      key={revive.round}
      onCreated={({ gl, invalidate }) => void revive.watch(gl.domElement, () => invalidate())}
      frameloop={p.playing ? "always" : "demand"}
      dpr={[1, 1.5]}
      linear
      flat
      // (the drawing stays readable, so Share can take a picture of a creature: CP-kind)
      gl={{ antialias: true, preserveDrawingBuffer: true }}
      camera={{ fov: 45, near: 0.5, far: 20000, position: [80, 40, 80] }}
    >
      {/* (the view draws colors as they are, like the game: three would darken these otherwise) */}
      <primitive attach="background" object={BACKGROUND} />
      <ambientLight intensity={1.5} />
      <hemisphereLight args={[0xffffff, 0x9a9a90, 1.4]} />
      <directionalLight position={[0.6, 1, -0.8]} intensity={1.5} />
      {fp ? null : <Floor bounds={bounds} />}
      {/* (the game shows view models mirrored for its default right hand, cl_righthand 1) */}
      <group rotation={ROOT_ROTATION} scale={fp && p.rightHand !== false ? [k, -k, k] : k}>
        <ModelMesh {...p} map={map} />
        {outline && <Outline corners={outline} />}
      </group>
      {fp ? <FirstPerson /> : <Fit bounds={bounds} scale={p.scale ?? 1} cam={cam} home={home} onTurn={onTurn} />}
    </Canvas>
      {turned && !fp && (
        <button type="button" className="btn small v3d-home" onClick={reset}>
          {tr("assets:resetView")}
        </button>
      )}
    </div>
  );
}

/** The view's turning controls, by the pick it belongs to (a sticker drag switches them off). */
const controlsOf = new WeakMap<object, { enabled: boolean }>();

/** The view's textures, per model texture: the one on show and the one loading to replace it. */
type TextureSlot = { url: string; tex: THREE.Texture };
type TextureSlots = { bundle: ModelBundle | null; shown: (TextureSlot | undefined)[]; pending: (TextureSlot | undefined)[] };
function disposeSlots(s: TextureSlots) {
  for (const x of [...s.shown, ...s.pending]) x?.tex.dispose();
  s.bundle = null;
  s.shown = [];
  s.pending = [];
}
const loader = new THREE.TextureLoader();
/** A model texture (GoldSrc's uvs: not flipped, repeating); `done` when it loaded or failed. */
function loadTexture(url: string, done: () => void) {
  const t = loader.load(url, done, undefined, done);
  t.flipY = false;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.anisotropy = 4;
  return t;
}

/** Sets `pickRef` to a function finding the model's surface under a point of the page. */
function Picker({ pickRef, mesh, map, bundle }: { pickRef: MutableRefObject<Pick | null>; mesh: MutableRefObject<THREE.Mesh | null>; map: SurfaceMap; bundle: ModelBundle }) {
  const camera = useThree((s) => s.camera);
  const gl = useThree((s) => s.gl);
  const controls = useThree((s) => s.controls) as unknown as { enabled: boolean } | null;
  useEffect(() => {
    if (controls) controlsOf.set(pickRef, controls);
  }, [controls, pickRef]);
  useEffect(() => {
    const ray = new THREE.Raycaster();
    pickRef.current = (x, y) => {
      const m = mesh.current;
      if (!m) return null;
      const r = gl.domElement.getBoundingClientRect();
      if (x < r.left || y < r.top || x > r.right || y > r.bottom) return null;
      ray.setFromCamera(new THREE.Vector2(((x - r.left) / r.width) * 2 - 1, -((y - r.top) / r.height) * 2 + 1), camera);
      const hit = ray.intersectObject(m, false)[0];
      if (!hit || !hit.face) return null;
      const shown = m.worldToLocal(hit.point.clone());
      // (towards the camera: a face seen from behind still takes the sticker on its front)
      const cam = m.worldToLocal(camera.position.clone()).sub(shown);
      const back = hit.face.normal.dot(cam) < 0;
      // (where that is in the model's own pose, the same side out)
      const { point: p, normal: n } = map.toModel(hit.face.a, hit.face.b, hit.face.c, shown);
      if (back) n.negate();
      // the texture drawn there (skin 0's, whose size the uvs were divided by) and its texel
      const d = bundle.draws[hit.face.materialIndex];
      const ti = d ? bundle.skins[0]?.[d.skinRef] ?? d.skinRef : -1;
      const t = bundle.textures[ti];
      const texel: [number, number] | undefined = t && hit.uv ? [(((Math.floor(hit.uv.x * t.width) % t.width) + t.width) % t.width), (((Math.floor(hit.uv.y * t.height) % t.height) + t.height) % t.height)] : undefined;
      return { point: [p.x, p.y, p.z], normal: [n.x, n.y, n.z], ...(t && texel ? { texture: ti, texel } : {}) };
    };
    return () => {
      pickRef.current = null;
    };
  }, [camera, gl, mesh, pickRef, map, bundle]);
  return null;
}

/** The selected sticker's outline, a hair off the surface. */
function Outline({ corners }: { corners: number[][] }) {
  const invalidate = useThree((s) => s.invalidate);
  const line = useMemo(() => {
    const g = new THREE.BufferGeometry().setFromPoints(corners.map((c) => new THREE.Vector3(c[0], c[1], c[2])));
    const m = new THREE.LineDashedMaterial({ color: 0xffe14a, dashSize: 0.6, gapSize: 0.4, depthTest: false, transparent: true });
    const l = new THREE.LineLoop(g, m);
    l.computeLineDistances();
    l.renderOrder = 5;
    return l;
  }, [corners]);
  useEffect(() => {
    invalidate();
    return () => {
      line.geometry.dispose();
      (line.material as THREE.Material).dispose();
    };
  }, [line, invalidate]);
  return <primitive object={line} />;
}

/** A faint grid under the model's feet (three's y is GoldSrc's z). */
function Floor({ bounds }: { bounds: ModelBundle["bounds"] }) {
  const [lo, hi] = bounds;
  const size = Math.max(hi[0] - lo[0], hi[1] - lo[1], 32) * 3;
  return <gridHelper args={[size, 12, raw(0x6a7260), raw(0x4b5345)]} position={[(lo[0] + hi[0]) / 2, lo[2], -(lo[1] + hi[1]) / 2]} />;
}

/** The game's vertical field of view: GoldSrc's 90 degrees across a 4:3 screen. Half-Life's 2023
 *  update keeps that height on wider screens and shows more at the sides, so the view model looks
 *  the same size at any window shape; three's camera takes the vertical angle, so this is it. */
export const VIEWMODEL_FOV_Y = (2 * Math.atan(Math.tan(Math.PI / 4) * 0.75) * 180) / Math.PI;

/** How far under the eye the game puts the view model's origin. */
const VIEWMODEL_DROP = 1;

/** The game's view-model camera: a v_ model's origin is (1 unit under) the player's eye, looking
 *  along its +x with +z up (no bob standing still), at the game's field of view. Nothing turns.
 *  Checked against the game (1280×720, default settings, AK-47 idle): the outlines line up. */
function FirstPerson() {
  const camera = useThree((s) => s.camera) as THREE.PerspectiveCamera;
  const invalidate = useThree((s) => s.invalidate);
  const aspect = useThree((s) => s.size.width / Math.max(1, s.size.height));
  useEffect(() => {
    // (the game draws the view model 1 unit under the eye: HLSDK view.cpp's "view->origin[2] -= 1";
    // GoldSrc's z is three's y, the root group turns z-up into y-up, and its +x is three's +x)
    camera.position.set(0, VIEWMODEL_DROP, 0);
    camera.up.set(0, 1, 0);
    camera.lookAt(1, VIEWMODEL_DROP, 0);
    camera.fov = VIEWMODEL_FOV_Y;
    camera.near = 0.5;
    camera.far = 4000;
    camera.updateProjectionMatrix();
    invalidate();
  }, [camera, aspect, invalidate]);
  return null;
}

/** Frames the model: in front of it (GoldSrc models face +x), a little above, or from where the
 *  user turned the view to. */
function Fit({ bounds, scale, cam, home, onTurn }: { bounds: ModelBundle["bounds"]; scale: number; cam: MutableRefObject<Cam>; home: number; onTurn: () => void }) {
  const fit = useRef({ c: new THREE.Vector3(), d: 1 });
  const dragging = useRef(false);
  const ref = useRef<ElementRef<typeof OrbitControls>>(null);
  const camera = useThree((s) => s.camera);
  const canvas = useThree((s) => s.gl.domElement);
  const aspect = useThree((s) => s.size.width / Math.max(1, s.size.height));
  useEffect(() => {
    const [lo, hi] = bounds.map((v) => v.map((x) => x * scale)) as typeof bounds;
    const c = new THREE.Vector3((lo[0] + hi[0]) / 2, (lo[2] + hi[2]) / 2, -(lo[1] + hi[1]) / 2);
    // (the tall or long side fills most of the view, whatever its shape: a sphere round it left
    // long guns and standing players small)
    const size: [number, number, number] = [hi[0] - lo[0], hi[1] - lo[1], hi[2] - lo[2]];
    const wide = Math.hypot(size[0] * 0.57, size[1] * 0.82);
    const half = Math.max(3, size[2] * 0.55, wide / 2 / Math.max(aspect, 0.5));
    const d = (half * 1.2) / Math.tan(((45 / 2) * Math.PI) / 180) + Math.min(Math.hypot(size[0], size[1]) / 4, 40);
    fit.current = { c, d };
    const target = cam.current.pan.clone().multiplyScalar(d).add(c);
    camera.position.copy(cam.current.dir).multiplyScalar(d).add(target);
    (camera as THREE.PerspectiveCamera).fov = 45;
    camera.near = Math.max(0.1, d / 200);
    camera.far = d * 50;
    camera.updateProjectionMatrix();
    ref.current?.target.copy(target);
    ref.current?.update();
  }, [bounds, camera, scale, home]); // eslint-disable-line react-hooks/exhaustive-deps
  return (
    <OrbitControls
      ref={ref}
      makeDefault
      enableDamping
      dampingFactor={0.15}
      onStart={() => {
        dragging.current = true;
        onTurn();
      }}
      onChange={() => {
        // (after the first drag: until then it's the fit's own)
        const o = ref.current, f = fit.current;
        // (the specs look at it)
        canvas.dataset.cam = [camera.position.x, camera.position.y, camera.position.z].map((v) => v.toFixed(1)).join(" ");
        if (!o || !dragging.current) return;
        cam.current.pan.copy(o.target).sub(f.c).divideScalar(f.d);
        cam.current.dir.copy(camera.position).sub(o.target).divideScalar(f.d);
      }}
    />
  );
}

type SurfaceMap = ReturnType<typeof surfaceMap>;

function ModelMesh({ item, bundle, skin, body, anim, playing, wire, loop, speed, onEnded, shell, restart, textureUrls, pickRef, map }: Props & { map: SurfaceMap }) {
  const meshRef = useRef<THREE.Mesh | null>(null);
  const invalidate = useThree((s) => s.invalidate);
  // the vertex data we move when animating (copies; the bundle stays as it came)
  const geometry = useMemo(() => modelGeometry(bundle), [bundle]);
  useEffect(() => () => geometry.dispose(), [geometry]);

  // one texture per model texture, loaded once per picture: the model shows once they're all in
  // (not as a black shape first). A new picture for a texture (Skin Studio's design changing) is
  // loaded beside the one on show and swapped in when it's ready, so the model never blinks; a
  // re-render with the same pictures (the app's status checks re-render every page) loads nothing.
  // (by the item's path, not the object: callers pass a new one on every render)
  const urls = useMemo(() => bundle.textures.map((_, i) => textureUrls?.[i] ?? modelTextureUrl(item, i)), [bundle, item.folder, item.path, textureUrls]); // eslint-disable-line react-hooks/exhaustive-deps
  const slots = useRef<TextureSlots>({ bundle: null, shown: [], pending: [] });
  const [shownGen, setShownGen] = useState(0);
  useEffect(() => {
    const s = slots.current;
    if (s.bundle !== bundle) {
      disposeSlots(s);
      s.bundle = bundle;
    }
    urls.forEach((url, i) => {
      if (s.shown[i]?.url === url || s.pending[i]?.url === url) return;
      s.pending[i]?.tex.dispose();
      const tex = loadTexture(url, () => {
        // (a newer picture for this texture since: this one is dropped)
        if (s.pending[i]?.tex !== tex) return;
        s.shown[i]?.tex.dispose();
        s.shown[i] = { url, tex };
        s.pending[i] = undefined;
        setShownGen((n) => n + 1);
        invalidate();
      });
      s.pending[i] = { url, tex };
    });
  }, [bundle, urls, invalidate]);
  useEffect(() => () => disposeSlots(slots.current), []);
  const textures = useMemo(() => {
    const s = slots.current;
    return s.bundle === bundle ? bundle.textures.map((_, i) => s.shown[i]?.tex) : [];
  }, [bundle, shownGen]); // eslint-disable-line react-hooks/exhaustive-deps
  const ready = bundle.textures.length === 0 || (textures.length === bundle.textures.length && textures.every(Boolean));

  // a material per draw: its texture in this skin (sized to the texture skin 0 used, which
  // the uvs were divided by)
  const materials = useMemo(() => modelMaterials(bundle, textures as THREE.Texture[], skin, wire), [bundle, textures, skin, wire]);
  useEffect(() => () => materials.forEach((m) => m.dispose()), [materials]);

  // only the chosen model of each body part is drawn (by the choice, not the array: callers
  // pass a new one on every render)
  const bodyKey = body.join(",");
  useEffect(() => {
    geometry.clearGroups();
    bundle.draws.forEach((d, i) => {
      if ((body[d.part] ?? 0) === d.model && d.count > 0) geometry.addGroup(d.start, d.count, i);
    });
    invalidate();
  }, [geometry, bundle, bodyKey, invalidate]); // eslint-disable-line react-hooks/exhaustive-deps

  // animation: the bones' matrices for a frame, then every vertex moved with its bone
  const clock = useRef({ t: 0, frame: -1 });
  useEffect(() => {
    clock.current = { t: 0, frame: -1 };
    if (anim) pose(geometry, bundle, anim, 0);
    else {
      // back to the pose the model came in
      (geometry.attributes.position.array as Float32Array).set(bundle.positions);
      (geometry.attributes.normal.array as Float32Array).set(bundle.normals);
      geometry.attributes.position.needsUpdate = true;
      geometry.attributes.normal.needsUpdate = true;
    }
    invalidate();
  }, [anim, geometry, bundle, invalidate]);
  useEffect(() => {
    if (restart != null) clock.current = { t: 0, frame: -1 };
  }, [restart]);
  // played once to the end, Play starts it over
  const loops = loop ?? anim?.loop ?? true;
  useEffect(() => {
    if (playing && anim && !loops && clock.current.frame >= anim.frames - 1) clock.current.t = 0;
  }, [playing, anim, loops]);
  useFrame((_, dt) => {
    if (!anim || !playing || anim.frames < 2) return;
    const c = clock.current;
    c.t += Math.min(dt, 0.1) * (speed ?? 1);
    let f = Math.floor(c.t * (anim.fps || 30));
    if (loops) f %= anim.frames;
    else if (f >= anim.frames - 1) {
      f = anim.frames - 1;
      if (c.frame !== f) {
        c.frame = f;
        pose(geometry, bundle, anim, f);
      }
      onEnded?.();
      return;
    }
    if (f !== c.frame) {
      c.frame = f;
      pose(geometry, bundle, anim, f);
    }
  });

  // kRenderFxGlowShell: the model drawn again a little larger along its normals, added on in the colour
  const shellMats = useMemo(() => {
    if (!shell) return null;
    const m = new THREE.MeshBasicMaterial({ color: new THREE.Color(shell.color[0] / 255, shell.color[1] / 255, shell.color[2] / 255), transparent: true, opacity: 0.55, blending: THREE.AdditiveBlending, depthWrite: false, side: THREE.FrontSide });
    const push = Math.max(0.5, shell.amount * 0.1);
    m.onBeforeCompile = (sh) => {
      sh.vertexShader = sh.vertexShader.replace("#include <begin_vertex>", `vec3 transformed = vec3(position) + normalize(normal) * ${push.toFixed(2)};`);
    };
    return bundle.draws.map(() => m);
  }, [shell?.color[0], shell?.color[1], shell?.color[2], shell?.amount, bundle]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => () => shellMats?.[0]?.dispose(), [shellMats]);

  return (
    <>
      <mesh ref={meshRef} geometry={geometry} material={materials} frustumCulled={false} visible={ready} />
      {pickRef && <Picker pickRef={pickRef} mesh={meshRef} map={map} bundle={bundle} />}
      {shellMats && <mesh geometry={geometry} material={shellMats} frustumCulled={false} renderOrder={1} visible={ready} />}
    </>
  );
}
