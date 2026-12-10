// Career's 3D side (loaded on first use, with three): the game's own player models read through
// the app's model routes, posed standing with their gun as the game poses a player (the legs
// from the idle gait, the body from the weapon's aim sequence, the carried model merged onto
// the hands), portraits drawn on one shared offscreen renderer, and the figures the Team stage
// stands in a row.
import * as THREE from "three";
import { getAnimation, getModel, type Animation, type ModelBundle } from "../tools/assets/assetsApi";
import { applyBones, boneMatrices, canDraw, modelGeometry, modelMaterials, modelTextures, raw } from "../tools/assets/modelMesh";
import { modelFile } from "./models";

export { canDraw, raw };

/** a gun's carried model (p_*.mdl) */
export function gunOf(gun: string): string {
  const g = (gun || "ak47").toLowerCase().replace(/^weapon_/, "");
  return `p_${g === "mp5navy" ? "mp5" : g}`;
}

type Item = { folder: string; path: string };
export type Kit = { item: Item; bundle: ModelBundle; textures: THREE.Texture[]; ready: Promise<void>; boneAt: Map<string, number> };

const kits = new Map<string, Promise<Kit | null>>();
/** A model and its textures, loaded once (null: not there or unreadable) */
export function loadKit(item: Item): Promise<Kit | null> {
  const key = `${item.folder}/${item.path}`;
  let k = kits.get(key);
  if (!k) {
    k = getModel(item).then(
      (bundle) => {
        let left = bundle.textures.length;
        let done: () => void = () => {};
        const ready = new Promise<void>((r) => (done = r));
        if (!left) done();
        const textures = modelTextures(item, bundle, () => --left <= 0 && done());
        const boneAt = new Map<string, number>();
        bundle.bones.forEach((b, i) => boneAt.has(b.name) || boneAt.set(b.name, i));
        return { item, bundle, textures, ready, boneAt };
      },
      () => null,
    );
    kits.set(key, k);
  }
  return k;
}

const anims = new Map<string, Promise<Animation | null>>();
function anim(item: Item, seq: number) {
  const key = `${item.folder}/${item.path}#${seq}`;
  let a = anims.get(key);
  if (!a) anims.set(key, (a = getAnimation(item, seq).catch(() => null)));
  return a;
}

/** The standing pose's bone matrices: the idle sequence's first frame, the whole body (the
 *  rifle held low at the hip, a relaxed stand; the aim sequences we can read are their first
 *  blend, looking up). Its legs are the gait the game plays standing still. */
async function standing(kit: Kit): Promise<Float32Array> {
  const seqs = kit.bundle.sequences;
  const find = (n: string) => seqs.findIndex((s) => s.name.toLowerCase() === n);
  let seq = find("idle1");
  if (seq < 0) seq = seqs.findIndex((s) => /idle/i.test(s.name));
  const a = seq >= 0 ? await anim(kit.item, seq) : null;
  return boneMatrices(kit.bundle, a, 0);
}

/** One drawn person: his model in its standing pose with his gun, in GoldSrc numbers (the
 *  caller turns the group into three's axes) */
export type Figure = {
  group: THREE.Group;
  /** the head's middle (GoldSrc numbers, the model's own space) */
  head: THREE.Vector3;
  /** the soles' height (GoldSrc z; player models stand round their middle) and the body's height */
  feet: number;
  height: number;
  /** brightness (1 as drawn) and a glow shell in the signal color */
  tint: (f: number) => void;
  glow: (on: boolean) => void;
  dispose: () => void;
};

const SIGNAL = 0xd9cf8d;

