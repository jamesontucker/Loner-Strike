// A GoldSrc model as three.js draws it: its geometry, textures and materials, and the bones that
// move its vertices. Shared by the model viewer (ModelView) and the test range (range/).

import * as THREE from "three";
import { modelTextureUrl, type Animation, type ModelBundle } from "./assetsApi";

let drawn: boolean | null = null;
/** Whether this computer can draw 3D at all (asked once: trying makes a context). */
export function canDraw() {
  if (drawn != null) return drawn;
  try {
    const gl = document.createElement("canvas").getContext("webgl2");
    gl?.getExtension("WEBGL_lose_context")?.loseContext();
    drawn = !!gl;
  } catch {
    drawn = false;
  }
  return drawn;
}

/** A color drawn as it is (these views write colors straight out, as the game does). */
export const raw = (hex: number) => new THREE.Color().setHex(hex, THREE.LinearSRGBColorSpace);

/** The checker the game shows for a texture it can't find. */
function missingTexture() {
  const n = 8, data = new Uint8Array(n * n * 4);
  for (let i = 0; i < n * n; i++) {
    const on = ((i % n) + Math.floor(i / n)) % 2 === 0;
    data.set(on ? [255, 0, 255, 255] : [0, 0, 0, 255], i * 4);
  }
  const t = new THREE.DataTexture(data, n, n);
  t.magFilter = THREE.NearestFilter;
  t.wrapS = t.wrapT = THREE.RepeatWrapping;
  t.needsUpdate = true;
  return t;
}

/** A model's geometry: copies of its vertices (animation moves them; the bundle stays as it came). */
export function modelGeometry(bundle: ModelBundle) {
  const g = new THREE.BufferGeometry();
  g.setAttribute("position", new THREE.BufferAttribute(new Float32Array(bundle.positions), 3));
  g.setAttribute("normal", new THREE.BufferAttribute(new Float32Array(bundle.normals), 3));
  g.setAttribute("uv", new THREE.BufferAttribute(bundle.uv, 2));
  g.setIndex(new THREE.BufferAttribute(bundle.indices, 1));
  return g;
}

/** One texture per model texture; `done` is called as each one arrives (or fails). */
/** `urls`: pictures to draw instead of the file's own, per texture (Skin Studio's live preview). */
export function modelTextures(item: { folder: string; path: string }, bundle: ModelBundle, done: () => void, urls?: (string | undefined)[]) {
  const loader = new THREE.TextureLoader();
  return bundle.textures.map((_, i) => {
    const t = loader.load(urls?.[i] ?? modelTextureUrl(item, i), done, undefined, done);
    t.flipY = false;
    t.wrapS = t.wrapT = THREE.RepeatWrapping;
    t.anisotropy = 4;
    return t;
  });
}

/** A material per draw: its texture in this skin (sized to the texture skin 0 used, which the uvs
 *  were divided by). */
export function modelMaterials(bundle: ModelBundle, textures: THREE.Texture[], skin: number, wire: boolean) {
  const missing = missingTexture();
  const pick = (row: number, ref: number) => bundle.skins[row]?.[ref] ?? bundle.skins[0]?.[ref] ?? (bundle.skins.length ? -1 : ref);
  return bundle.draws.map((d) => {
    const ti = pick(skin, d.skinRef);
    const t0 = bundle.textures[pick(0, d.skinRef)];
    const info = bundle.textures[ti];
    let map: THREE.Texture = textures[ti] ?? missing;
    if (info && t0 && (info.width !== t0.width || info.height !== t0.height) && textures[ti]) {
      map = textures[ti].clone();
      map.repeat.set(t0.width / info.width, t0.height / info.height);
      map.needsUpdate = true;
    }
    const opts = {
      map,
      wireframe: wire,
      side: THREE.DoubleSide,
      alphaTest: info?.masked ? 0.5 : 0,
      transparent: !!info?.additive,
      blending: info?.additive ? THREE.AdditiveBlending : THREE.NormalBlending,
      depthWrite: !info?.additive,
    };
    return info?.fullbright ? new THREE.MeshBasicMaterial(opts) : new THREE.MeshLambertMaterial(opts);
  });
}

