// Skin Studio's picture work, in the page (fast enough for textures of at most 512×512): a
// texture's look is its source (the game's texture, or a picture fitted to the texture's size)
// with its color changes and part fills applied in order. The result goes to the app to become
// the 8-bit texture (tools/weaponskins.rs, texquant.rs), which is what the preview shows.

export type Fill = { part: number; color: string; mode: "tint" | "paint" };
export type Look = {
  /** a picture (data URL) fitted to the texture's size; none = the game's texture */
  picture?: string;
  /** degrees */
  hue: number;
  /** -100..100 */
  saturation: number;
  /** -100..100 */
  brightness: number;
  /** a color laid over the whole texture keeping its shading, and how strongly (0..100) */
  tint?: { color: string; amount: number };
  fills: Fill[];
};

/** Quick tints: the era's usual gun and gear finishes, then a few loud ones. The first is the
 *  color pickers' starting color. */
export const TINTS = [
  ["desert", "#c2a36b"],
  ["olive", "#6b7a3a"],
  ["black", "#1d1d1f"],
  ["arctic", "#e8ecef"],
  ["gold", "#d4af37"],
  ["crimson", "#b3202a"],
  ["navy", "#24395c"],
  ["pink", "#ff5fb8"],
] as const;
export const START_COLOR = TINTS[0][1];
export const plainLook = (): Look => ({ hue: 0, saturation: 0, brightness: 0, fills: [] });
export const isPlain = (l: Look | undefined) => !l || (!l.picture && !l.hue && !l.saturation && !l.brightness && !l.tint && l.fills.length === 0);

export function hexRgb(hex: string): [number, number, number] {
  const m = /^#?([0-9a-f]{6})$/i.exec(hex.trim());
  const n = m ? parseInt(m[1], 16) : 0x808080;
  return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
}

export function rgbHsl(r: number, g: number, b: number): [number, number, number] {
  r /= 255; g /= 255; b /= 255;
  const max = Math.max(r, g, b), min = Math.min(r, g, b);
  const l = (max + min) / 2;
  if (max === min) return [0, 0, l];
  const d = max - min;
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min);
  const h = max === r ? (g - b) / d + (g < b ? 6 : 0) : max === g ? (b - r) / d + 2 : (r - g) / d + 4;
  return [h * 60, s, l];
}

export function hslRgb(h: number, s: number, l: number): [number, number, number] {
  h = (((h % 360) + 360) % 360) / 360;
  if (s <= 0) return [l * 255, l * 255, l * 255].map(Math.round) as [number, number, number];
  const q = l < 0.5 ? l * (1 + s) : l + s - l * s;
  const p = 2 * l - q;
  const f = (t: number) => {
    t = (t + 1) % 1;
    if (t < 1 / 6) return p + (q - p) * 6 * t;
    if (t < 1 / 2) return q;
    if (t < 2 / 3) return p + (q - p) * (2 / 3 - t) * 6;
    return p;
  };
  return [f(h + 1 / 3), f(h), f(h - 1 / 3)].map((v) => Math.round(Math.min(1, Math.max(0, v)) * 255)) as [number, number, number];
}

/** A pixel recolored as `color` with its own lightness (shading and detail stay). */
function colorize(r: number, g: number, b: number, color: [number, number, number]): [number, number, number] {
  const [h, s] = rgbHsl(...color);
  const [, , l] = rgbHsl(r, g, b);
  // (lightness kept from the texture, a little lifted so dark metal still shows the color)
  return hslRgb(h, s, Math.min(1, l * 0.85 + 0.08));
}

/** Applies a look to RGBA pixels in place. `parts`: the texture's UV piece per texel (0 = none). */
export function applyLook(px: Uint8ClampedArray, look: Look, parts?: Uint16Array) {
  const hue = look.hue || 0, sat = (look.saturation || 0) / 100, bri = (look.brightness || 0) / 100;
  const tint = look.tint && look.tint.amount > 0 ? { c: hexRgb(look.tint.color), a: Math.min(1, look.tint.amount / 100) } : null;
  const fills = parts ? look.fills.map((f) => ({ ...f, c: hexRgb(f.color) })) : [];
  for (let i = 0, t = 0; i < px.length; i += 4, t++) {
    let r = px[i], g = px[i + 1], b = px[i + 2];
    if (hue || sat) {
      const [h, s, l] = rgbHsl(r, g, b);
      [r, g, b] = hslRgb(h + hue, Math.min(1, Math.max(0, s * (1 + sat))), l);
    }
    if (bri) {
      const k = bri > 0 ? (v: number) => v + (255 - v) * bri : (v: number) => v * (1 + bri);
      r = k(r); g = k(g); b = k(b);
    }
    if (tint) {
      const [cr, cg, cb] = colorize(r, g, b, tint.c);
      r = r + (cr - r) * tint.a; g = g + (cg - g) * tint.a; b = b + (cb - b) * tint.a;
    }
    if (fills.length && parts) {
      const part = parts[t];
      for (const f of fills) {
        if (f.part !== part || part === 0) continue;
        [r, g, b] = f.mode === "paint" ? f.c : colorize(r, g, b, f.c);
      }
    }
    px[i] = r; px[i + 1] = g; px[i + 2] = b;
  }
}

export function loadImage(src: string): Promise<HTMLImageElement> {
  return new Promise((ok, bad) => {
    const img = new Image();
    img.onload = () => ok(img);
    img.onerror = () => bad(new Error("picture"));
    img.src = src;
  });
}

/** A picture fitted to w×h: "stretch" fills it exactly, "cover" keeps its shape and crops. */
export async function fitPicture(src: string, w: number, h: number, how: "stretch" | "cover"): Promise<string> {
  const img = await loadImage(src);
  const c = document.createElement("canvas");
  c.width = w; c.height = h;
  const x = c.getContext("2d")!;
  x.imageSmoothingQuality = "high";
  if (how === "stretch") x.drawImage(img, 0, 0, w, h);
  else {
    const k = Math.max(w / img.width, h / img.height);
    const dw = img.width * k, dh = img.height * k;
    x.drawImage(img, (w - dw) / 2, (h - dh) / 2, dw, dh);
  }
  return c.toDataURL("image/png");
}

/** The texture's look as a PNG data URL (before it becomes 8-bit). */
export async function render(base: string, w: number, h: number, look: Look, parts?: Uint16Array): Promise<string> {
  const img = await loadImage(look.picture || base);
  const c = document.createElement("canvas");
  c.width = w; c.height = h;
  const x = c.getContext("2d", { willReadFrequently: true })!;
  x.drawImage(img, 0, 0, w, h);
  const d = x.getImageData(0, 0, w, h);
  applyLook(d.data, look, parts);
  x.putImageData(d, 0, 0);
  return c.toDataURL("image/png");
}

/** base64 little-endian u16s (the UV pieces the app sends). */
export function decodeParts(b64: string, n: number): Uint16Array {
  const bin = atob(b64);
  const out = new Uint16Array(n);
  for (let i = 0; i < n && i * 2 + 1 < bin.length; i++) out[i] = bin.charCodeAt(i * 2) | (bin.charCodeAt(i * 2 + 1) << 8);
  return out;
}