export async function makeFigure(model: string, game: string, gun: string): Promise<Figure | null> {
  if (!canDraw()) return null;
  const kit = await loadKit(modelFile(model, game));
  if (!kit) return null;
  const folder = modelFile(model, game).folder;
  const [mats, gunKit] = await Promise.all([standing(kit), loadKit({ folder, path: `models/${gunOf(gun)}.mdl` })]);
  await kit.ready;
  const group = new THREE.Group();
  const parts: { geo: THREE.BufferGeometry; mats: THREE.Material[] }[] = [];
  const add = (k: Kit, m: Float32Array) => {
    const geo = modelGeometry(k.bundle);
    k.bundle.draws.forEach((d, i) => d.model === 0 && d.count > 0 && geo.addGroup(d.start, d.count, i));
    applyBones(geo, k.bundle, m);
    geo.computeBoundingBox();
    const ms = modelMaterials(k.bundle, k.textures, 0, false);
    const mesh = new THREE.Mesh(geo, ms);
    mesh.frustumCulled = false;
    group.add(mesh);
    parts.push({ geo, mats: ms });
  };
  add(kit, mats);
  if (gunKit) {
    await gunKit.ready;
    const ga = await anim(gunKit.item, 0);
    const over = (name: string) => {
      const i = kit.boneAt.get(name) ?? -1;
      return i >= 0 ? mats.subarray(i * 12, i * 12 + 12) : null;
    };
    add(gunKit, boneMatrices(gunKit.bundle, ga, 0, over));
  }
  const hi = kit.boneAt.get("Bip01 Head") ?? -1;
  const box = parts[0].geo.boundingBox!;
  const head = hi >= 0 ? new THREE.Vector3(mats[hi * 12 + 3], mats[hi * 12 + 7], mats[hi * 12 + 11] + 3) : new THREE.Vector3(0, 0, box.max.z - 6);
  // a glow shell: the body drawn again a little larger along its normals, added on
  const shellMat = new THREE.MeshBasicMaterial({ color: raw(SIGNAL), transparent: true, opacity: 0.2, blending: THREE.AdditiveBlending, depthWrite: false });
  shellMat.onBeforeCompile = (sh) => {
    sh.vertexShader = sh.vertexShader.replace("#include <begin_vertex>", "vec3 transformed = vec3(position) + normalize(normal) * 0.9;");
  };
  const shell = new THREE.Mesh(parts[0].geo, kit.bundle.draws.map(() => shellMat));
  shell.frustumCulled = false;
  shell.renderOrder = 2;
  shell.visible = false;
  group.add(shell);
  return {
    group,
    head,
    feet: box.min.z,
    height: box.max.z - box.min.z,
    tint: (f) => parts.forEach((p) => p.mats.forEach((m) => (m as THREE.MeshLambertMaterial).color?.setScalar(f))),
    glow: (on) => (shell.visible = on),
    dispose: () => {
      group.removeFromParent();
      parts.forEach((p) => (p.geo.dispose(), p.mats.forEach((m) => m.dispose())));
      shellMat.dispose();
    },
  };
}

/** The lights both the stage and the portraits use: a warm key from above in front, a cool
 *  fill, and enough ambient that the dark textures still read */
export function lights(scene: THREE.Scene) {
  scene.add(new THREE.AmbientLight(raw(0xffffff), 1.05));
  scene.add(new THREE.HemisphereLight(raw(0xfff1d0), raw(0x5a5a50), 1.0));
  const key = new THREE.DirectionalLight(raw(0xffe7b8), 1.55);
  key.position.set(0.55, 1, 0.9);
  scene.add(key);
  const rim = new THREE.DirectionalLight(raw(0xc9d6ff), 0.45);
  rim.position.set(-0.8, 0.5, -0.6);
  scene.add(rim);
}

// ---- portraits: one offscreen renderer, one picture at a time ----------------------------------

let renderer: THREE.WebGLRenderer | null = null;
let queue: Promise<unknown> = Promise.resolve();

/** A head-and-shoulders picture of a model, `px` pixels square, as a PNG data URL (transparent
 *  around it; the page gives it its backdrop) */
export function renderPortrait(model: string, game: string, px: number): Promise<string | null> {
  const run = queue.then(async () => {
    const fig = await makeFigure(model, game, "ak47");
    if (!fig) return null;
    try {
      if (!renderer) {
        renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true });
        renderer.outputColorSpace = THREE.LinearSRGBColorSpace;
        renderer.toneMapping = THREE.NoToneMapping;
        renderer.setClearColor(0x000000, 0);
      }
      renderer.setPixelRatio(1);
      renderer.setSize(px, px, false);
      const scene = new THREE.Scene();
      lights(scene);
      // (GoldSrc z up into three's y up; models face +x, turned a little toward the left)
      fig.group.rotation.set(-Math.PI / 2, 0, 0);
      const holder = new THREE.Group();
      holder.add(fig.group);
      holder.rotation.y = -Math.PI / 2 + 0.38;
      scene.add(holder);
      const h = new THREE.Vector3(fig.head.x, fig.head.z, -fig.head.y).applyAxisAngle(new THREE.Vector3(0, 1, 0), holder.rotation.y);
      const cam = new THREE.PerspectiveCamera(28, 1, 1, 1000);
      const look = new THREE.Vector3(h.x, h.y - 7, h.z);
      cam.position.set(look.x + 4, look.y + 3, look.z + 56);
      cam.lookAt(look);
      renderer.render(scene, cam);
      return renderer.domElement.toDataURL("image/png");
    } finally {
      fig.dispose();
    }
  });
  queue = run.catch(() => null);
  return run;
}

