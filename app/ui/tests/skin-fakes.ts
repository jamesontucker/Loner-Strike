// Skin Studio with no Rust side (skin-studio-fake.spec.ts): the app's own page (app-fakes.ts) and
// the /api/tools/skins/* routes answered here. The model is a small made-up rifle (three boxes, two
// textures), or with LS_TEST_GAME a real model read from that game (only for screenshots on your
// computer: the game's files never go into the repo).
import { readFileSync, existsSync } from "node:fs";
import { join } from "node:path";
import { deflateSync } from "node:zlib";

// ---- PNG -------------------------------------------------------------------------------------

const CRC = Array.from({ length: 256 }, (_, n) => {
  let c = n;
  for (let k = 0; k < 8; k++) c = c & 1 ? 0xedb88320 ^ (c >>> 1) : c >>> 1;
  return c >>> 0;
});
const crc = (b: Buffer) => {
  let c = 0xffffffff;
  for (const x of b) c = CRC[(c ^ x) & 255] ^ (c >>> 8);
  return (c ^ 0xffffffff) >>> 0;
};
function chunk(t: string, d: Buffer) {
  const len = Buffer.alloc(4);
  len.writeUInt32BE(d.length);
  const td = Buffer.concat([Buffer.from(t), d]);
  const c = Buffer.alloc(4);
  c.writeUInt32BE(crc(td));
  return Buffer.concat([len, td, c]);
}
/** RGBA pixels as a PNG data URL. */
export function pngUrl(w: number, h: number, rgba: Uint8Array): string {
  const rows: Buffer[] = [];
  for (let y = 0; y < h; y++) rows.push(Buffer.concat([Buffer.from([0]), Buffer.from(rgba.subarray(y * w * 4, (y + 1) * w * 4))]));
  const ihdr = Buffer.alloc(13);
  ihdr.writeUInt32BE(w, 0);
  ihdr.writeUInt32BE(h, 4);
  ihdr[8] = 8;
  ihdr[9] = 6;
  const png = Buffer.concat([Buffer.from([0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a]), chunk("IHDR", ihdr), chunk("IDAT", deflateSync(Buffer.concat(rows))), chunk("IEND", Buffer.alloc(0))]);
  return `data:image/png;base64,${png.toString("base64")}`;
}

// ---- a model as the app sends it ---------------------------------------------------------------

type Tex = { name: string; width: number; height: number; flags: number; masked: boolean; rgba: Uint8Array };
type Built = {
  name: string;
  textures: Tex[];
  /** per triangle corner: position, normal, uv (0..1), bone, local position, texture */
  pos: number[]; nrm: number[]; uv: number[]; bone: number[]; local: number[];
  draws: { part: number; model: number; mesh: number; skinRef: number; start: number; count: number }[];
  skins: number[][];
  bones: { name: string; parent: number }[];
  /** per texture, its triangles' texel corners (for the parts map) */
  tris: [number, number][][][];
  sequences?: { name: string; fps: number; frames: number; loop: boolean; activity: number; group: number }[];
  /** a real model's frames: (sequence, frame) -> per bone x y z qx qy qz qw */
  frames?: (seq: number) => { fps: number; frames: number; loop: boolean; data: Float32Array } | null;
};

