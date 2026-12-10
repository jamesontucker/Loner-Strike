// Sticker pictures made in the page: text in one of the app's own fonts, simple shapes, and a
// picture fitted to at most 1024 pixels a side. Each becomes a PNG (data URL) the app projects
// onto the model (goldsrc/decal.rs). Career's earned looks use textSticker too.

export type FontKey = "cs" | "stencil" | "tech" | "block";
export const FONTS: Record<FontKey, { family: string; weight: number; label: string }> = {
  cs: { family: '"Counter-Strike"', weight: 400, label: "Counter-Strike" },
  stencil: { family: '"Big Shoulders Stencil Display"', weight: 800, label: "Stencil" },
  tech: { family: '"Play"', weight: 700, label: "Tech" },
  block: { family: '"Barlow Semi Condensed"', weight: 700, label: "Block" },
};
export type ShapeKey = "stripe" | "stripes" | "circle" | "star" | "chevron" | "tag";
export const SHAPES: ShapeKey[] = ["stripe", "stripes", "circle", "star", "chevron", "tag"];

export type TextSpec = { text: string; font: FontKey; color: string; outline?: string | null };
export type ShapeSpec = { shape: ShapeKey; color: string; color2?: string | null };

const MAX = 1024;

function canvas(w: number, h: number) {
  const c = document.createElement("canvas");
  c.width = w;
  c.height = h;
  const g = c.getContext("2d");
  if (!g) throw new Error("no 2D drawing");
  return { c, g };
}

/** Text as a sticker picture: tight to the letters, a see-through background. */
export async function textSticker(t: TextSpec): Promise<{ png: string; width: number; height: number }> {
  const f = FONTS[t.font] ?? FONTS.cs;
  const size = 160;
  const font = `${f.weight} ${size}px ${f.family}, sans-serif`;
  try {
    await document.fonts.load(font, t.text || "A");
  } catch {
    /* (drawn with the fallback) */
  }
  const text = t.text.trim() || " ";
  const probe = canvas(8, 8).g;
  probe.font = font;
  const m = probe.measureText(text);
  const pad = t.outline ? 18 : 8;
  const w = Math.min(MAX, Math.max(8, Math.ceil(m.width) + pad * 2));
  const h = Math.ceil(size * 1.25) + pad * 2;
  const { c, g } = canvas(w, h);
  g.font = font;
  g.textBaseline = "middle";
  g.textAlign = "center";
  const scale = Math.min(1, (w - pad * 2) / Math.max(1, m.width));
  g.translate(w / 2, h / 2);
  g.scale(scale, scale);
  if (t.outline) {
    g.lineJoin = "round";
    g.lineWidth = 16;
    g.strokeStyle = t.outline;
    g.strokeText(text, 0, 0);
  }
  g.fillStyle = t.color;
  g.fillText(text, 0, 0);
  return { png: c.toDataURL("image/png"), width: w, height: h };
}

/** A shape as a sticker picture (original art: plain geometry). */
export function shapeSticker(s: ShapeSpec): { png: string; width: number; height: number } {
  const wide = s.shape === "stripe" || s.shape === "stripes" || s.shape === "tag";
  const [w, h] = wide ? [512, s.shape === "tag" ? 192 : 128] : [384, 384];
  const { c, g } = canvas(w, h);
  const two = s.color2 || "#ffffff";
  g.fillStyle = s.color;
  switch (s.shape) {
    case "stripe":
      g.fillRect(0, 16, w, h - 32);
      break;
    case "stripes":
      g.fillRect(0, 8, w, 40);
      g.fillStyle = two;
      g.fillRect(0, 48, w, 32);
      g.fillStyle = s.color;
      g.fillRect(0, 80, w, 40);
      break;
    case "circle":
      g.beginPath();
      g.arc(w / 2, h / 2, w / 2 - 8, 0, Math.PI * 2);
      g.fill();
      g.fillStyle = two;
      g.beginPath();
      g.arc(w / 2, h / 2, w / 2 - 56, 0, Math.PI * 2);
      g.fill();
      break;
    case "star": {
      g.beginPath();
      for (let i = 0; i < 10; i++) {
        const r = i % 2 ? w * 0.2 : w * 0.48;
        const a = -Math.PI / 2 + (i * Math.PI) / 5;
        g.lineTo(w / 2 + Math.cos(a) * r, h / 2 + 12 + Math.sin(a) * r);
      }
      g.closePath();
      g.fill();
      break;
    }
    case "chevron":
      g.beginPath();
      g.moveTo(16, 120);
      g.lineTo(w / 2, 24);
      g.lineTo(w - 16, 120);
      g.lineTo(w - 16, 200);
      g.lineTo(w / 2, 104);
      g.lineTo(16, 200);
      g.closePath();
      g.fill();
      g.translate(0, 140);
      g.fill();
      break;
    case "tag": {
      const r = 36;
      g.beginPath();
      g.roundRect(8, 8, w - 16, h - 16, r);
      g.fill();
      g.strokeStyle = two;
      g.lineWidth = 10;
      g.beginPath();
      g.roundRect(26, 26, w - 52, h - 52, r - 14);
      g.stroke();
      break;
    }
  }
  return { png: c.toDataURL("image/png"), width: w, height: h };
}

/** A picture file as a sticker picture: at most 1024 pixels a side, its see-through parts kept. */
export async function pictureSticker(url: string): Promise<{ png: string; width: number; height: number }> {
  const img = await new Promise<HTMLImageElement>((ok, no) => {
    const i = new Image();
    i.onload = () => ok(i);
    i.onerror = () => no(new Error("unreadable"));
    i.src = url;
  });
  const k = Math.min(1, MAX / Math.max(img.naturalWidth, img.naturalHeight));
  const w = Math.max(1, Math.round(img.naturalWidth * k)), h = Math.max(1, Math.round(img.naturalHeight * k));
  const { c, g } = canvas(w, h);
  g.drawImage(img, 0, 0, w, h);
  return { png: c.toDataURL("image/png"), width: w, height: h };
}

/** A texture with sticker overlays laid on it (each a rectangle at x, y), as a PNG data URL.
 *  Masked textures keep their see-through pixels (the stickers only go on solid ones). */
export async function composite(base: string, w: number, h: number, parts: { x: number; y: number; png: string }[], masked: boolean): Promise<string> {
  const load = (u: string) =>
    new Promise<HTMLImageElement>((ok, no) => {
      const i = new Image();
      i.onload = () => ok(i);
      i.onerror = () => no(new Error("unreadable"));
      i.src = u;
    });
  const { c, g } = canvas(w, h);
  g.imageSmoothingEnabled = false;
  g.drawImage(await load(base), 0, 0, w, h);
  if (masked) g.globalCompositeOperation = "source-atop";
  for (const p of parts) g.drawImage(await load(p.png), p.x, p.y);
  return c.toDataURL("image/png");
}
