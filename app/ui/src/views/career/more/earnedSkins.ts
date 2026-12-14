// Earned looks as Skin Studio skins (looks.rs skin_plan / sync_skins): the page draws each sticker
// picture (text in the app's own fonts with textSticker, the clan crest, a star over it for a LAN
// win) and the app makes the saved skins from them (do "skins"), marked Earned in Skin Studio.
import { clanLogo, crestPng } from "../art";
import type { Clan } from "../types";
import { shapeSticker, textSticker, type FontKey } from "../../tools/skins/stickers";

export type SkinPlan = {
  unlock: string;
  target: string;
  spot: string;
  size: number;
  opacity: number;
  /** trim: the app recolors the gun's trim gold (tools/skintrim.rs); the drawn MVP sticker is only its fallback */
  show: { text?: string; style?: string; crest?: boolean; star?: boolean; trim?: boolean };
  skin?: string | null;
  gone?: boolean | null;
  earned?: { label?: string };
};

/** entries still to make (earned, no skin yet), and skins of looks that are gone */
export const toMake = (plan: SkinPlan[]) => plan.filter((p) => !p.gone && !p.skin);
export const toDelete = (plan: SkinPlan[]) => plan.filter((p) => p.gone && p.skin);

/** how each text style looks */
const STYLES: Record<string, { font: FontKey; color: string; outline: string }> = {
  engrave: { font: "stencil", color: "#d8d8d8", outline: "#1a1a1a" },
  decal: { font: "block", color: "#ffd200", outline: "#000000" },
  gold: { font: "cs", color: "#e6b422", outline: "#3a2a00" },
  sponsor: { font: "tech", color: "#ffffff", outline: "#111111" },
};

function blobUrl(b: Blob): Promise<string> {
  return new Promise((done, fail) => {
    const r = new FileReader();
    r.onload = () => done(String(r.result));
    r.onerror = () => fail(r.error);
    r.readAsDataURL(b);
  });
}

function image(url: string): Promise<HTMLImageElement> {
  return new Promise((done, fail) => {
    const i = new Image();
    i.onload = () => done(i);
    i.onerror = () => fail(new Error("unreadable"));
    i.src = url;
  });
}

/** the crest (with a gold star over it for a LAN win) as a PNG data URL */
async function crestSticker(clan: Clan, star: boolean): Promise<string> {
  const crest = await blobUrl(await crestPng(clanLogo(clan), clan.tag));
  if (!star) return crest;
  const c = document.createElement("canvas");
  c.width = 512;
  c.height = 640;
  const g = c.getContext("2d");
  if (!g) return crest;
  g.drawImage(await image(shapeSticker({ shape: "star", color: "#e6b422" }).png), 192, 0, 128, 128);
  g.drawImage(await image(crest), 0, 128, 512, 512);
  return c.toDataURL("image/png");
}

/** one sticker picture (PNG data URL) per entry to make; the same picture drawn once */
export async function drawEarned(plan: SkinPlan[], clan: Clan): Promise<{ unlock: string; target: string; png: string }[]> {
  const drawn = new Map<string, Promise<string>>();
  const draw = (p: SkinPlan) => {
    const key = JSON.stringify(p.show);
    if (!drawn.has(key)) {
      const s = p.show;
      drawn.set(key, s.crest ? crestSticker(clan, !!s.star) : textSticker({ text: String(s.text ?? ""), ...(STYLES[s.style ?? ""] ?? STYLES.decal) }).then((r) => r.png));
    }
    return drawn.get(key)!;
  };
  const out: { unlock: string; target: string; png: string }[] = [];
  for (const p of toMake(plan)) out.push({ unlock: p.unlock, target: p.target, png: await draw(p) });
  return out;
}
