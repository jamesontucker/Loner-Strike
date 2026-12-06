// The 3D model viewer: one mesh per model with a material per draw (its skin's texture),
// the body parts chosen, an orbit camera that frames the model, and animations played by
// moving each vertex with its bone (models have a few thousand vertices: cheap on the CPU).

import { OrbitControls } from "@react-three/drei";
import { Canvas, useFrame, useThree } from "@react-three/fiber";
import { useEffect, useMemo, useRef, useState } from "react";
import type { ElementRef } from "react";
import * as THREE from "three";
import { ROOT_ROTATION } from "../viewer/coords";
import { type Animation, type ModelBundle } from "./assetsApi";
import { tr } from "../../../i18n";
import { canDraw, modelGeometry, modelMaterials, modelTextures, pose, raw } from "./modelMesh";

type Props = {
  item: { folder: string; path: string };
  bundle: ModelBundle;
  skin: number;
  body: number[];
  anim: Animation | null;
  playing: boolean;
  wire: boolean;
  onLost: () => void;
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
};

const BACKGROUND = raw(0x3a4136);

export function ModelView(p: Props) {
  // (without 3D the view would take the whole page down)
  if (!canDraw()) return <p className="muted cs-preview-wait">{tr("assets:no3d")}</p>;
  return (
    <Canvas
      onCreated={({ gl }) => gl.domElement.addEventListener("webglcontextlost", (e) => {
        e.preventDefault();
        p.onLost();
      })}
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
      <Fit bundle={p.bundle} scale={p.scale ?? 1} />
    </Canvas>
  );
}

/** A faint grid under the model's feet (three's y is GoldSrc's z). */
function Floor({ bundle }: { bundle: ModelBundle }) {
  const [lo, hi] = bundle.bounds;
  const size = Math.max(hi[0] - lo[0], hi[1] - lo[1], 32) * 3;
  return <gridHelper args={[size, 12, raw(0x6a7260), raw(0x4b5345)]} position={[(lo[0] + hi[0]) / 2, lo[2], -(lo[1] + hi[1]) / 2]} />;
}

/** Frames the model: in front of it (GoldSrc models face +x), a little above. */
function Fit({ bundle, scale = 1 }: { bundle: ModelBundle; scale?: number }) {
  const ref = useRef<ElementRef<typeof OrbitControls>>(null);
  const camera = useThree((s) => s.camera);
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
    camera.position.set(c.x + d * 0.8, c.y + d * 0.25, c.z - d * 0.55);
    camera.near = Math.max(0.1, d / 200);
    camera.far = d * 50;
    camera.updateProjectionMatrix();
    ref.current?.target.copy(c);
    ref.current?.update();
  }, [bundle, camera, scale]); // eslint-disable-line react-hooks/exhaustive-deps
  return <OrbitControls ref={ref} makeDefault enableDamping dampingFactor={0.15} />;
}

function ModelMesh({ item, bundle, skin, body, anim, playing, wire, loop, speed, onEnded, shell, restart }: Props) {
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
    });
    return list;
  }, [bundle, item, invalidate]);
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
