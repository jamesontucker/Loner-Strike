// The 3D model viewer: one mesh per model with a material per draw (its skin's texture),
// the body parts chosen, an orbit camera that frames the model, and animations played by
// moving each vertex with its bone (models have a few thousand vertices: cheap on the CPU).

import { OrbitControls } from "@react-three/drei";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { useEffect, useMemo, useRef, useState, type MutableRefObject } from "react";
import type { ElementRef } from "react";
import * as THREE from "three";
import { ROOT_ROTATION } from "../viewer/coords";
import { type Animation, type ModelBundle } from "./assetsApi";
import { tr } from "../../../i18n";
import { Stopped, useRevive } from "./context3d";
import { canDraw, modelGeometry, modelMaterials, modelTextures, pose, raw } from "./modelMesh";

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
};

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
  // (without 3D the view would take the whole page down)
  if (!canDraw()) return <p className="muted cs-preview-wait">{tr("assets:no3d")}</p>;
  if (revive.stopped) return <Stopped onRetry={revive.retry} />;
  return (
    <>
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
      <Floor bundle={p.bundle} />
      <group rotation={ROOT_ROTATION} scale={p.scale ?? 1}>
        <ModelMesh {...p} />
      </group>
      <Fit bundle={p.bundle} scale={p.scale ?? 1} cam={cam} home={home} onTurn={onTurn} />
    </Canvas>
      {turned && (
        <button type="button" className="btn small v3d-home" onClick={reset}>
          {tr("assets:resetView")}
        </button>
      )}
    </>
  );
}

/** A faint grid under the model's feet (three's y is GoldSrc's z). */
function Floor({ bundle }: { bundle: ModelBundle }) {
  const [lo, hi] = bundle.bounds;
  const size = Math.max(hi[0] - lo[0], hi[1] - lo[1], 32) * 3;
  return <gridHelper args={[size, 12, raw(0x6a7260), raw(0x4b5345)]} position={[(lo[0] + hi[0]) / 2, lo[2], -(lo[1] + hi[1]) / 2]} />;
}

/** Frames the model: in front of it (GoldSrc models face +x), a little above, or from where the
 *  user turned the view to. */
function Fit({ bundle, scale, cam, home, onTurn }: { bundle: ModelBundle; scale: number; cam: MutableRefObject<Cam>; home: number; onTurn: () => void }) {
  const fit = useRef({ c: new THREE.Vector3(), d: 1 });
  const dragging = useRef(false);
  const ref = useRef<ElementRef<typeof OrbitControls>>(null);
  const camera = useThree((s) => s.camera);
  const canvas = useThree((s) => s.gl.domElement);
  const aspect = useThree((s) => s.size.width / Math.max(1, s.size.height));
  useEffect(() => {
    const [lo, hi] = bundle.bounds.map((v) => v.map((x) => x * scale)) as typeof bundle.bounds;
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
    camera.near = Math.max(0.1, d / 200);
    camera.far = d * 50;
    camera.updateProjectionMatrix();
    ref.current?.target.copy(target);
    ref.current?.update();
  }, [bundle, camera, scale, home]); // eslint-disable-line react-hooks/exhaustive-deps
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

function ModelMesh({ item, bundle, skin, body, anim, playing, wire, loop, speed, onEnded, shell, restart, textureUrls }: Props) {
  const invalidate = useThree((s) => s.invalidate);
  // the vertex data we move when animating (copies; the bundle stays as it came)
  const geometry = useMemo(() => modelGeometry(bundle), [bundle]);
  useEffect(() => () => geometry.dispose(), [geometry]);

  // one texture per model texture, loaded once; the model shows once they're all in (not as a
  // black shape first)
  const [arrived, setArrived] = useState<{ of: unknown; n: number }>({ of: null, n: 0 });
  const textures = useMemo(() => {
    const list = modelTextures(item, bundle, () => {
      setArrived((a) => ({ of: list, n: a.of === list ? a.n + 1 : 1 }));
      invalidate();
    }, textureUrls);
    return list;
  }, [bundle, item, invalidate, textureUrls]);
  const ready = textures.length === 0 || (arrived.of === textures && arrived.n >= textures.length);
  useEffect(() => () => textures.forEach((t) => t.dispose()), [textures]);

  // a material per draw: its texture in this skin (sized to the texture skin 0 used, which
  // the uvs were divided by)
  const materials = useMemo(() => modelMaterials(bundle, textures, skin, wire), [bundle, textures, skin, wire]);
  useEffect(() => () => materials.forEach((m) => m.dispose()), [materials]);

  // only the chosen model of each body part is drawn
  useEffect(() => {
    geometry.clearGroups();
    bundle.draws.forEach((d, i) => {
      if ((body[d.part] ?? 0) === d.model && d.count > 0) geometry.addGroup(d.start, d.count, i);
    });
    invalidate();
  }, [geometry, bundle, body, invalidate]);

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
      <mesh geometry={geometry} material={materials} frustumCulled={false} visible={ready} />
      {shellMats && <mesh geometry={geometry} material={shellMats} frustumCulled={false} renderOrder={1} visible={ready} />}
    </>
  );
}