/** Each bone's 3x4 matrix at frame `f`. `over` gives some bones their place from elsewhere (a
 *  carried weapon's, from the player's bones of the same names, as the engine merges them). */
export function boneMatrices(b: ModelBundle, a: Animation | null, f: number, over?: (bone: string) => Float32Array | null): Float32Array {
  const nb = a ? Math.min(a.bones, b.bones.length) : 0;
  const m = new Float32Array(b.bones.length * 12);
  // identity for any bone the animation doesn't cover
  for (let i = 0; i < b.bones.length; i++) m.set([1, 0, 0, 0, 0, 1, 0, 0, 0, 0, 1, 0], i * 12);
  const local = new Float32Array(12);
  for (let i = 0; i < nb; i++) {
    const o = (f * a!.bones + i) * 7;
    const D = a!.data, x = D[o + 3], y = D[o + 4], z = D[o + 5], w = D[o + 6];
    local[0] = 1 - 2 * (y * y + z * z);
    local[1] = 2 * (x * y - w * z);
    local[2] = 2 * (x * z + w * y);
    local[3] = D[o];
    local[4] = 2 * (x * y + w * z);
    local[5] = 1 - 2 * (x * x + z * z);
    local[6] = 2 * (y * z - w * x);
    local[7] = D[o + 1];
    local[8] = 2 * (x * z - w * y);
    local[9] = 2 * (y * z + w * x);
    local[10] = 1 - 2 * (x * x + y * y);
    local[11] = D[o + 2];
    const parent = b.bones[i].parent;
    if (parent >= 0 && parent < i) {
      const P = parent * 12, O = i * 12;
      for (let r = 0; r < 3; r++) {
        for (let c = 0; c < 4; c++) {
          m[O + r * 4 + c] = m[P + r * 4] * local[c] + m[P + r * 4 + 1] * local[4 + c] + m[P + r * 4 + 2] * local[8 + c] + (c === 3 ? m[P + r * 4 + 3] : 0);
        }
      }
    } else m.set(local, i * 12);
    const given = over?.(b.bones[i].name);
    if (given) m.set(given, i * 12);
  }
  return m;
}

/** Moves the vertices to the bones' matrices. */
export function applyBones(g: THREE.BufferGeometry, b: ModelBundle, m: Float32Array) {
  if (!b.bones.length) return;
  const pos = g.attributes.position.array as Float32Array, nor = g.attributes.normal.array as Float32Array;
  const L = b.local, N = b.localNormals;
  for (let v = 0; v < b.bone.length; v++) {
    const k = v * 3;
    let o = Math.min(b.bone[v], b.bones.length - 1) * 12;
    const x = L[k], y = L[k + 1], z = L[k + 2];
    pos[k] = m[o] * x + m[o + 1] * y + m[o + 2] * z + m[o + 3];
    pos[k + 1] = m[o + 4] * x + m[o + 5] * y + m[o + 6] * z + m[o + 7];
    pos[k + 2] = m[o + 8] * x + m[o + 9] * y + m[o + 10] * z + m[o + 11];
    o = Math.min(b.normalBone[v], b.bones.length - 1) * 12;
    const nx = N[k], ny = N[k + 1], nz = N[k + 2];
    nor[k] = m[o] * nx + m[o + 1] * ny + m[o + 2] * nz;
    nor[k + 1] = m[o + 4] * nx + m[o + 5] * ny + m[o + 6] * nz;
    nor[k + 2] = m[o + 8] * nx + m[o + 9] * ny + m[o + 10] * nz;
  }
  g.attributes.position.needsUpdate = true;
  g.attributes.normal.needsUpdate = true;
}

/** Moves the vertices to frame `f` of an animation. */
export function pose(g: THREE.BufferGeometry, b: ModelBundle, a: Animation, f: number) {
  if (b.bones.length) applyBones(g, b, boneMatrices(b, a, f));
}

