// Career's share cards (share/cards.ts templates, share-120): the clan as a card shows it, the
// crest pictures, and the cards the Career screens build. Only game data goes in: names, tags,
// colors, scores. Never a clan site's server block, a webhook or a player's SteamID (the app's
// privacy filter, share/privacy.rs, drops such fields anyway).
import { b64, type ClanRef } from "../../share/cards";
import { clanLogo, crestPng, safeLogo } from "./art";
import type { Career, Clan } from "./types";

/** a clan as a card shows it: name, tag, three colors (#rrggbb) */
export function clanRef(c: Pick<Clan, "name" | "tag" | "colors" | "logo"> & { id?: string }): ClanRef {
  const hex = (x: unknown) => typeof x === "string" && /^#[0-9a-fA-F]{6}$/.test(x);
  const L = safeLogo(clanLogo(c));
  const colors = c.colors?.length === 3 && c.colors.every(hex) ? c.colors : [L.c1, L.c2, L.c3];
  return { name: c.name, tag: c.tag, colors };
}

/** a clan of the career by id (yours or another) */
export const clanOf = (career: Career, id: string): Clan | undefined => (id === career.clan.id ? career.clan : career.others.find((o) => o.id === id));

function base64(b: Blob): Promise<string> {
  return new Promise((done, fail) => {
    const r = new FileReader();
    r.onload = () => done(b64(String(r.result)));
    r.onerror = () => fail(r.error);
    r.readAsDataURL(b);
  });
}

/** the crests as card pictures ("crest", and "crest_b" for the other clan); none when a crest can't be drawn */
export async function crestImages(a?: Clan, b?: Clan): Promise<Record<string, string>> {
  const out: Record<string, string> = {};
  try {
    if (a) out.crest = await base64(await crestPng(clanLogo(a), a.tag, 256));
    if (b) out.crest_b = await base64(await crestPng(clanLogo(b), b.tag, 256));
  } catch {
    /* (the card draws the tag instead) */
  }
  return out;
}

/** the cabinet's trophies for a card: cups, LAN medals, plaques, earned stars */
export function cabinetTrophies(looks: { kind: string; year?: number; args?: Record<string, unknown> }[], name: (l: { kind: string; args?: Record<string, unknown> }) => string) {
  const kind = (k: string, a?: Record<string, unknown>) => (k === "trophy" ? (a?.kind === "cup" || a?.kind === "cupFinal" ? "cup" : "plaque") : k === "lan_gold" || k === "lan_silver" ? "medal" : "star");
  return looks
    .filter((l) => ["trophy", "lan_gold", "lan_silver", "mvp_trim", "gun_engrave", "clutch_decal"].includes(l.kind))
    .slice(0, 12)
    .map((l) => ({ name: name(l), year: l.year ? String(l.year) : undefined, kind: kind(l.kind, l.args) as "cup" | "medal" | "plaque" | "star" }));
}