function lsmb(b: Built): Buffer {
  const lo = [Infinity, Infinity, Infinity], hi = [-Infinity, -Infinity, -Infinity];
  for (let i = 0; i < b.pos.length; i += 3) for (let k = 0; k < 3; k++) (lo[k] = Math.min(lo[k], b.pos[i + k])), (hi[k] = Math.max(hi[k], b.pos[i + k]));
  const n = b.pos.length / 3;
  const parts: [string, "f32" | "u32" | "u16", ArrayLike<number>][] = [
    ["positions", "f32", b.pos], ["normals", "f32", b.nrm], ["uv", "f32", b.uv], ["local", "f32", b.local], ["localNormals", "f32", b.nrm],
    ["bone", "u16", b.bone], ["normalBone", "u16", b.bone], ["indices", "u32", Array.from({ length: n }, (_, i) => i)],
  ];
  const bufs: Buffer[] = [];
  const sections: { name: string; offset: number; length: number; type: string }[] = [];
  let off = 0;
  for (const [name, type, data] of parts) {
    const arr = type === "f32" ? new Float32Array(data) : type === "u32" ? new Uint32Array(data) : new Uint16Array(data);
    let buf = Buffer.from(arr.buffer, arr.byteOffset, arr.byteLength);
    sections.push({ name, offset: off, length: buf.length, type });
    if (buf.length % 4) buf = Buffer.concat([buf, Buffer.alloc(4 - (buf.length % 4))]);
    bufs.push(buf);
    off += buf.length;
  }
  const header = (base: number) => ({
    name: b.name, draws: b.draws, skins: b.skins, bones: b.bones, sequences: b.sequences ?? [], bodyparts: [{ name: "body", base: 1, models: [{ name: "m", triangles: n / 3 }] }],
    textures: b.textures.map((t) => ({ name: t.name, width: t.width, height: t.height, flags: t.flags, masked: t.masked, additive: false, chrome: false, fullbright: false })),
    bounds: [lo, hi], sections: sections.map((s) => ({ ...s, offset: s.offset + base })),
  });
  // (the sections' offsets count from the file's start: the header's length is found first)
  let json = Buffer.from(JSON.stringify(header(0)));
  let base = 0;
  for (let i = 0; i < 3; i++) {
    base = 12 + json.length + ((4 - ((12 + json.length) % 4)) % 4);
    json = Buffer.from(JSON.stringify(header(base)));
  }
  const pad = base - 12 - json.length;
  json = Buffer.concat([json, Buffer.from(" ".repeat(Math.max(0, pad)))]);
  const head = Buffer.alloc(12);
  head.write("LSMB", 0);
  head.writeUInt32LE(1, 4);
  head.writeUInt32LE(json.length, 8);
  return Buffer.concat([head, json, ...bufs]);
}

/** The UV pieces per texel (1.. per piece, 0 none), as the app sends them: base64 u16s. */
function islands(t: Tex, tris: [number, number][][]): string {
  // triangles sharing a texel corner are one piece
  const parent = tris.map((_, i) => i);
  const find = (i: number): number => (parent[i] === i ? i : (parent[i] = find(parent[i])));
  const seen = new Map<string, number>();
  tris.forEach((tri, i) => tri.forEach(([s, u]) => {
    const k = `${s},${u}`;
    const j = seen.get(k);
    if (j === undefined) seen.set(k, i);
    else parent[find(i)] = find(j);
  }));
  const id = new Map<number, number>();
  const out = new Uint16Array(t.width * t.height);
  tris.forEach((tri, i) => {
    const root = find(i);
    if (!id.has(root)) id.set(root, id.size + 1);
    const p = id.get(root)!;
    const xs = tri.map((c) => c[0]), ys = tri.map((c) => c[1]);
    const [x0, x1] = [Math.max(0, Math.floor(Math.min(...xs))), Math.min(t.width - 1, Math.ceil(Math.max(...xs)))];
    const [y0, y1] = [Math.max(0, Math.floor(Math.min(...ys))), Math.min(t.height - 1, Math.ceil(Math.max(...ys)))];
    const [a, b, c] = tri;
    const area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    for (let y = y0; y <= y1; y++)
      for (let x = x0; x <= x1; x++) {
        const px = x + 0.5, py = y + 0.5;
        const w0 = (b[0] - px) * (c[1] - py) - (c[0] - px) * (b[1] - py);
        const w1 = (c[0] - px) * (a[1] - py) - (a[0] - px) * (c[1] - py);
        const w2 = (a[0] - px) * (b[1] - py) - (b[0] - px) * (a[1] - py);
        const inside = area >= 0 ? w0 >= -1 && w1 >= -1 && w2 >= -1 : w0 <= 1 && w1 <= 1 && w2 <= 1;
        if (inside) out[y * t.width + x] = p;
      }
  });
  return Buffer.from(out.buffer).toString("base64");
}

// ---- the made-up rifle ---------------------------------------------------------------------------

