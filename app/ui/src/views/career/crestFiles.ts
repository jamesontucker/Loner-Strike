// Crest pictures as files (career/clan.rs): <career>/crests/<clan id>.png, 512 x 512, transparent.
// They're what the Skin Studio puts on a clan's player models and what a clan's bots spray.
// Your clan's is written on every save of the Clan tab; another clan's the first time a page
// shows it (syncCrests: any tab can call it with the view).
import { postJson } from "../../api";
import { clanLogo, crestPng, tagOf, type Logo } from "./art";
import type { Clan, View } from "./types";

const sent = new Set<string>();

function base64(b: Blob): Promise<string> {
  return new Promise((done, fail) => {
    const r = new FileReader();
    r.onload = () => done(String(r.result).replace(/^data:[^,]*,/, ""));
    r.onerror = () => fail(r.error);
    r.readAsDataURL(b);
  });
}

/** Writes a clan's crest picture. */
export async function writeCrest(career: string, clan: string, logo: Logo, tag: string): Promise<void> {
  const png = await base64(await crestPng(logo, tag));
  await postJson(`/api/career/${encodeURIComponent(career)}/crest`, { clan, png });
  sent.add(`${career}:${clan}`);
}

/** Writes the crest pictures not there yet (every clan in the career), one after another. */
export async function syncCrests(view: View): Promise<void> {
  const c = view.career;
  const have = new Set(view.crests ?? []);
  const all: Clan[] = [c.clan, ...(c.others ?? [])];
  for (const k of all) {
    const key = `${c.id}:${k.id}`;
    if (have.has(k.id) || sent.has(key)) continue;
    sent.add(key);
    try {
      await writeCrest(c.id, k.id, clanLogo(k), k.tag || tagOf(k.name));
    } catch {
      sent.delete(key);
    }
  }
}
