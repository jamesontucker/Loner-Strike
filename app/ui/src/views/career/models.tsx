// People's looks in Career: each person wears one of the game's own player models (picked from
// their id, so it never changes), drawn from the player's game files at run time. Portrait is a
// head-and-shoulders picture of that model; the Team tab's lineup draws the five in 3D.
//
// Portrait API (what the other tabs use):
//   <Portrait id name game size? className? />  a square picture, `size` CSS pixels (default 48).
//   It shows a plain silhouette at once, then the model's head and shoulders when it's drawn
//   (from memory, IndexedDB, or a fresh render), and keeps the silhouette where 3D or the game's
//   files aren't there. Pictures are drawn one at a time on one shared offscreen renderer
//   (models3d.ts, loaded on first use so the page's first paint stays light), at the screen's
//   pixel ratio (up to 2), and cached by model + game + size. The span has class
//   "career-portrait" plus your className, data-model, data-drawn="1" once the picture is in,
//   and role="img" with the name as its label. A person with a photo of their own (Looks:
//   career/persona.rs, noteLooks below) shows it instead (data-photo="1"); a model of their own is
//   the one drawn (modelOf).
import { lazy, useEffect, useState, useSyncExternalStore } from "react";
import { hash } from "./art";

/** the stock player models: CS 1.6, and Condition Zero's two more */
export const T_MODELS = ["terror", "leet", "arctic", "guerilla"];
export const CT_MODELS = ["urban", "gsg9", "sas", "gign"];
const CZ_T = ["militia"];
const CZ_CT = ["spetsnaz"];

// ---- a person's own looks (career/persona.rs): a photo, a model per side ------------------------
// The career open now tells them (noteLooks, from Career.tsx); everyone who draws a person reads
// them by id: you are "you" (and "you:<career id>", the Team stage's key).

/** a person's own looks as the career has them: the photo's stamp, the model drawn on each side */
export type Looks = { photo?: string; models?: { ct?: { pick: string; model: string }; t?: { pick: string; model: string } } };
type LookSet = { career: string; by: Map<string, Looks> };
let looks: LookSet = { career: "", by: new Map() };
let looksSig = "";
const looksSubs = new Set<() => void>();
const sigOf = (l?: Looks) => (l ? `${l.photo ?? ""}/${l.models?.ct?.model ?? ""}/${l.models?.t?.model ?? ""}` : "");

/** The open career's people's looks (call with each new view; the same looks change nothing) */
export function noteLooks(c: { id: string; players: { id: string }[]; you?: unknown } | null | undefined) {
  const by = new Map<string, Looks>();
  if (c) {
    for (const p of c.players) {
      const l = p as Looks;
      if (l.photo || l.models) by.set(p.id, { photo: l.photo, models: l.models });
    }
    const you = (c.you ?? null) as Looks | null;
    if (you && (you.photo || you.models)) {
      by.set("you", { photo: you.photo, models: you.models });
      by.set(`you:${c.id}`, { photo: you.photo, models: you.models });
    }
  }
  const sig = `${c?.id ?? ""}|${[...by].map(([k, v]) => `${k}=${sigOf(v)}`).join(";")}`;
  if (sig === looksSig) return;
  looksSig = sig;
  looks = { career: c?.id ?? "", by };
  // (after this render: the pictures already drawn pick it up)
  queueMicrotask(() => looksSubs.forEach((f) => f()));
}

function useLooks() {
  return useSyncExternalStore(
    (f) => (looksSubs.add(f), () => void looksSubs.delete(f)),
    () => looks,
  );
}

/** a person's own photo's address ("" for none) */
export function photoUrl(id: string, set: LookSet = looks) {
  const p = set.by.get(id)?.photo;
  return p && /^[0-9a-f]{16}$/.test(p) ? `/api/career/${encodeURIComponent(set.career)}/photo/${p}.png` : "";
}

/** a model of a person's own (the T side's first, as you're shown on the stage), null for none */
export function ownModel(id: string, set: LookSet = looks) {
  const own = set.by.get(id)?.models;
  const m = own?.t?.model || own?.ct?.model || "";
  return /^[a-z0-9_]{1,31}$/.test(m) ? m : null;
}

/** the model a person wears (their id and the career's game: "cs" or "cz"; the salt gives the
 *  premade clans five different looks each). A model of their own on a side is drawn instead:
 *  the one on the side the automatic one is from, else the other side's. */
export function modelOf(id: string, game: string, set: LookSet = looks) {
  const cz = game === "cz" || game === "czero";
  const all = [...T_MODELS, ...CT_MODELS, ...(cz ? [...CZ_T, ...CZ_CT] : [])];
  const auto = all[hash(`look43:${id}`) % all.length];
  const own = set.by.get(id)?.models;
  const t = [...T_MODELS, ...CZ_T].includes(auto);
  const pick = (t ? own?.t?.model || own?.ct?.model : own?.ct?.model || own?.t?.model) ?? "";
  return /^[a-z0-9_]{1,31}$/.test(pick) ? pick : auto;
}