function made(): Built {
  const tex = (name: string, w: number, h: number, f: (x: number, y: number) => [number, number, number]): Tex => {
    const rgba = new Uint8Array(w * h * 4);
    for (let y = 0; y < h; y++) for (let x = 0; x < w; x++) rgba.set([...f(x, y), 255], (y * w + x) * 4);
    return { name, width: w, height: h, flags: 0, masked: false, rgba };
  };
  const textures = [
    tex("body.bmp", 128, 64, (x, y) => (x < 64 ? [70 + ((x * 7 + y * 3) % 18), 72, 68] : [40 + (y % 8), 42, 46])),
    tex("magazine.bmp", 64, 64, (x, y) => [52 + ((x + y) % 10), 54, 58]),
  ];
  const b: Built = { name: "v_fake", textures, pos: [], nrm: [], uv: [], bone: [], local: [], draws: [], skins: [[0, 1]], bones: [{ name: "Bip01", parent: -1 }], tris: [[], []] };
  // a box over a rect of its texture: [x0..x1, y0..y1, z0..z1], uv rect [u0, v0, u1, v1] in texels
  const box = (t: number, lo: number[], hi: number[], r: number[]) => {
    const T = textures[t];
    const faces: [number[], number[][]][] = [
      [[1, 0, 0], [[hi[0], lo[1], lo[2]], [hi[0], hi[1], lo[2]], [hi[0], hi[1], hi[2]], [hi[0], lo[1], hi[2]]]],
      [[-1, 0, 0], [[lo[0], hi[1], lo[2]], [lo[0], lo[1], lo[2]], [lo[0], lo[1], hi[2]], [lo[0], hi[1], hi[2]]]],
      [[0, 1, 0], [[hi[0], hi[1], lo[2]], [lo[0], hi[1], lo[2]], [lo[0], hi[1], hi[2]], [hi[0], hi[1], hi[2]]]],
      [[0, -1, 0], [[lo[0], lo[1], lo[2]], [hi[0], lo[1], lo[2]], [hi[0], lo[1], hi[2]], [lo[0], lo[1], hi[2]]]],
      [[0, 0, 1], [[lo[0], lo[1], hi[2]], [hi[0], lo[1], hi[2]], [hi[0], hi[1], hi[2]], [lo[0], hi[1], hi[2]]]],
      [[0, 0, -1], [[lo[0], hi[1], lo[2]], [hi[0], hi[1], lo[2]], [hi[0], lo[1], lo[2]], [lo[0], lo[1], lo[2]]]],
    ];
    const start = b.pos.length / 3;
    faces.forEach(([n, q], fi) => {
      // each face its own slice of the rect (so the parts map has pieces)
      const fw = (r[2] - r[0]) / 6;
      const u0 = r[0] + fi * fw, u1 = u0 + fw - 1;
      const corner = [[u0, r[1]], [u1, r[1]], [u1, r[3]], [u0, r[3]]];
      for (const tri of [[0, 1, 2], [0, 2, 3]]) {
        const tc: [number, number][] = [];
        for (const k of tri) {
          b.pos.push(...q[k]);
          b.local.push(...q[k]);
          b.nrm.push(...n);
          b.uv.push(corner[k][0] / T.width, corner[k][1] / T.height);
          b.bone.push(0);
          tc.push([corner[k][0], corner[k][1]]);
        }
        b.tris[t].push(tc);
      }
    });
    b.draws.push({ part: 0, model: 0, mesh: b.draws.length, skinRef: t, start, count: b.pos.length / 3 - start });
  };
  box(0, [-6, -1.5, -2], [10, 1.5, 2], [0, 0, 64, 64]);
  box(0, [10, -0.6, 0.4], [26, 0.6, 1.6], [64, 0, 128, 32]);
  box(1, [2, -1.2, -9], [5, 1.2, -2], [0, 0, 64, 64]);
  return b;
}

// ---- a real model (LS_TEST_GAME, screenshots only) ------------------------------------------------

function angleQuat(ang: number[]): [number, number, number, number] {
  const [sr, cr] = [Math.sin(ang[0] / 2), Math.cos(ang[0] / 2)];
  const [sp, cp] = [Math.sin(ang[1] / 2), Math.cos(ang[1] / 2)];
  const [sy, cy] = [Math.sin(ang[2] / 2), Math.cos(ang[2] / 2)];
  return [sr * cp * cy - cr * sp * sy, cr * sp * cy + sr * cp * sy, cr * cp * sy - sr * sp * cy, cr * cp * cy + sr * sp * sy];
}

