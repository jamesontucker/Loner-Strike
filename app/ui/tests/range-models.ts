// Small made-up models for the test range's specs, in the format the app's model routes send (LSMB,
// tools/assets.rs): a box of a person or a gun with one bone, and the animations the range plays.
import type { Page, Route } from "@playwright/test";

type Section = { name: string; type: "f32" | "u16" | "u32"; stride: number; data: Float32Array | Uint16Array | Uint32Array };

function lsmb(header: Record<string, unknown>, sections: Section[]): Buffer {
  const make = (at: number) => sections.map((s) => ({ name: s.name, type: s.type, stride: s.stride, offset: (at += 0), length: s.data.byteLength, next: (at += s.data.byteLength + ((4 - (s.data.byteLength % 4)) % 4)) }));
  const size = (n: number) => n + ((4 - (n % 4)) % 4);
  const n = size(Buffer.byteLength(JSON.stringify({ ...header, sections: make(99_999_999) })));
  const list = make(12 + n);
  const out = Buffer.alloc(list[list.length - 1].next);
  out.write("LSMB", 0);
  out.writeUInt32LE(1, 4);
  out.writeUInt32LE(n, 8);
  out.fill(0x20, 12, 12 + n);
  out.write(JSON.stringify({ ...header, sections: list }), 12);
  sections.forEach((s, i) => Buffer.from(s.data.buffer, s.data.byteOffset, s.data.byteLength).copy(out, list[i].offset));
  return out;
}

const SEQS = ["idle1", "walk", "run", "jump", "death1", "shoot1", "reload", "draw"].map((name, index) => ({ index, name, activity: 0, fps: 30, frames: 10 }));

function box(lo: number[], hi: number[]): Buffer {
  const p: number[] = [];
  for (let i = 0; i < 8; i++) p.push(i & 1 ? hi[0] : lo[0], i & 2 ? hi[1] : lo[1], i & 4 ? hi[2] : lo[2]);
  const idx = [0, 1, 3, 0, 3, 2, 4, 6, 7, 4, 7, 5, 0, 4, 5, 0, 5, 1, 2, 3, 7, 2, 7, 6, 0, 2, 6, 0, 6, 4, 1, 5, 7, 1, 7, 3];
  const pos = new Float32Array(p), nor = new Float32Array(p.map((x) => Math.sign(x) * 0.577));
  return lsmb(
    { kind: "model", name: "box", bounds: [lo, hi], bones: [{ name: "root", parent: -1 }], sequences: SEQS, textures: [{ name: "t", width: 1, height: 1, flags: 0, masked: false, additive: false, chrome: false, fullbright: false }], skins: [[0]], bodyparts: [], draws: [{ part: 0, model: 0, mesh: 0, skinRef: 0, start: 0, count: idx.length }] },
    [
      { name: "positions", type: "f32", stride: 3, data: pos }, { name: "normals", type: "f32", stride: 3, data: nor }, { name: "uv", type: "f32", stride: 2, data: new Float32Array(16) }, { name: "local", type: "f32", stride: 3, data: pos },
      { name: "localNormals", type: "f32", stride: 3, data: nor }, { name: "bone", type: "u16", stride: 1, data: new Uint16Array(8) }, { name: "normalBone", type: "u16", stride: 1, data: new Uint16Array(8) }, { name: "indices", type: "u32", stride: 1, data: new Uint32Array(idx) },
    ],
  );
}
const anim = () => {
  const d = new Float32Array(10 * 7);
  for (let f = 0; f < 10; f++) d[f * 7 + 6] = 1;
  return lsmb({ kind: "animation", fps: 30, frames: 10, bones: 1, loop: false }, [{ name: "frames", type: "f32", stride: 7, data: d }]);
};
const PNG = Buffer.from("iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mOcPn16PQAGXgKVZmBVnwAAAABJRU5ErkJggg==", "base64");

/** The model routes faked: every model asked for is there. */
export async function fakeModels(page: Page) {
  const bin = (r: Route, body: Buffer) => r.fulfill({ status: 200, contentType: "application/octet-stream", body });
  await page.route("**/api/tools/creatures/model?**", (r) => {
    const path = new URL(r.request().url()).searchParams.get("models") ?? "";
    return r.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ model: { folder: "cstrike", path }, report: { candidates: [], picked: 0, standIn: false }, sequences: SEQS, picks: [0, 1, 2, null, null, 4].map((seq) => ({ seq, how: "name", missing: false })) }) });
  });
  await page.route("**/api/tools/assets/model?**", (r) => bin(r, r.request().url().includes("player") ? box([-10, -14, -36], [10, 14, 36]) : box([4, -8, -12], [30, -4, -6])));
  await page.route("**/api/tools/assets/model/anim?**", (r) => bin(r, anim()));
  await page.route("**/api/tools/assets/model/tex?**", (r) => r.fulfill({ status: 200, contentType: "image/png", body: PNG }));
}
