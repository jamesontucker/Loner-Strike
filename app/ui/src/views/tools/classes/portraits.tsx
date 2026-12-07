// Small pictures of player models (the class cards, the Look tab): each model is drawn once, a
// little at a time in one small 3D view that goes away when nothing is left to draw.

import { useEffect, useRef, useState } from "react";
import * as THREE from "three";
import { canDraw, raw } from "../assets/modelMesh";
import { Figure, loadKit } from "../range/kits";
import { ROOT_ROTATION } from "../viewer/coords";

const SIZE = 144;
const done = new Map<string, string | null>();
const asked = new Map<string, Promise<string | null>>();
let line: Promise<unknown> = Promise.resolve();
let gl: THREE.WebGLRenderer | null = null;
let idle = 0;

const wait = (ms: number) => new Promise((ok) => setTimeout(ok, ms));

async function draw(path: string): Promise<string | null> {
  if (!canDraw()) return null;
  const kit = await loadKit(path, () => undefined, new AbortController().signal);
  if (!kit) return null;
  const fig = new Figure(kit);
  try {
    const seq = kit.pick(0) ?? kit.find(/^idle/i) ?? 0;
    for (let i = 0; i < 60 && !(fig.pose(seq, 0, false) && kit.textures.every((t) => t.image)); i++) await wait(50);
    if (!gl) {
      gl = new THREE.WebGLRenderer({ antialias: true, alpha: true, preserveDrawingBuffer: true, powerPreference: "low-power" });
      gl.outputColorSpace = THREE.LinearSRGBColorSpace;
      gl.setSize(SIZE, SIZE, false);
    }
    const scene = new THREE.Scene();
    scene.add(new THREE.AmbientLight(0xffffff, 1.5), new THREE.HemisphereLight(0xffffff, raw(0x8a8578), 1.3));
    const sun = new THREE.DirectionalLight(0xffffff, 1.4);
    sun.position.set(0.8, 1, 0.5);
    scene.add(sun);
    const root = new THREE.Group();
    root.rotation.set(...ROOT_ROTATION);
    root.add(fig.group);
    scene.add(root);
    // head and shoulders, from the front and a little to the side
    const cam = new THREE.PerspectiveCamera(19, 1, 2, 600);
    cam.position.set(104, 24, 36);
    cam.lookAt(1, 14, -1);
    gl.render(scene, cam);
    return gl.domElement.toDataURL("image/png");
  } finally {
    fig.dispose();
    kit.dispose();
  }
}

function portrait(path: string): Promise<string | null> {
  let p = asked.get(path);
  if (!p) {
    clearTimeout(idle);
    p = line.then(() => draw(path).catch(() => null)).then((url) => {
      done.set(path, url);
      // (one that failed is tried again the next time it's shown)
      if (!url) asked.delete(path);
      clearTimeout(idle);
      idle = window.setTimeout(() => {
        gl?.dispose();
        gl?.forceContextLoss();
        gl = null;
      }, 4000);
      return url;
    });
    line = p;
    asked.set(path, p);
  }
  return p;
}

/** A model's picture, drawn once it's on screen; a plain outline until then. */
export function Portrait({ path }: { path: string }) {
  const ref = useRef<HTMLSpanElement>(null);
  const [url, setUrl] = useState<string | null>(() => done.get(path) ?? null);
  useEffect(() => {
    setUrl(done.get(path) ?? null);
    if (!path || done.get(path) || !ref.current) return;
    let on = true;
    const see = new IntersectionObserver(([e]) => {
      if (!e.isIntersecting) return;
      see.disconnect();
      void portrait(path).then((u) => on && setUrl(u));
    });
    see.observe(ref.current);
    return () => {
      on = false;
      see.disconnect();
    };
  }, [path]);
  return (
    <span ref={ref} className="cl-face" aria-hidden="true">
      {url ? (
        <img src={url} alt="" draggable={false} />
      ) : (
        <svg viewBox="0 0 24 24" fill="currentColor">
          <circle cx="12" cy="9" r="4" />
          <path d="M3.5 24c0-6 3.8-9.5 8.5-9.5s8.5 3.5 8.5 9.5z" />
        </svg>
      )}
    </span>
  );
}
