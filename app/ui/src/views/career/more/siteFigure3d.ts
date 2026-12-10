// The clan sites' banner and roster pictures (loaded on first use, with three): a player's model
// standing full length with his gun, on its own offscreen renderer (the portraits keep theirs).
import * as THREE from "three";
import { lights, makeFigure } from "../models3d";

let renderer: THREE.WebGLRenderer | null = null;
let queue: Promise<unknown> = Promise.resolve();

/** A full-length picture of a model, `w` x `h` pixels, as a PNG data URL (transparent around it) */
export function renderFigure(model: string, game: string, gun: string, w: number, h: number): Promise<string | null> {
  const run = queue.then(async () => {
    const fig = await makeFigure(model, game, gun);
    if (!fig) return null;
    try {
      if (!renderer) {
        renderer = new THREE.WebGLRenderer({ alpha: true, antialias: true, preserveDrawingBuffer: true });
        renderer.outputColorSpace = THREE.LinearSRGBColorSpace;
        renderer.toneMapping = THREE.NoToneMapping;
        renderer.setClearColor(0x000000, 0);
      }
      renderer.setPixelRatio(1);
      renderer.setSize(w, h, false);
      const scene = new THREE.Scene();
      lights(scene);
      // (GoldSrc z up into three's y up; turned a little toward the viewer, gun forward)
      fig.group.rotation.set(-Math.PI / 2, 0, 0);
      const holder = new THREE.Group();
      holder.add(fig.group);
      holder.rotation.y = -Math.PI / 2 + 0.55;
      scene.add(holder);
      const mid = fig.feet + fig.height / 2;
      const fov = 26;
      const cam = new THREE.PerspectiveCamera(fov, w / h, 1, 2000);
      const dist = (fig.height * 0.56) / Math.tan(((fov / 2) * Math.PI) / 180);
      cam.position.set(6, mid + 6, dist);
      cam.lookAt(new THREE.Vector3(0, mid - 1, 0));
      renderer.render(scene, cam);
      return renderer.domElement.toDataURL("image/png");
    } finally {
      fig.dispose();
    }
  });
  queue = run.catch(() => null);
  return run;
}