function quatMatrix(pos: number[], ang: number[]): number[] {
  const [sr, cr] = [Math.sin(ang[0] / 2), Math.cos(ang[0] / 2)];
  const [sp, cp] = [Math.sin(ang[1] / 2), Math.cos(ang[1] / 2)];
  const [sy, cy] = [Math.sin(ang[2] / 2), Math.cos(ang[2] / 2)];
  const x = sr * cp * cy - cr * sp * sy, y = cr * sp * cy + sr * cp * sy, z = cr * cp * sy - sr * sp * cy, w = cr * cp * cy + sr * sp * sy;
  // row-major 3x4
  return [
    1 - 2 * (y * y + z * z), 2 * (x * y - w * z), 2 * (x * z + w * y), pos[0],
    2 * (x * y + w * z), 1 - 2 * (x * x + z * z), 2 * (y * z - w * x), pos[1],
    2 * (x * z - w * y), 2 * (y * z + w * x), 1 - 2 * (x * x + y * y), pos[2],
  ];
}
function concat(a: number[], b: number[]): number[] {
  const o = new Array(12).fill(0);
  for (let r = 0; r < 3; r++) {
    for (let c = 0; c < 4; c++) o[r * 4 + c] = a[r * 4] * b[c] + a[r * 4 + 1] * b[4 + c] + a[r * 4 + 2] * b[8 + c];
    o[r * 4 + 3] += a[r * 4 + 3];
  }
  return o;
}
const xf = (m: number[], v: number[], rot = false) => [0, 1, 2].map((r) => m[r * 4] * v[0] + m[r * 4 + 1] * v[1] + m[r * 4 + 2] * v[2] + (rot ? 0 : m[r * 4 + 3]));

