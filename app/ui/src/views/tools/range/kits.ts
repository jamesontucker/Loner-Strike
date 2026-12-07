// The models the test range draws: looked up and read through the app's own model routes, with
// their animations fetched as they're first played.

import * as THREE from "three";
import { getAnimation, getModel, type Animation, type ModelBundle } from "../assets/assetsApi";
import { applyBones, boneMatrices, modelGeometry, modelMaterials, modelTextures } from "../assets/modelMesh";
import { lookModel, type ModelLook } from "../creatures/creaturesApi";

export type Seqs = { index: number; name: string; fps: number; frames: number };

/** A model ready to draw; several figures can share one. */
export class Kit {
  private anims = new Map<number, Animation | "loading" | "none">();
  private ac = new AbortController();
  readonly textures: THREE.Texture[];
  readonly boneAt = new Map<string, number>();
  constructor(
    readonly item: { folder: string; path: string },
    readonly bundle: ModelBundle,
    readonly seqs: Seqs[],
    readonly picks: ModelLook["picks"],
    private changed: () => void,
  ) {
    bundle.bones.forEach((b, i) => this.boneAt.has(b.name) || this.boneAt.set(b.name, i));
    this.textures = modelTextures(item, bundle, () => this.changed());
  }
  /** a sequence by name */
  find(re: RegExp) {
    return this.seqs.find((s) => re.test(s.name))?.index ?? null;
  }
  /** the game's pick for a move (0 idle, 1 walk, 2 run, 4 flinch, 5 die) */
  pick(i: number) {
    return this.picks?.[i]?.seq ?? null;
  }
  anim(seq: number | null): Animation | null {
    if (seq == null) return null;
    const a = this.anims.get(seq);
    if (!a) {
      this.anims.set(seq, "loading");
      getAnimation(this.item, seq, this.ac.signal).then(
        (x) => {
          this.anims.set(seq, x);
          this.changed();
        },
        () => this.anims.set(seq, "none"),
      );
      return null;
    }
    return typeof a === "string" ? null : a;
  }
  dispose() {
    this.ac.abort();
    this.textures.forEach((t) => t.dispose());
  }
}

export async function loadKit(path: string, changed: () => void, signal: AbortSignal): Promise<Kit | null> {
  const look = await lookModel(path, [], false, signal).catch(() => null);
  if (!look?.model) return null;
  const bundle = await getModel(look.model, signal).catch(() => null);
  if (!bundle || signal.aborted) return null;
  return new Kit(look.model, bundle, look.sequences ?? [], look.picks, changed);
}

/** One drawn copy of a kit: its own pose, glow shell and see-throughness. */
export class Figure {
  readonly group = new THREE.Group();
  private geo: THREE.BufferGeometry;
  private mats: THREE.Material[];
  private shell: THREE.Mesh | null = null;
  private shellMat: THREE.MeshBasicMaterial | null = null;
  private at = "";
  private alpha = 1;
  bones: Float32Array | null = null;
  constructor(readonly kit: Kit) {
    const b = kit.bundle;
    this.geo = modelGeometry(b);
    b.draws.forEach((d, i) => d.model === 0 && d.count > 0 && this.geo.addGroup(d.start, d.count, i));
    this.mats = modelMaterials(b, kit.textures, 0, false);
    const m = new THREE.Mesh(this.geo, this.mats);
    m.frustumCulled = false;
    this.group.add(m);
  }
  /** Shows sequence `seq` at `t` seconds in. `over`: bones given by whoever carries it. */
  pose(seq: number | null, t: number, loop: boolean, over?: (bone: string) => Float32Array | null): boolean {
    const a = this.kit.anim(seq);
    if (!a) return false;
    let f = Math.floor(Math.max(0, t) * (a.fps || 30));
    f = loop ? f % Math.max(1, a.frames) : Math.min(f, a.frames - 1);
    const key = `${seq}:${f}`;
    if (key === this.at && !over) return true;
    this.at = key;
    this.bones = boneMatrices(this.kit.bundle, a, f, over);
    applyBones(this.geo, this.kit.bundle, this.bones);
    return true;
  }
  bone(name: string): Float32Array | null {
    const i = this.kit.boneAt.get(name) ?? -1;
    return i >= 0 && this.bones ? this.bones.subarray(i * 12, i * 12 + 12) : null;
  }
  /** a glow shell as kRenderFxGlowShell draws it, or none */
  glow(rgb: [number, number, number] | null) {
    if (!rgb) {
      if (this.shell) this.shell.visible = false;
      return;
    }
    if (!this.shell) {
      this.shellMat = new THREE.MeshBasicMaterial({ transparent: true, opacity: 0.55, blending: THREE.AdditiveBlending, depthWrite: false });
      this.shellMat.onBeforeCompile = (sh) => {
        sh.vertexShader = sh.vertexShader.replace("#include <begin_vertex>", "vec3 transformed = vec3(position) + normalize(normal) * 1.1;");
      };
      this.shell = new THREE.Mesh(this.geo, this.kit.bundle.draws.map(() => this.shellMat!));
      this.shell.frustumCulled = false;
      this.shell.renderOrder = 2;
      this.group.add(this.shell);
    }
    this.shellMat!.color.setRGB(rgb[0] / 255, rgb[1] / 255, rgb[2] / 255);
    this.shell.visible = true;
  }
  fade(alpha: number) {
    if (alpha === this.alpha) return;
    this.alpha = alpha;
    for (const m of this.mats) {
      m.transparent = alpha < 1 || m.blending === THREE.AdditiveBlending;
      m.opacity = alpha;
      m.needsUpdate = true;
    }
  }
  dispose() {
    this.group.removeFromParent();
    this.geo.dispose();
    this.mats.forEach((m) => m.dispose());
    this.shellMat?.dispose();
  }
}