/** Between a posed model's surface (what the view shows, an animation's frame) and the same surface
 *  in the model's own pose (where Skin Studio's stickers are placed and baked: the bundle's
 *  positions), by the triangle a point is on and where in it. */
export function surfaceMap(b: ModelBundle, a: Animation | null, f = 0) {
  const m = a && b.bones.length ? boneMatrices(b, a, f) : null;
  const posed = (v: number, out: THREE.Vector3) => {
    const k = v * 3;
    if (!m) return out.set(b.positions[k], b.positions[k + 1], b.positions[k + 2]);
    const o = Math.min(b.bone[v], b.bones.length - 1) * 12;
    const x = b.local[k], y = b.local[k + 1], z = b.local[k + 2];
    return out.set(m[o] * x + m[o + 1] * y + m[o + 2] * z + m[o + 3], m[o + 4] * x + m[o + 5] * y + m[o + 6] * z + m[o + 7], m[o + 8] * x + m[o + 9] * y + m[o + 10] * z + m[o + 11]);
  };
  const ref = (v: number, out: THREE.Vector3) => out.set(b.positions[v * 3], b.positions[v * 3 + 1], b.positions[v * 3 + 2]);
  const [A, B, C, P, W, N] = [0, 0, 0, 0, 0, 0].map(() => new THREE.Vector3());
  const tri = new THREE.Triangle();
  /** a point on the triangle (vertices i, j, k) from one pose to the other, with that pose's normal */
  const carry = (i: number, j: number, k: number, p: THREE.Vector3, from: typeof ref, to: typeof ref) => {
    tri.set(from(i, A), from(j, B), from(k, C));
    tri.getBarycoord(p, W);
    tri.set(to(i, A), to(j, B), to(k, C));
    const point = A.clone().multiplyScalar(W.x).addScaledVector(B, W.y).addScaledVector(C, W.z);
    tri.getNormal(N);
    return { point, normal: N.clone() };
  };
  return {
    /** the shown model's box (the bundle's own when it isn't posed) */
    bounds: (): ModelBundle["bounds"] => {
      if (!m) return b.bounds;
      const lo: [number, number, number] = [Infinity, Infinity, Infinity], hi: [number, number, number] = [-Infinity, -Infinity, -Infinity];
      for (let v = 0; v < b.bone.length; v++) {
        posed(v, P);
        lo[0] = Math.min(lo[0], P.x); lo[1] = Math.min(lo[1], P.y); lo[2] = Math.min(lo[2], P.z);
        hi[0] = Math.max(hi[0], P.x); hi[1] = Math.max(hi[1], P.y); hi[2] = Math.max(hi[2], P.z);
      }
      return lo[0] <= hi[0] ? [lo, hi] : b.bounds;
    },
    /** a hit on the shown (posed) triangle as the same spot in the model's own pose */
    toModel: (i: number, j: number, k: number, p: THREE.Vector3) => carry(i, j, k, p, posed, ref),
    /** a point near the surface in the model's own pose (a sticker's corner) as shown */
    toShown: (p: THREE.Vector3): THREE.Vector3 => {
      if (!m) return p.clone();
      // (the nearest triangle: a model has a few thousand)
      let best = Infinity, bi = -1;
      for (let t = 0; t + 2 < b.indices.length; t += 3) {
        tri.set(ref(b.indices[t], A), ref(b.indices[t + 1], B), ref(b.indices[t + 2], C));
        tri.closestPointToPoint(p, P);
        const d = P.distanceToSquared(p);
        if (d < best) (best = d), (bi = t);
      }
      if (bi < 0) return p.clone();
      tri.set(ref(b.indices[bi], A), ref(b.indices[bi + 1], B), ref(b.indices[bi + 2], C));
      tri.closestPointToPoint(p, P);
      const off = p.clone().sub(P);
      const { point } = carry(b.indices[bi], b.indices[bi + 1], b.indices[bi + 2], P, ref, posed);
      // (the hair off the surface the outline sits at, kept)
      return point.add(off);
    },
  };
}