function real(file: string): Built {
  const d = readFileSync(file);
  const i32 = (o: number) => d.readInt32LE(o), f32 = (o: number) => d.readFloatLE(o);
  const str = (o: number, n: number) => d.subarray(o, o + n).toString("latin1").replace(/\0.*$/s, "");
  const [numbones, boneindex] = [i32(140), i32(144)];
  const [numtex, texindex] = [i32(180), i32(184)];
  const [numskinref, numfam, skinindex] = [i32(192), i32(196), i32(200)];
  const [numbody, bodyindex] = [i32(204), i32(208)];
  const bones: { name: string; parent: number }[] = [];
  const mats: number[][] = [];
  for (let i = 0; i < numbones; i++) {
    const o = boneindex + i * 112;
    const parent = i32(o + 32);
    const v = Array.from({ length: 6 }, (_, k) => f32(o + 64 + k * 4));
    const m = quatMatrix(v.slice(0, 3), v.slice(3));
    mats.push(parent >= 0 ? concat(mats[parent], m) : m);
    bones.push({ name: str(o, 32), parent });
  }
  const textures: Tex[] = [];
  for (let i = 0; i < numtex; i++) {
    const o = texindex + i * 80;
    const [flags, w, h, idx] = [i32(o + 64), i32(o + 68), i32(o + 72), i32(o + 76)];
    const pal = d.subarray(idx + w * h, idx + w * h + 768);
    const rgba = new Uint8Array(w * h * 4);
    for (let p = 0; p < w * h; p++) {
      const c = d[idx + p];
      rgba.set([pal[c * 3], pal[c * 3 + 1], pal[c * 3 + 2], flags & 0x40 && c === 255 ? 0 : 255], p * 4);
    }
    textures.push({ name: str(o, 64), width: w, height: h, flags, masked: !!(flags & 0x40), rgba });
  }
  const skins: number[][] = [];
  for (let f = 0; f < numfam; f++) skins.push(Array.from({ length: numskinref }, (_, r) => d.readInt16LE(skinindex + (f * numskinref + r) * 2)));
  const b: Built = { name: str(8, 64), textures, pos: [], nrm: [], uv: [], bone: [], local: [], draws: [], skins, bones, tris: textures.map(() => []) };
  // sequences (176 bytes each) and their frames from the file's own animation (sequence group 0)
  const [numseq, seqindex] = [i32(164), i32(168)];
  const seqAt = (q: number) => seqindex + q * 176;
  b.sequences = Array.from({ length: numseq }, (_, q) => {
    const o = seqAt(q);
    return { name: str(o, 32), fps: f32(o + 32), frames: i32(o + 56), loop: !!(i32(o + 36) & 1), activity: i32(o + 40), group: i32(o + 156) };
  });
  b.frames = (q) => {
    const sq = b.sequences![q];
    if (!sq || sq.group !== 0) return null;
    const animindex = i32(seqAt(q) + 124);
    const data = new Float32Array(sq.frames * numbones * 7);
    for (let f = 0; f < sq.frames; f++)
      for (let bi = 0; bi < numbones; bi++) {
        const bo = boneindex + bi * 112;
        const ao = animindex + bi * 12;
        const v = Array.from({ length: 6 }, (_, j) => {
          let val = f32(bo + 64 + j * 4);
          const off = d.readUInt16LE(ao + j * 2);
          if (off) {
            let p = ao + off, k = f;
            // (run-length coded: valid values, then total frames the run covers)
            while (d[p + 1] <= k) {
              k -= d[p + 1];
              p += (d[p] + 1) * 2;
              if (d[p + 1] === 0) break;
            }
            const raw = d[p] > k ? d.readInt16LE(p + (k + 1) * 2) : d.readInt16LE(p + d[p] * 2);
            val += raw * f32(bo + 88 + j * 4);
          }
          return val;
        });
        data.set([v[0], v[1], v[2], ...angleQuat(v.slice(3))], (f * numbones + bi) * 7);
      }
    return { fps: sq.fps, frames: sq.frames, loop: sq.loop, data };
  };
  for (let p = 0; p < numbody; p++) {
    const bo = bodyindex + p * 76;
    const modelindex = i32(bo + 72);
    // (the first model of each part)
    const mo = modelindex;
    const [nummesh, meshindex, , vertinfo, vertindex, , norminfo, normindex] = [i32(mo + 72), i32(mo + 76), i32(mo + 80), i32(mo + 84), i32(mo + 88), i32(mo + 92), i32(mo + 96), i32(mo + 100)];
    for (let m = 0; m < nummesh; m++) {
      const me = meshindex + m * 20;
      const [triindex, skinref] = [i32(me + 4), i32(me + 8)];
      const T = textures[skins[0]?.[skinref] ?? skinref];
      if (!T) continue;
      const start = b.pos.length / 3;
      let o = triindex;
      for (;;) {
        let n = d.readInt16LE(o);
        o += 2;
        if (n === 0) break;
        const fan = n < 0;
        n = Math.abs(n);
        const vs: number[][] = [];
        for (let k = 0; k < n; k++, o += 8) vs.push([d.readInt16LE(o), d.readInt16LE(o + 2), d.readInt16LE(o + 4), d.readInt16LE(o + 6)]);
        for (let k = 2; k < n; k++) {
          const tri = fan ? [vs[0], vs[k - 1], vs[k]] : k % 2 ? [vs[k - 1], vs[k - 2], vs[k]] : [vs[k - 2], vs[k - 1], vs[k]];
          const tc: [number, number][] = [];
          for (const [vi, ni, s, t] of tri) {
            const bone = d[vertinfo + vi];
            const lv = [0, 1, 2].map((k) => f32(vertindex + vi * 12 + k * 4));
            const ln = [0, 1, 2].map((k) => f32(normindex + ni * 12 + k * 4));
            b.pos.push(...xf(mats[bone], lv));
            b.nrm.push(...xf(mats[bone], ln, true));
            b.local.push(...lv);
            b.bone.push(bone);
            b.uv.push(s / T.width, t / T.height);
            tc.push([s, t]);
          }
          b.tris[textures.indexOf(T)].push(tc);
        }
      }
      void norminfo;
      b.draws.push({ part: p, model: 0, mesh: m, skinRef: skinref, start, count: b.pos.length / 3 - start });
    }
  }
  return b;
}

// ---- the routes ----------------------------------------------------------------------------------

const cache = new Map<string, Built>();
function model(path: string): Built {
  let m = cache.get(path);
  if (!m) {
    const game = process.env.LS_TEST_GAME;
    const file = game && join(game, "cstrike", path);
    m = file && existsSync(file) ? real(file) : made();
    cache.set(path, m);
  }
  return m;
}

