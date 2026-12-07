// A 2D-view icon over each weapon and item spawner (ls_weapon_spawner, ls_pickup): what it hands
// out at a glance in the top, front and side views, where a box alone doesn't say: a gun, a
// custom weapon (a gun with a star), an item (a cross), a grenade, or a loot table (a die).
// One small canvas texture per kind, shared; drawn as flat sprites above the entity's box.

import { useMemo } from "react";
import * as THREE from "three";
import { useCustomWeapons, type CustomWeapon } from "../common/WeaponPicker";
import type { DocEntity } from "./editorApi";
import { keyOf, originOf } from "./store";

export type SpawnerIcon = "gun" | "custom" | "item" | "grenade" | "table";

const ITEMS = /^(hp(:\d+)?|vest|vesthelm|kevlar|assault|armor(:\d+)?|ammo|defuser|nvg|medkit)$/;
const GRENADES = /^(he|hegrenade|flash|flashbang|smoke|smokegrenade)$/;

/** Which icon a spawner gets, from what it hands out (null: not a spawner). */
export function spawnerIcon(e: DocEntity, custom: CustomWeapon[]): SpawnerIcon | null {
  const key = e.classname === "ls_weapon_spawner" ? "item" : e.classname === "ls_pickup" ? "kind" : null;
  if (!key) return null;
  const v = (keyOf(e.keys, key) ?? (e.classname === "ls_weapon_spawner" ? "table:default" : "")).trim().toLowerCase();
  if (v.startsWith("table:")) return "table";
  if (v.startsWith("lsw:")) return custom.find((c) => c.name === v.slice(4))?.item ? "item" : "custom";
  if (GRENADES.test(v)) return "grenade";
  if (ITEMS.test(v) || e.classname === "ls_pickup") return "item";
  return "gun";
}

const textures = new Map<SpawnerIcon, THREE.Texture>();
// (the icon sits just above its entity, not on it)
const ICON_CENTER = new THREE.Vector2(0.5, -0.15);

/** The icon's picture: drawn once on a 64px canvas (amber like the spawner's FGD colour). */
function iconTexture(kind: SpawnerIcon): THREE.Texture {
  const had = textures.get(kind);
  if (had) return had;
  const c = document.createElement("canvas");
  c.width = c.height = 64;
  const g = c.getContext("2d")!;
  g.fillStyle = "rgba(20,18,12,0.78)";
  g.beginPath();
  g.arc(32, 32, 30, 0, Math.PI * 2);
  g.fill();
  g.strokeStyle = "#ffaa00";
  g.lineWidth = 3;
  g.stroke();
  g.fillStyle = "#ffcf66";
  if (kind === "gun" || kind === "custom") {
    g.fillRect(10, 22, 30, 10); // body
    g.fillRect(38, 24, 17, 5); // barrel
    g.beginPath(); // grip, raked back
    g.moveTo(14, 31);
    g.lineTo(23, 31);
    g.lineTo(19, 46);
    g.lineTo(10, 46);
    g.fill();
    g.fillRect(27, 31, 6, 8); // magazine
    if (kind === "custom") {
      // a star: made in Weapon Studio
      g.fillStyle = "#7fd4ff";
      g.beginPath();
      for (let i = 0; i < 10; i++) {
        const r = i % 2 ? 4 : 9;
        const a = (Math.PI / 5) * i - Math.PI / 2;
        g.lineTo(46 + r * Math.cos(a), 44 + r * Math.sin(a));
      }
      g.fill();
    }
  } else if (kind === "item") {
    g.fillRect(27, 14, 10, 36);
    g.fillRect(14, 27, 36, 10);
  } else if (kind === "grenade") {
    g.beginPath();
    g.arc(32, 36, 13, 0, Math.PI * 2);
    g.fill();
    g.fillRect(28, 16, 8, 8);
  } else {
    // a die: a loot table rolls it
    g.fillRect(17, 17, 30, 30);
    g.fillStyle = "rgba(20,18,12,0.9)";
    for (const [x, y] of [[24, 24], [40, 24], [32, 32], [24, 40], [40, 40]]) {
      g.beginPath();
      g.arc(x, y, 3, 0, Math.PI * 2);
      g.fill();
    }
  }
  const t = new THREE.CanvasTexture(c);
  t.colorSpace = THREE.SRGBColorSpace;
  textures.set(kind, t);
  return t;
}

const ICON_PX = 26;

/** Sizes a sprite to ICON_PX on screen in the orthographic pane drawing it (each pane has its
 *  own camera and zoom), just before it's drawn. */
function screenSize(this: THREE.Object3D, renderer: THREE.WebGLRenderer, _scene: THREE.Scene, camera: THREE.Camera) {
  const cam = camera as THREE.OrthographicCamera;
  if (!cam.isOrthographicCamera) return;
  const h = renderer.domElement.clientHeight || 1;
  const s = (ICON_PX * (cam.top - cam.bottom)) / cam.zoom / h;
  if (Math.abs(this.scale.x - s) > 1e-3) {
    this.scale.set(s, s, 1);
    this.updateMatrixWorld();
  }
}

/** The icons for a flat pane's spawners (picking passes through to the entity's box). */
export function SpawnerIcons({ ents }: { ents: DocEntity[] }) {
  const custom = useCustomWeapons();
  const list = useMemo(
    () =>
      ents.flatMap((e) => {
        const k = spawnerIcon(e, custom);
        const o = k ? originOf(e.keys) : null;
        return k && o ? [{ id: e.id, k, o }] : [];
      }),
    [ents, custom],
  );
  return (
    <>
      {list.map(({ id, k, o }) => (
        // (a fixed size on screen, so it reads at any zoom; the box underneath keeps the picking)
        <sprite key={id} position={[o[0], o[1], o[2] + 24]} center={ICON_CENTER} scale={[22, 22, 1]} raycast={() => null} renderOrder={5} userData={{ spawnerIcon: k }} onBeforeRender={screenSize}>
          <spriteMaterial map={iconTexture(k)} transparent depthTest={false} depthWrite={false} />
        </sprite>
      ))}
    </>
  );
}