/** where the model's file is ({folder, path} as the asset routes take it) */
export function modelFile(model: string, game: string) {
  const cz = game === "cz" || game === "czero";
  return { folder: cz ? "czero" : "cstrike", path: `models/player/${model}/${model}.mdl` };
}

// ---- the picture cache: memory, then IndexedDB, then a render ---------------------------------

const VERSION = "p4";
const memory = new Map<string, string | null>();
const waiting = new Map<string, Promise<string | null>>();
const DB = "ls-career-portraits";

function idb<T>(mode: IDBTransactionMode, run: (s: IDBObjectStore) => IDBRequest<T>): Promise<T | undefined> {
  return new Promise((done) => {
    try {
      const open = indexedDB.open(DB, 1);
      open.onupgradeneeded = () => open.result.createObjectStore("p");
      open.onerror = () => done(undefined);
      open.onsuccess = () => {
        try {
          const db = open.result;
          const tx = db.transaction("p", mode);
          const r = run(tx.objectStore("p"));
          r.onsuccess = () => done(r.result);
          r.onerror = () => done(undefined);
          tx.oncomplete = () => db.close();
        } catch {
          done(undefined);
        }
      };
    } catch {
      done(undefined);
    }
  });
}

/** A model's portrait as a data URL (null: it can't be drawn here) */
export function portraitOf(model: string, game: string, size: number): Promise<string | null> {
  const px = Math.round(size * Math.min(2, Math.max(1, window.devicePixelRatio || 1)));
  const key = `${VERSION}|${model}|${game === "cz" || game === "czero" ? "czero" : "cstrike"}|${px}`;
  if (memory.has(key)) return Promise.resolve(memory.get(key)!);
  const busy = waiting.get(key);
  if (busy) return busy;
  const p = (async () => {
    const kept = await idb<string>("readonly", (s) => s.get(key));
    if (typeof kept === "string") return kept;
    const m3 = await import("./models3d").catch(() => null);
    const url = m3 ? await m3.renderPortrait(model, game, px).catch(() => null) : null;
    if (url) void idb("readwrite", (s) => s.put(url, key));
    return url;
  })();
  waiting.set(key, p);
  void p.then((url) => {
    memory.set(key, url);
    waiting.delete(key);
  });
  return p;
}

/** A person's portrait (square): their model's head and shoulders. While it's drawn: a soft
 *  pulsing tile (no grey stand-in figure); then the picture fades in. A plain silhouette only
 *  where it can't be drawn (no 3D, no game files). Already drawn (memory): shown at once. */
export function Portrait({ id, name, game, size = 48, className = "" }: { id: string; name: string; game: string; size?: number; className?: string }) {
  const set = useLooks();
  const photo = photoUrl(id, set);
  const [badPhoto, setBadPhoto] = useState("");
  const model = modelOf(id, game, set);
  // undefined: still drawing; null: can't be drawn here; a string: the picture
  const [url, setUrl] = useState<string | null | undefined>(undefined);
  const showPhoto = !!photo && badPhoto !== photo;
  useEffect(() => {
    // (a photo shown: no model to draw)
    if (showPhoto) return;
    let live = true;
    setUrl(undefined);
    portraitOf(model, game, size).then((u) => live && setUrl(u));
    return () => {
      live = false;
    };
  }, [model, game, size, showPhoto]);
  const state = url ? "drawn" : url === null ? "none" : "loading";
  // (their own photo, when they have one: a plain picture; one that can't be loaded, a co-op friend's
  // view of the host's career, say, is the model's portrait again)
  if (showPhoto) {
    return (
      <span className={`career-portrait has-photo ${className}`} style={{ width: size, height: size }} role="img" aria-label={name} data-model={model} data-photo="1" data-drawn="1" data-state="drawn">
        <img src={photo} width={size} height={size} alt="" draggable={false} onError={() => setBadPhoto(photo)} />
      </span>
    );
  }
  return (
    <span className={`career-portrait ${className}`} style={{ width: size, height: size }} role="img" aria-label={name} aria-busy={state === "loading" || undefined} data-model={model} data-drawn={url ? "1" : undefined} data-state={state}>
      {url ? (
        <img src={url} width={size} height={size} alt="" draggable={false} />
      ) : url === null ? (
        <svg viewBox="0 0 48 48" width={size} height={size} aria-hidden="true">
          <rect width="48" height="48" fill="#2b3124" />
          <circle cx="24" cy="19" r="9" fill="#4b5542" />
          <path d="M6 48c2-11 9-16 18-16s16 5 18 16Z" fill="#4b5542" />
        </svg>
      ) : null}
    </span>
  );
}

/** The Team tab's stage: the five in one 3D canvas (Lineup3D.tsx, loaded when it's shown) */
export const Lineup3D = lazy(() => import("./Lineup3D"));