const STOCK = [["ak47", "AK-47"], ["m4a1", "M4A1"], ["awp", "AWP"], ["deagle", "Desert Eagle"], ["usp", "USP"], ["glock18", "Glock-18"], ["knife", "Knife"]];
export function skinWeapons() {
  const slots = (id: string) => ["v", "p", "w"].map((s) => ({ slot: s, path: `models/${s}_${id}.mdl`, exists: true }));
  return {
    game: "cstrike",
    weapons: [
      ...STOCK.map(([id, label]) => ({ id, label, custom: false, kind: "weapon", models: slots(id) })),
      { id: "custom:pink_rifle", label: "pink_rifle", custom: true, base: "ak47", kind: "weapon", models: slots("ak47") },
      { id: "player:gign", label: "GIGN", custom: false, kind: "player", team: "ct", models: [{ slot: "m", path: "models/player/gign/gign.mdl", exists: true }] },
      { id: "player:leet", label: "Leet Krew", custom: false, kind: "player", team: "t", models: [{ slot: "m", path: "models/player/leet/leet.mdl", exists: true }] },
      { id: "hands", label: "Hands", custom: false, kind: "hands", models: [{ slot: "v", path: "models/v_ak47.mdl", exists: true }] },
    ],
  };
}
/** A model's parts as the app names them (tools/skinparts.rs), made up from its texture names: each
 *  texture is one part (body.bmp: Body, magazine.bmp: Magazine, view_glove.bmp: Gloves...). */
const PART_WORDS: [RegExp, string, string][] = [
  [/glove/i, "gloves", "Gloves"], [/finger/i, "fingers", "Fingers"], [/view_skin|wrist/i, "skin", "Bare skin"], [/sleeve/i, "sleeves", "Sleeves"],
  [/silenc|supress/i, "silencer", "Silencer"], [/barrel/i, "barrel", "Barrel"], [/slide/i, "slide", "Slide"], [/scope/i, "scope", "Scope"],
  [/sight|reticle/i, "sights", "Sights"], [/mag|clip/i, "magazine", "Magazine"], [/stock/i, "stock", "Stock"], [/forearm|handguard/i, "handguard", "Handguard"],
  [/wood/i, "wood", "Wood"], [/handle|grip/i, "grip", "Grip"],
];
function modelParts(path: string) {
  const m = model(path);
  const parts: { id: string; name: string; textures: number[] }[] = [];
  const labels = m.textures.map((t, i) => {
    const [, id, name] = PART_WORDS.find(([r]) => r.test(t.name)) ?? [null, "body", "Body"];
    let k = parts.findIndex((p) => p.id === id);
    if (k < 0) k = parts.push({ id, name, textures: [] }) - 1;
    parts[k].textures.push(i);
    return Buffer.alloc(t.width * t.height, k + 1).toString("base64");
  });
  return { parts, labels };
}
export function modelTextures(path: string) {
  const m = model(path);
  const p = modelParts(path);
  return {
    path,
    name: m.name,
    parts: p.parts,
    textures: m.textures.map((t, index) => ({ index, name: t.name, width: t.width, height: t.height, flags: t.flags, masked: t.masked, chrome: false, png: pngUrl(t.width, t.height, t.rgba), islands: islands(t, m.tris[index]), parts: p.labels[index] })),
  };
}
/** GET /api/tools/skins/parts: the parts in plain words, for agents */
export function partsAnswer(path: string) {
  const m = model(path);
  const p = modelParts(path);
  return { path, parts: p.parts.map((x) => ({ ...x, textures: x.textures.map((i) => ({ index: i, name: m.textures[i].name })), texels: x.textures.reduce((n, i) => n + m.textures[i].width * m.textures[i].height, 0) })) };
}
export const modelBundle = (path: string) => lsmb(model(path));

/** How far a point is from the model's surface in its own pose (model units). */
export function offSurface(path: string, p: [number, number, number]): number {
  const m = model(path);
  const v = (i: number) => [m.pos[i * 3], m.pos[i * 3 + 1], m.pos[i * 3 + 2]];
  const sub = (a: number[], b: number[]) => a.map((x, k) => x - b[k]);
  const dot = (a: number[], b: number[]) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
  let best = Infinity;
  for (let t = 0; t + 2 < m.pos.length / 3; t += 3) {
    // (closest point on the triangle, by sampling its barycentric grid: plenty for a test)
    const [a, b, c] = [v(t), v(t + 1), v(t + 2)];
    const ab = sub(b, a), ac = sub(c, a);
    for (let i = 0; i <= 12; i++)
      for (let j = 0; i + j <= 12; j++) {
        const q = a.map((x, k) => x + (ab[k] * i) / 12 + (ac[k] * j) / 12);
        const d = sub(p, q);
        best = Math.min(best, Math.sqrt(dot(d, d)));
      }
  }
  return best;
}

/** A sequence's frames as the app's anim route sends them (LSMB: header + "frames" f32). */
export function modelAnim(path: string, seq: number): Buffer | null {
  const m = model(path);
  const a = m.frames?.(seq);
  if (!a) return null;
  const body = Buffer.from(a.data.buffer, a.data.byteOffset, a.data.byteLength);
  const head = (base: number) => JSON.stringify({ kind: "animation", sequence: seq, fps: a.fps, frames: a.frames, bones: m.bones.length, loop: a.loop, sections: [{ name: "frames", offset: base, length: body.length, type: "f32" }] });
  let base = 0;
  let json = "";
  for (let i = 0; i < 3; i++) {
    json = head(base);
    base = 12 + json.length + ((4 - ((12 + json.length) % 4)) % 4);
  }
  json = head(base).padEnd(base - 12, " ");
  const h = Buffer.alloc(12);
  h.write("LSMB", 0);
  h.writeUInt32LE(1, 4);
  h.writeUInt32LE(json.length, 8);
  return Buffer.concat([h, Buffer.from(json), body]);
}

/** Answers for a page (Playwright's route): JSON, bytes, or undefined for "not a skins route". */
// the saved skins' whole files (what /api/tools/skins/get gives back), per test's saved list
const FILES = new WeakMap<Record<string, unknown>[], Map<string, Record<string, unknown>>>();

export function skinsAnswer(path: string, search: URLSearchParams, body: Record<string, unknown> | null, saved: Record<string, unknown>[]): { json?: unknown; bytes?: Buffer } | undefined {
  if (path === "/api/tools/assets/model/anim") {
    const a = modelAnim(search.get("path") ?? "", Number(search.get("seq") ?? 0));
    return a ? { bytes: a } : { json: { error: "no such sequence" } };
  }
  if (!path.startsWith("/api/tools/skins/")) return undefined;
  const what = path.slice("/api/tools/skins/".length);
  switch (what) {
    case "weapons": return { json: skinWeapons() };
    case "model": return { json: modelTextures(search.get("path") ?? "") };
    case "parts": return { json: partsAnswer(search.get("path") ?? "") };
    case "bundle": return { bytes: modelBundle(search.get("path") ?? "") };
    // (the page's own colors as the 8-bit result: close enough for the page)
    case "quantize": return { json: { png: body?.png, colors: 211 } };
    case "list": return { json: { game: "cstrike", skins: saved } };
    case "save": {
      const id = String(body?.id ?? `s${saved.length + 1}`);
      const i = saved.findIndex((s) => s.id === id);
      const row = { id, name: body?.name, weapon: body?.weapon, created: 1, applied: false, textures: 1 };
      if (i >= 0) saved[i] = row;
      else saved.push(row);
      if (!FILES.has(saved)) FILES.set(saved, new Map());
      FILES.get(saved)!.set(id, { ...(body ?? {}), id });
      return { json: { ok: true, id } };
    }
    // (Community's Publish draws the saved skin from its file: skinsApi getSkin)
    case "get": {
      const f = FILES.get(saved)?.get(search.get("id") ?? "");
      return { json: f ?? { error: "That skin isn't saved." } };
    }
    case "apply": return { json: { ok: true, files: 3 } };
    case "decals": return { json: { textures: [], outlines: [] } };
    case "spot": return { json: { point: [4, 1.6, 0], normal: [0, 1, 0], width: 4, height: 4, angle: 0 } };
    case "servers": return { json: { servers: [] } };
    default: return { json: { ok: true } };
  }
}
