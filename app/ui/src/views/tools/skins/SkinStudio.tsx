// Skin Studio (2.0): new textures on a weapon's models, its attributes untouched. Pick a stock
// or Weapon Studio weapon, then each of its models (first person, in hands, on the ground): its
// textures with thumbnails, a live 3D preview of exactly what the game will draw (8-bit, the
// app's quantizer), and the tools: a picture, hue / saturation / brightness, a tint (any color,
// or a quick one), fills by part (the model's UV pieces), export / import as PNG. Saved skins are applied
// to your own game as client-side model files (tools/weaponskins.rs) and shared as .lsskin files.
// 2.0: stickers (a picture, text or shape placed on the model in 3D and baked into the textures
// under it: goldsrc/decal.rs), the player models and the first-person hands, and Send to a server.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { StudioPlayAction } from "../../../stores/studioPlay";
import { giveInGame, liveStatus as weaponLive } from "../weapons/weaponsApi";
import { getAnimation, type Animation, type ModelBundle } from "../assets/assetsApi";
import { lazy, Suspense, useEffect, useMemo, useRef, useState } from "react";
import { useDirty, useNav } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { BusyButton, Info, LoadError, Segmented, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { errorText, post } from "../common/api";
import { PreviewBoundary } from "../common/StudioKit";
import { gameLanguage, serverText, tr, type Vars } from "../../../i18n";
import { decodeParts, fitPicture, isPlain, plainLook, render, START_COLOR, TINTS, type Look } from "./paint";
import {
  applySkin, decals, deleteSkin, exportSkin, exportTexture, getSkin, importSkin, listSkins, modelTextures, quantize, revertSkin, saveSkin, sendSkin, skinBundle, skinServers, skinWeapons, spot,
  type DecalTexture, type SavedSkin, type SkinFile, type SkinLayer, type SkinTexture, type SkinWeapon,
} from "./skinsApi";
import { composite, pictureSticker, shapeSticker, textSticker, type ShapeKey } from "./stickers";
import { StickersPanel } from "./StickerPanel";
import { ShareButton } from "../../../share/ShareButton";
import { canvasIn, card, type Pair } from "../../../share/cards";
import type { Pick, SurfaceHit } from "../assets/ModelView";
import "../creatures/creatures.css";
import "./skins.css";

const ModelView = lazy(() => import("../assets/ModelView").then((m) => ({ default: m.ModelView })));
const tx = (k: string, v?: Vars) => tr(k, v, "skins");
const key = (path: string, i: number) => `${path}#${i}`;

type Slot = "v" | "p" | "w" | "m";
const NONE: SkinLayer[] = [];
/** textures of the hands in first-person models (tools/weaponskins.rs is_hand_texture) */
const isHand = (n: string) => /glove|finger|hand|sleeve|wrist|view_skin/i.test(n) && !/forearm|handle/i.test(n);
/** per texture (path#index): its look, and what that look is as the game's 8-bit texture */
type Edit = { look: Look; png?: string; colors?: number };

/** A model's files only change when a skin is applied or reverted (those refresh them), so the
 *  page never reads them again on its own: a new answer would set the 3D view up again. */
const KEEP = { staleTime: Infinity, refetchOnWindowFocus: false } as const;
const NO_BODY: number[] = [];

/** The sequence a model stands in: its idle (view models: idle, idle1; players: idle1), else the first. */
const idleSequence = (b: ModelBundle) => (b.sequences.length ? Math.max(0, b.sequences.findIndex((s) => /idle/i.test(s.name))) : -1);
/** The idle's frames (the model's file in the game: its folder, else cstrike's, which Condition Zero
 *  reads); only used when its bones are the model's (a downloaded model may have others). */
async function idleAnim(path: string, game: string, b: ModelBundle, signal?: AbortSignal): Promise<Animation | null> {
  const seq = idleSequence(b);
  if (seq < 0) return null;
  for (const folder of [...new Set([game, "cstrike"])]) {
    const a = await getAnimation({ folder, path }, seq, signal).catch(() => null);
    if (a) return a.bones === b.bones.length && a.frames > 0 ? a : null;
  }
  return null;
}
type View3d = "game" | "360";
/** the preview's camera this session (In game for first-person models, else 360) */
let lastView: View3d = "game";

function useModel(path: string | undefined, current: boolean) {
  return useQuery({ queryKey: ["skins", "model", path, current], queryFn: () => modelTextures(path!, current), enabled: !!path, ...KEEP });
}

export default function SkinStudio() {
  const arg = useToolArg();
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const weapons = useQuery({ queryKey: ["skins", "weapons"], queryFn: skinWeapons });
  const saved = useQuery({ queryKey: ["skins", "list"], queryFn: listSkins });
  const [weaponId, setWeaponId] = useState<string>("ak47");
  const [slot, setSlot] = useState<Slot>("v");
  const [current, setCurrent] = useState(false);
  const [edits, setEdits] = useState<Record<string, Edit>>({});
  // the picked texture (null: the model's first, a weapon's first that isn't the hands')
  const [picked, setPicked] = useState<number | null>(null);
  const [name, setName] = useState("");
  const [skinId, setSkinId] = useState<string | undefined>();
  const [dither, setDither] = useState(true);
  const [fit, setFit] = useState<"stretch" | "cover">("stretch");
  const [partColor, setPartColor] = useState<string>(START_COLOR);
  const [partMode, setPartMode] = useState<"tint" | "paint">("tint");
  const [busy, setBusy] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);
  // stickers per model path, the selected one, and what they make of the textures
  const [layers, setLayers] = useState<Record<string, SkinLayer[]>>({});
  const [sel, setSel] = useState(-1);
  const [stuck, setStuck] = useState<{ path: string; urls: Record<number, string>; outlines: (number[][] | null)[] }>({ path: "", urls: {}, outlines: [] });
  const [servers, setServers] = useState<string | null>(null);
  const pickRef = useRef<Pick | null>(null);
  useDirty("skins", dirty);
  const file = useRef<HTMLInputElement>(null);

  // opened from Weapon Studio's "Change look" (skins:<weapon id>)
  useEffect(() => {
    if (arg && weapons.data?.weapons.some((w) => w.id === arg)) setWeaponId(arg);
  }, [arg, weapons.data]);

  const weapon: SkinWeapon | undefined = weapons.data?.weapons.find((w) => w.id === weaponId);
  const kind = weapon?.kind ?? "weapon";
  const models = weapon?.models.filter((m) => m.exists) ?? [];
  const model = models.find((m) => m.slot === slot) ?? models[0];
  const info = useModel(model?.path, current);
  const viewItem = useMemo(() => (model ? { folder: "", path: model.path } : null), [model?.path]); // eslint-disable-line react-hooks/exhaustive-deps
  const bundle = useQuery({ queryKey: ["skins", "bundle", model?.path, current], queryFn: ({ signal }) => skinBundle(model!.path, current, signal), enabled: !!model, ...KEEP });
  // a view model as you hold it in the game (its idle's first frame), not in the pose it was built
  // in; player and world models keep theirs (a player's idle is only its legs' half)
  const game = weapons.data?.game ?? "cstrike";
  const idle = useQuery({ queryKey: ["skins", "idle", model?.path, current, game], queryFn: ({ signal }) => idleAnim(model!.path, game, bundle.data!, signal), enabled: model?.slot === "v" && !!bundle.data, retry: false, ...KEEP });
  const pose = model?.slot === "v" && idle.data && bundle.data && idle.data.bones === bundle.data.bones.length ? idle.data : null;
  // In game: the game's own first-person camera (view models); 360: turn round any model
  const [view3d, setView3dState] = useState<View3d>(lastView);
  const setView3d = (v: View3d) => setView3dState((lastView = v));
  const firstPerson = model?.slot === "v" && view3d === "game";
  // (the hands skin changes only the hand textures)
  const textures = useMemo(() => (info.data?.textures ?? []).filter((t) => kind !== "hands" || isHand(t.name)), [info.data, kind]);
  const mine = (model && layers[model.path]) || NONE;
  const first = kind === "weapon" ? Math.max(0, textures.findIndex((t) => !isHand(t.name))) : 0;
  const tex: SkinTexture | undefined = textures[Math.min(picked ?? first, Math.max(0, textures.length - 1))];
  const parts = useMemo(() => (tex ? decodeParts(tex.islands, tex.width * tex.height) : undefined), [tex]);
  const edit = tex && model ? edits[key(model.path, tex.index)] : undefined;
  const look = edit?.look ?? plainLook();

  useEffect(() => (setPicked(null), setSel(-1)), [model?.path]);

  // each changed look becomes the 8-bit texture (a moment after the last change)
  const pending = useRef(0);
  const remake = async (t: SkinTexture, l: Look, k: string) => {
    const n = ++pending.current;
    try {
      const rgba = await render(t.png, t.width, t.height, l, decodeParts(t.islands, t.width * t.height));
      const q = await quantize({ png: rgba, width: t.width, height: t.height, masked: t.masked, dither });
      if (q.error) return toast(q.error, true);
      setEdits((e) => (e[k] && e[k].look === l ? { ...e, [k]: { look: l, png: q.png, colors: q.colors } } : e));
    } catch (e) {
      if (n === pending.current) toast(errorText(e, tx("couldntMake")), true);
    }
  };
  const timer = useRef<number>();
  const setLook = (l: Look, t = tex, path = model?.path) => {
    if (!t || !path) return;
    const k = key(path, t.index);
    setDirty(true);
    setEdits((e) => {
      if (isPlain(l)) {
        const { [k]: _, ...rest } = e;
        return rest;
      }
      return { ...e, [k]: { ...e[k], look: l } };
    });
    if (isPlain(l)) return;
    window.clearTimeout(timer.current);
    timer.current = window.setTimeout(() => void remake(t, l, k), 180);
  };
  // dithering changed: every edited texture again
  useEffect(() => {
    for (const [k, e] of Object.entries(edits)) {
      const [path, i] = [k.slice(0, k.lastIndexOf("#")), Number(k.slice(k.lastIndexOf("#") + 1))];
      const t = qc.getQueryData<{ textures: SkinTexture[] }>(["skins", "model", path, current])?.textures[i];
      if (t) void remake(t, e.look, k);
    }
  }, [dither]); // eslint-disable-line react-hooks/exhaustive-deps

  const painted = useMemo(() => textures.map((t) => (model && edits[key(model.path, t.index)]?.png) || t.png), [textures, edits, model]);
  const urls = useMemo(() => textures.map((t, i) => (model && stuck.path === model.path && stuck.urls[t.index]) || painted[i]), [textures, painted, stuck, model]);
  // (the view takes one per texture of the model, the hands' others included)
  const viewUrls = useMemo(() => (info.data?.textures ?? []).map((t) => urls[textures.findIndex((x) => x.index === t.index)] ?? t.png), [info.data, textures, urls]);

  // the stickers on the textures: the app projects them (one ask at a time, the latest wins), the
  // page lays them over the painted textures at once, then makes those 8-bit a moment later
  const live = useRef({ path: "", layers: [] as SkinLayer[], painted: [] as string[], textures: [] as SkinTexture[], current, dither });
  live.current = { path: model?.path ?? "", layers: mine, painted, textures, current, dither };
  const asking = useRef({ busy: false, again: false, gen: 0 });
  const quantTimer = useRef<number>();
  const project = async () => {
    const a = asking.current;
    if (a.busy) return void (a.again = true);
    a.busy = true;
    try {
      do {
        a.again = false;
        const L = live.current;
        const gen = ++a.gen;
        if (!L.path || L.layers.length === 0) {
          setStuck((s) => (s.path === L.path && !Object.keys(s.urls).length ? s : { path: L.path, urls: {}, outlines: [] }));
          continue;
        }
        const r = await decals({ path: L.path, current: L.current, layers: L.layers });
        if (r.error) {
          toast(r.error, true);
          continue;
        }
        const urls: Record<number, string> = {};
        const list: { t: SkinTexture; parts: DecalTexture[] }[] = [];
        for (const d of r.textures) {
          const i = L.textures.findIndex((t) => t.index === d.index);
          if (i < 0) continue;
          const t = L.textures[i];
          urls[t.index] = await composite(L.painted[i], t.width, t.height, [d], t.masked);
          list.push({ t, parts: [d] });
        }
        if (gen !== a.gen) continue;
        setStuck({ path: L.path, urls, outlines: r.outlines });
        // what the game will draw: 8-bit, after the last change
        window.clearTimeout(quantTimer.current);
        quantTimer.current = window.setTimeout(async () => {
          const out: Record<number, string> = {};
          for (const { t } of list) {
            const q = await quantize({ png: urls[t.index], width: t.width, height: t.height, masked: t.masked, dither: L.dither });
            if (q.error) return;
            out[t.index] = q.png;
          }
          if (gen === asking.current.gen) setStuck((s) => (s.path === L.path ? { ...s, urls: { ...s.urls, ...out } } : s));
        }, 260);
      } while (a.again);
    } catch (e) {
      toast(errorText(e, tx("stickers.couldnt")), true);
    } finally {
      a.busy = false;
    }
  };
  useEffect(() => {
    void project();
  }, [mine, painted, current, dither]); // eslint-disable-line react-hooks/exhaustive-deps

  const setMine = (f: (l: SkinLayer[]) => SkinLayer[]) => {
    if (!model) return;
    const path = model.path;
    setDirty(true);
    setLayers((all) => ({ ...all, [path]: f(all[path] ?? []) }));
  };
  const changeLayer = (i: number, patch: Partial<SkinLayer>) => setMine((l) => l.map((x, k) => (k === i ? { ...x, ...patch } : x)));
  const spots = kind === "player" ? ["chest", "back", "arm"] : kind === "weapon" ? ["side", "other-side"] : [];
  const bounds = bundle.data?.bounds;
  const modelSize = bounds ? Math.max(bounds[1][0] - bounds[0][0], bounds[1][1] - bounds[0][1], bounds[1][2] - bounds[0][2], 4) : 30;
  const maxWidth = Math.round(Math.max(8, modelSize * (kind === "player" ? 0.4 : 0.8)));
  /** a new sticker: where it was dropped, else the model's first ready-made place */
  const addLayer = async (pic: { png: string; width: number; height: number }, l: Partial<SkinLayer>, hit?: SurfaceHit | null) => {
    if (!model) return;
    let place: { point: [number, number, number]; normal: [number, number, number]; width: number } | null = null;
    const width = kind === "player" ? 7 : Math.max(1.5, modelSize * 0.2);
    if (hit) place = { ...hit, width };
    else if (spots.length) {
      const s = await spot(model.path, current, spots[0]).catch(() => null);
      if (s && !("error" in s && s.error)) place = { point: s.point, normal: s.normal, width: s.width || width };
    }
    if (!place) return toast(tx("stickers.dropOnModel"), true);
    const layer: SkinLayer = { kind: "image", name: "", angle: 0, mirror: false, opacity: 1, body: 0, ...l, png: pic.png, point: place.point, normal: place.normal, width: place.width, height: (place.width * pic.height) / pic.width };
    setMine((all) => [...all, layer]);
    setSel(mine.length);
  };
  const readFile = (f: File) =>
    new Promise<string>((ok, no) => {
      const r = new FileReader();
      r.onload = () => ok(String(r.result));
      r.onerror = () => no(new Error("unreadable"));
      r.readAsDataURL(f);
    });
  const addPicture = async (f: File, hit?: SurfaceHit | null) => {
    if (!/^image\/(png|jpeg)$/.test(f.type)) return toast(tx("pngOrJpg"), true);
    if (kind === "hands") return toast(tx("stickers.notHands"), true);
    try {
      const pic = await pictureSticker(await readFile(f));
      await addLayer(pic, { kind: "image", name: f.name.replace(/\.[a-z]+$/i, "").slice(0, 40) }, hit);
    } catch {
      toast(tx("pictureUnreadable"), true);
    }
  };
  const addText = async () => {
    const text = { text: tx("stickers.defaultText"), font: "stencil" as const, color: "#ffffff", outline: "#000000" };
    await addLayer(await textSticker(text), { kind: "text", text });
  };
  const addShape = async (shape: ShapeKey) => {
    const s = { shape, color: "#ffffff", color2: "#1d1d1f" };
    await addLayer(shapeSticker(s), { kind: "shape", shape: s, name: tx(`stickers.shape.${shape}`) });
  };
  const setText = async (i: number, text: NonNullable<SkinLayer["text"]>) => {
    changeLayer(i, { text });
    const pic = await textSticker(text);
    setMine((l) => l.map((x, k) => (k === i && x.text === text ? { ...x, png: pic.png, height: (x.width * pic.height) / pic.width } : x)));
  };
  const setShape = (i: number, shape: NonNullable<SkinLayer["shape"]>) => {
    const pic = shapeSticker(shape);
    setMine((l) => l.map((x, k) => (k === i ? { ...x, shape, png: pic.png, height: (x.width * pic.height) / pic.width } : x)));
  };
  const toSpot = async (i: number, where: string) => {
    if (!model) return;
    const s = await spot(model.path, current, where).catch(() => null);
    if (!s || ("error" in s && s.error)) return toast(tx("stickers.noSpot"), true);
    changeLayer(i, { point: s.point, normal: s.normal, angle: 0 });
  };
  const outline = model && stuck.path === model.path && sel >= 0 ? stuck.outlines[sel] ?? null : null;

  const pickPicture = async (f: File | undefined) => {
    if (!f || !tex) return;
    if (!/^image\/(png|jpeg)$/.test(f.type)) return toast(tx("pngOrJpg"), true);
    const url = await new Promise<string>((ok) => {
      const r = new FileReader();
      r.onload = () => ok(String(r.result));
      r.readAsDataURL(f);
    });
    try {
      setLook({ ...look, picture: await fitPicture(url, tex.width, tex.height, fit) });
    } catch {
      toast(tx("pictureUnreadable"), true);
    }
  };

  // Fill by part: the UV piece under the click
  const partAt = (e: React.MouseEvent<HTMLElement>) => {
    if (!tex || !parts) return;
    const r = e.currentTarget.getBoundingClientRect();
    const x = Math.floor(((e.clientX - r.left) / r.width) * tex.width), y = Math.floor(((e.clientY - r.top) / r.height) * tex.height);
    const part = parts[Math.min(tex.height - 1, Math.max(0, y)) * tex.width + Math.min(tex.width - 1, Math.max(0, x))];
    if (!part) return toast(tx("noPartThere"));
    setLook({ ...look, fills: [...look.fills.filter((f) => f.part !== part), { part, color: partColor, mode: partMode }] });
  };

  // the same color changes on every texture of the weapon's three models; a picture also goes on
  // the textures of the same name and size
  const allModels = async () => {
    if (!tex || !model) return;
    setBusy("all");
    try {
      for (const m of models) {
        const mi = await qc.fetchQuery({ queryKey: ["skins", "model", m.path, current], queryFn: () => modelTextures(m.path, current), ...KEEP });
        for (const t of mi.textures) {
          if (m.path === model.path && t.index === tex.index) continue;
          // (the player's hands and sleeves keep their look: only the gun changes)
          if (isHand(t.name) && !isHand(tex.name)) continue;
          const same = t.name.toLowerCase() === tex.name.toLowerCase() && t.width === tex.width && t.height === tex.height;
          const l: Look = { hue: look.hue, saturation: look.saturation, brightness: look.brightness, tint: look.tint, fills: [], picture: same ? look.picture : undefined };
          if (isPlain(l)) continue;
          const k = key(m.path, t.index);
          setEdits((e) => ({ ...e, [k]: { look: l } }));
          await remake(t, l, k);
        }
      }
      setDirty(true);
      toast(tx("allDone"));
    } finally {
      setBusy(null);
    }
  };

  // (what this skin changes: the picked weapon's or model's own)
  const ours = (path: string) => !!weapon?.models.some((m) => m.path === path);
  const stickerCount = Object.entries(layers).reduce((n, [p, l]) => n + (ours(p) ? l.length : 0), 0);
  const edited = Object.keys(edits).filter((k) => ours(k.slice(0, k.lastIndexOf("#")))).length + stickerCount;
  const toFile = async (): Promise<SkinFile | null> => {
    const out: SkinFile = { id: skinId, name: name.trim(), weapon: weaponId, dither, models: [] };
    for (const m of weapon?.models ?? []) {
      const ml = layers[m.path] ?? [];
      if (!m.exists || (!Object.keys(edits).some((k) => k.startsWith(`${m.path}#`)) && ml.length === 0)) continue;
      const mi = await qc.fetchQuery({ queryKey: ["skins", "model", m.path, current], queryFn: () => modelTextures(m.path, current), ...KEEP });
      const list = mi.textures.filter((t) => edits[key(m.path, t.index)]);
      if (!list.length && !ml.length) continue;
      const tex: SkinFile["models"][number]["textures"] = [];
      for (const t of list) {
        const e = edits[key(m.path, t.index)];
        let png = e.png;
        if (!png) {
          const q = await quantize({ png: await render(t.png, t.width, t.height, e.look, decodeParts(t.islands, t.width * t.height)), width: t.width, height: t.height, masked: t.masked, dither });
          if (q.error) throw new Error(q.error);
          png = q.png;
        }
        tex.push({ index: t.index, name: t.name, width: t.width, height: t.height, masked: t.masked, png });
      }
      out.models.push({ slot: m.slot, path: m.path, textures: tex, layers: ml });
    }
    return out.models.length ? out : null;
  };

  /** Saves the skin (and puts it on the game's models: `andApply`); true when it's done. */
  // what's in the game now changed (applied, reverted): "Start from what I have now" reads it
  // again the next time it's opened (not under the open design)
  const gameChanged = () => void qc.invalidateQueries({ predicate: (q) => q.queryKey[0] === "skins" && (q.queryKey[1] === "model" || q.queryKey[1] === "bundle") && q.queryKey[3] === true, refetchType: "none" });

  const save = async (andApply: boolean, busyAs: string = andApply ? "apply" : "save"): Promise<boolean> => {
    if (!name.trim()) return (toast(tx("nameIt"), true), false);
    setBusy(busyAs);
    try {
      const f = await toFile();
      if (!f) return (toast(tx("nothingChanged"), true), false);
      const r = await saveSkin(f);
      if (r.error || !r.id) return (toast(r.error ?? tx("couldntSave"), true), false);
      setSkinId(r.id);
      setDirty(false);
      if (andApply) {
        const a = await applySkin(r.id);
        gameChanged();
        if (a.error) return (toast(a.error, true), false);
        toast(a.skipped?.length ? tx("appliedSome", { skipped: a.skipped.join("; ") }) : tx("applied", { name: f.name }));
      } else toast(r.reapplied ? tx("savedReapplied", { name: f.name }) : tx("saved", { name: f.name }));
      void qc.invalidateQueries({ queryKey: ["skins", "list"] });
      return true;
    } catch (e) {
      toast(errorText(e, tx("couldntSave")), true);
      return false;
    } finally {
      setBusy(null);
    }
  };

  /** Test in Play (the header's button): puts the skin on (saved first when changed), then starts
   *  the game on your last mode and map (restarted if it's open: skins load with the map) and puts
   *  that weapon in your hands when you spawn. A player model or hands skin just starts the game. */
  const testInPlay = async () => {
    const w = weapons.data?.weapons.find((x) => x.id === weaponId);
    if (edited > 0) {
      if (!(await save(true, "play"))) return;
    } else if (skinId) {
      setBusy("play");
      try {
        const a = await applySkin(skinId);
        gameChanged();
        if (a.error) return toast(a.error, true);
      } catch (e) {
        return toast(errorText(e), true);
      } finally {
        setBusy(null);
      }
    } else return;
    setBusy("play");
    try {
      const now = await weaponLive().catch(() => null);
      if (now?.running && !(await ask(tx("play.restartNote"), { ok: tx("play.restart") }))) return;
      const r = await post<{ ok?: boolean }>("/api/app/launch", { lang: gameLanguage(), ...(now?.running ? { restart: true } : {}) });
      if (r.error) return toast(serverText(r), true);
    } finally {
      setBusy(null);
    }
    const give = !w || w.kind === "player" || w.kind === "hands" || weaponId === "hands" || weaponId.startsWith("player:") ? "" : w.custom ? weaponId.replace(/^custom:/, "") : `weapon_${weaponId}`;
    if (!give) return toast(tx("play.starting"));
    toast(tx("play.startingWith", { weapon: label(weaponId) }));
    // (the game takes a while to start: asked again until it answers; the weapon waits for your spawn)
    for (let i = 0; i < 40; i++) {
      await new Promise((r) => setTimeout(r, 3000));
      const g = await giveInGame(give).catch(() => null);
      if (g?.ok) return;
    }
    toast(tx("play.buyIt", { weapon: label(weaponId) }));
  };

  const open = async (s: SavedSkin) => {
    if (dirty && !(await ask(tx("dropChanges"), { ok: tx("open") }))) return;
    const f = await getSkin(s.id).catch((e) => (toast(errorText(e), true), null));
    if (!f) return;
    setWeaponId(f.weapon);
    setName(f.name);
    setSkinId(f.id);
    setDither(f.dither);
    setCurrent(false);
    const next: Record<string, Edit> = {};
    const nextLayers: Record<string, SkinLayer[]> = {};
    for (const m of f.models) {
      for (const t of m.textures) next[key(m.path, t.index)] = { look: { ...plainLook(), picture: t.png }, png: t.png };
      if (m.layers?.length) nextLayers[m.path] = m.layers;
    }
    setEdits(next);
    setLayers(nextLayers);
    setSel(-1);
    setSlot((f.models[0]?.slot as Slot) ?? "v");
    setDirty(false);
  };

  /** Another weapon or model: a skin is for one, so this starts a new skin for it (saving the
   *  open one's id under another weapon would write over that skin). */
  const pickWeapon = async (id: string) => {
    if (id === weaponId) return;
    if (dirty && !(await ask(tx("dropChanges"), { ok: tx("switchWeapon") }))) return;
    setEdits({});
    setLayers({});
    setSel(-1);
    setName("");
    setSkinId(undefined);
    setDirty(false);
    setWeaponId(id);
    setSlot(id.startsWith("player:") ? "m" : "v");
  };

  const fresh = async () => {
    if (dirty && !(await ask(tx("dropChanges"), { ok: tx("startOver") }))) return;
    setEdits({});
    setLayers({});
    setSel(-1);
    setName("");
    setSkinId(undefined);
    setDirty(false);
  };

  const act = async (what: string, f: () => Promise<{ error?: string; cancelled?: boolean }>, done?: string) => {
    setBusy(what);
    try {
      const r = await f();
      if (r.error) toast(r.error, true);
      else if (!r.cancelled && done) toast(done);
      void qc.invalidateQueries({ queryKey: ["skins", "list"] });
      gameChanged();
    } finally {
      setBusy(null);
    }
  };

  if (weapons.isPending) return <Loading text={tx("reading")} />;
  if (weapons.isError) return <LoadError text={errorText(weapons.error, tx("couldntRead"))} onRetry={() => weapons.refetch()} />;
  const stock = weapons.data.weapons.filter((w) => !w.custom && (w.kind ?? "weapon") === "weapon");
  const custom = weapons.data.weapons.filter((w) => w.custom);
  const players = weapons.data.weapons.filter((w) => w.kind === "player");
  const hands = weapons.data.weapons.find((w) => w.kind === "hands");
  const skins = saved.data?.skins ?? [];
  const label = (id: string) => (id === "hands" ? tx("handsLabel") : weapons.data.weapons.find((w) => w.id === id)?.label ?? id.replace(/^(custom|player):/, ""));
  // a skin a server can take: a game weapon's or a team's player model
  const revertedText = (id: string) => (id === "hands" ? tx("revertedHands") : tx("reverted", { weapon: label(id) }));
  const sendable = (id: string) => (!id.startsWith("custom:") && id !== "hands" && id !== "player:vip");

  return (
    <div className="cs sks tl-page">
      <StudioPlayAction
        tool="skins"
        play={{
          run: () => void testInPlay(),
          reason: busy && busy !== "play" ? undefined : edited > 0 && !name.trim() ? tx("nameIt") : edited === 0 && !skinId ? tr("nav:crossLink.testInPlayNoSkin") : undefined,
          busy: busy === "play",
          busyLabel: tx("busy.play"),
          info: tx("play.info", { weapon: label(weaponId) }),
        }}
      />
      <div className="tl-head cs-head-row">
        <p className="cs-target" role="note">
          {tx("whatIsIt", { game: weapons.data.game === "czero" ? "Condition Zero" : "Counter-Strike 1.6" })}
        </p>
      </div>
      <div className="sks-grid">
        <aside className="panel cs-list sks-side" aria-label={tx("yourSkins")}>
          <div className="sks-side-head">
            <h3>{tx("yourSkins")}</h3>
            <button type="button" className="btn small" onClick={() => void fresh()}>{tx("newSkin")}</button>
          </div>
          {skins.length === 0 && <p className="muted small-note">{tx("noneYet")}</p>}
          <ul className="sks-saved" aria-label={tx("savedSkins")}>
            {skins.map((s) => (
              <li key={s.id} className={s.id === skinId ? "on" : ""}>
                <button type="button" className="sks-saved-open" onClick={() => void open(s)} title={tx("openToEdit")}>
                  {s.thumb ? <img src={s.thumb} alt="" /> : <span className="sks-no-thumb" aria-hidden="true" />}
                  <span className="cs-item-name">
                    {s.name}
                    <span className="muted">{label(s.weapon)}</span>
                  </span>
                  {s.applied && <span className="cs-tag own">{tx("inGame")}</span>}
                  {s.earned && <span className="cs-tag" title={s.earned.label ?? ""}>{tx("earned")}</span>}
                </button>
                <span className="sks-saved-act">
                  {s.applied ? (
                    <BusyButton className="btn small" busy={busy === `revert:${s.id}`} disabled={!!busy} label={tx("revert")} busyLabel={tx("busy.reverting")} onClick={() => void act(`revert:${s.id}`, () => revertSkin({ id: s.id }), revertedText(s.weapon))} />
                  ) : (
                    <BusyButton className="btn small" busy={busy === `apply:${s.id}`} disabled={!!busy} label={tx("apply")} busyLabel={tx("busy.applying")} onClick={() => void act(`apply:${s.id}`, () => applySkin(s.id), tx("applied", { name: s.name }))} />
                  )}
                  <button type="button" className="btn small" disabled={!!busy} onClick={() => void act(`share:${s.id}`, () => exportSkin(s.id), tx("sharedFile"))} title={tx("shareHelp")}>{tx("share")}</button>
                  <button type="button" className="btn small" disabled={!!busy} onClick={() => useNav.getState().go("tools", `community:publish:skin:${s.id}`)} title={tx("publishHelp")}>{tx("publish")}</button>
                  {sendable(s.weapon) && (
                    <button type="button" className="btn small" aria-expanded={servers === s.id} onClick={() => setServers(servers === s.id ? null : s.id)} title={tx("servers.help")}>{tx("servers.button")}</button>
                  )}
                  <button
                    type="button"
                    className="btn small danger"
                    disabled={!!busy}
                    onClick={async () => {
                      if (await ask(tx("deleteAsk", { name: s.name }), { ok: tx("delete"), danger: true })) void act(`del:${s.id}`, () => deleteSkin(s.id), tx("deleted", { name: s.name }));
                    }}
                  >
                    {tx("delete")}
                  </button>
                </span>
                {servers === s.id && <ServerList id={s.id} />}
              </li>
            ))}
          </ul>
          <BusyButton className="btn" busy={busy === "import"} disabled={!!busy} label={tx("openFile")} busyLabel={tx("busy.opening")} onClick={() => void act("import", importSkin, tx("imported"))} />
          <p className="muted small-note">{tx("sharingNote")}</p>
        </aside>

        <section className="panel sks-show" aria-label={tx("preview")}>
          <div className="sks-pick">
            <label className="cs-ctl">
              <span>{tx("weapon")}</span>
              <select value={weaponId} onChange={(e) => void pickWeapon(e.target.value)} aria-label={tx("weapon")}>
                <optgroup label={tx("stockWeapons")}>
                  {stock.map((w) => <option key={w.id} value={w.id}>{w.label}</option>)}
                </optgroup>
                {custom.length > 0 && (
                  <optgroup label={tx("customWeapons")}>
                    {custom.map((w) => <option key={w.id} value={w.id}>{w.label}</option>)}
                  </optgroup>
                )}
                {players.length > 0 && (
                  <optgroup label={tx("playerModels")}>
                    {players.map((w) => <option key={w.id} value={w.id}>{tx(`team.${w.team ?? "ct"}`, { name: w.label })}</option>)}
                  </optgroup>
                )}
                {hands && (
                  <optgroup label={tx("handsGroup")}>
                    <option value={hands.id}>{tx("handsLabel")}</option>
                  </optgroup>
                )}
              </select>
            </label>
            <Segmented
              label={tx("model")}
              options={models.map((m) => [m.slot, tx(`slot.${m.slot}`)] as const)}
              current={model?.slot ?? "v"}
              onPick={(v) => setSlot(v as Slot)}
            />
          </div>
          {!model ? (
            <p className="muted">{tx("noModels")}</p>
          ) : (
            <>
              {model.slot === "v" && (
                <div className="row sks-viewpick">
                  <Segmented label={tx("view.label")} values="game 360" labels={[tx("view.game"), tx("view.360")].join("|")} current={view3d} onPick={(v) => setView3d(v as View3d)} />
                  <span className="muted small-note">{tx(firstPerson ? "view.gameNote" : "view.360Note")}</span>
                </div>
              )}
              {model.slot !== "v" && <p className="muted small-note sks-viewpick">{tx("view.360Note")}</p>}
              <div className={firstPerson ? "sks-view sks-fp" : "sks-view"}>
                {bundle.isError ? (
                  <LoadError text={errorText(bundle.error, tx("couldntOpenModel"))} onRetry={() => bundle.refetch()} />
                ) : !bundle.data || !info.data ? (
                  <p className="muted cs-preview-wait"><span className="spinner" aria-hidden="true" /> {tx("loading3d")}</p>
                ) : (
                  <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3d")}</p>}>
                    <PreviewBoundary reset={model.path}>
                      <ModelView
                        item={viewItem!}
                        bundle={bundle.data}
                        skin={0}
                        body={NO_BODY}
                        anim={pose}
                        playing={false}
                        wire={false}
                        camera="skins"
                        view={firstPerson ? "firstperson" : "orbit"}
                        framePose
                        textureUrls={viewUrls}
                        pickRef={pickRef}
                        sticker={sel >= 0 && mine[sel] ? { drag: true, onMove: (h) => changeLayer(sel, { point: h.point, normal: h.normal }) } : undefined}
                        onDropFile={kind === "hands" ? undefined : (f, hit) => void addPicture(f, hit)}
                        outline={outline}
                      />
                    </PreviewBoundary>
                  </Suspense>
                )}
                {firstPerson && bundle.data && <span className="sks-crosshair" aria-hidden="true" />}
              </div>
              <p className="muted small-note">{tx("previewNote", { file: model.path })} {kind !== "hands" && tx(sel >= 0 ? "stickers.dragNote" : "stickers.dropNote")}</p>
              <div className="row sks-share">
                <ShareButton
                  card={() => {
                    const facts: Pair[] = [[tx("shareFacts.textures"), edited - stickerCount], [tx("shareFacts.stickers"), stickerCount]];
                    const main = canvasIn(document.querySelector(".sks-view"));
                    return card("skin", { name: name.trim() || tx("namePlaceholder", { weapon: weapon?.label ?? "" }), kind: tx("shareKind", { weapon: label(weaponId) }), facts }, main ? { images: { main } } : {});
                  }}
                />
              </div>
              <div className="sks-textures" role="listbox" aria-label={tx("textures")}>
                {info.isPending && <Loading text={tx("readingTextures")} />}
                {info.isError && <LoadError text={errorText(info.error, tx("couldntOpenModel"))} onRetry={() => info.refetch()} />}
                {textures.map((t, i) => (
                  <button key={t.index} type="button" role="option" aria-selected={t === tex} className="sks-tex" onClick={() => setPicked(i)} title={`${t.name} (${t.width}×${t.height})`}>
                    <img src={urls[i]} alt="" />
                    <span>{t.name.replace(/\.bmp$/i, "")}</span>
                    {edits[key(model.path, t.index)] && <i className="sks-changed" aria-label={tx("changed")} />}
                  </button>
                ))}
              </div>
            </>
          )}
        </section>

        <section className="panel cs-main sks-tools" aria-label={tx("tools")}>
          {tex && model ? (
            <>
              <div className="sks-tex-head">
                <h3>{tex.name}</h3>
                <span className="muted">
                  {tx("size", { w: tex.width, h: tex.height })}
                  {tex.masked && <> · {tx("masked")} <Info text={tx("maskedHelp")} /></>}
                  {edit?.colors != null && <> · {tx("colors", { count: edit.colors })}</>}
                </span>
              </div>
              <div className="sks-big-wrap">
                <button type="button" className="sks-big" onClick={partAt} aria-label={tx("clickPart")} title={tx("clickPart")}>
                  <img src={urls[textures.indexOf(tex)]} alt={tex.name} style={{ aspectRatio: `${tex.width} / ${tex.height}` }} />
                </button>
              </div>

              <fieldset className="sks-group">
                <legend>{tx("picture")}</legend>
                <div className="row">
                  <button type="button" className="btn" onClick={() => file.current?.click()}>{tx("replacePicture")}</button>
                  <input ref={file} type="file" accept="image/png,image/jpeg" hidden aria-label={tx("replacePicture")} onChange={(e) => (void pickPicture(e.target.files?.[0]), (e.target.value = ""))} />
                  <Segmented label={tx("fit")} values="stretch cover" labels={[tx("fitStretch"), tx("fitCover")].join("|")} current={fit} onPick={(v) => setFit(v as typeof fit)} />
                </div>
                <div className="row">
                  <button type="button" className="btn small" onClick={() => void act("export-tex", () => exportTexture({ png: urls[textures.indexOf(tex)], width: tex.width, height: tex.height, name: tex.name }), tx("exported"))}>{tx("exportPng")}</button>
                  {look.picture && <button type="button" className="btn small" onClick={() => setLook({ ...look, picture: undefined })}>{tx("backToGame")}</button>}
                </div>
                <p className="muted small-note">{tx("pictureNote")}</p>
              </fieldset>

              <fieldset className="sks-group">
                <legend>{tx("color")}</legend>
                <div className="row sks-swatches" role="group" aria-label={tx("quickColors")}>
                  <span className="muted">{tx("quickColors")}</span>
                  {TINTS.map(([k, c]) => (
                    <button
                      key={k}
                      type="button"
                      className="sks-swatch"
                      style={{ background: c }}
                      aria-label={tx(`quickColor.${k}`)}
                      title={tx(`quickColor.${k}`)}
                      aria-pressed={look.tint?.color === c && look.tint.amount > 0}
                      onClick={() => setLook({ ...look, tint: { color: c, amount: look.tint?.amount || 85 } })}
                    />
                  ))}
                </div>
                {(["hue", "saturation", "brightness"] as const).map((k) => (
                  <label key={k} className="cs-ctl sks-slider">
                    <span>{tx(k)}</span>
                    <input type="range" min={k === "hue" ? -180 : -100} max={k === "hue" ? 180 : 100} value={look[k]} onChange={(e) => setLook({ ...look, [k]: Number(e.target.value) })} />
                    <output>{look[k]}</output>
                  </label>
                ))}
                <div className="row sks-tint">
                  <label className="cs-ctl">
                    <span>{tx("tint")}</span>
                    <input type="color" value={look.tint?.color ?? START_COLOR} onChange={(e) => setLook({ ...look, tint: { color: e.target.value, amount: look.tint?.amount || 70 } })} aria-label={tx("tintColor")} />
                  </label>
                  <label className="cs-ctl sks-slider">
                    <span>{tx("tintAmount")}</span>
                    <input type="range" min={0} max={100} value={look.tint?.amount ?? 0} onChange={(e) => setLook({ ...look, tint: { color: look.tint?.color ?? START_COLOR, amount: Number(e.target.value) } })} />
                    <output>{look.tint?.amount ?? 0}</output>
                  </label>
                </div>
              </fieldset>

              <fieldset className="sks-group">
                <legend>
                  {tx("parts")} <Info text={tx("partsHelp")} />
                </legend>
                <div className="row">
                  <input type="color" value={partColor} onChange={(e) => setPartColor(e.target.value)} aria-label={tx("partColor")} />
                  <Segmented label={tx("partMode")} values="tint paint" labels={[tx("partTint"), tx("partPaint")].join("|")} current={partMode} onPick={(v) => setPartMode(v as typeof partMode)} />
                  {look.fills.length > 0 && <button type="button" className="btn small" onClick={() => setLook({ ...look, fills: look.fills.slice(0, -1) })}>{tx("undoPart")}</button>}
                </div>
                <p className="muted small-note">{tx("partsNote", { count: look.fills.length })}</p>
              </fieldset>

              {kind !== "hands" && (
                <StickersPanel
                  layers={mine}
                  sel={sel}
                  onSelect={(i) => setSel(i === sel ? -1 : i)}
                  onChange={changeLayer}
                  onText={(i, t) => void setText(i, t)}
                  onShape={setShape}
                  onRemove={(i) => (setMine((l) => l.filter((_, k) => k !== i)), setSel(-1))}
                  onMove={(i, by) => {
                    setMine((l) => {
                      const n = [...l];
                      const j = i + by;
                      if (j < 0 || j >= n.length) return l;
                      [n[i], n[j]] = [n[j], n[i]];
                      return n;
                    });
                    setSel(i + by);
                  }}
                  onAddPicture={(f) => void addPicture(f)}
                  onAddText={() => void addText()}
                  onAddShape={(sh) => void addShape(sh)}
                  spots={spots}
                  onSpot={(i, w) => void toSpot(i, w)}
                  maxWidth={maxWidth}
                  busy={!!busy}
                />
              )}

              <div className="row sks-wide">
                {kind === "weapon" && <BusyButton className="btn" busy={busy === "all"} disabled={!!busy || isPlain(look)} label={tx("allModels")} busyLabel={tx("busy.all")} onClick={() => void allModels()} />}
                <button type="button" className="btn" disabled={!edit} onClick={() => setLook(plainLook())}>{tx("resetTexture")}</button>
              </div>

              <fieldset className="sks-group sks-save">
                <legend>{tx("saveSkin")}</legend>
                <label className="cs-ctl">
                  <span>{tx("name")}</span>
                  <input type="text" maxLength={40} value={name} placeholder={tx("namePlaceholder", { weapon: weapon?.label ?? "" })} onChange={(e) => (setName(e.target.value), setDirty(true))} />
                </label>
                <label className="tl-check">
                  <input type="checkbox" checked={dither} onChange={(e) => setDither(e.target.checked)} />
                  {tx("dither")} <Info text={tx("ditherHelp")} />
                </label>
                <label className="tl-check">
                  <input type="checkbox" checked={current} onChange={(e) => (setCurrent(e.target.checked), setEdits({}))} disabled={edited > 0} />
                  {tx("fromCurrent")} <Info text={tx("fromCurrentHelp")} />
                </label>
                <div className="row">
                  <BusyButton className="btn primary" busy={busy === "apply"} disabled={!!busy || edited === 0} label={tx("saveApply")} busyLabel={tx("busy.applying")} onClick={() => void save(true)} />
                  <BusyButton className="btn" busy={busy === "save"} disabled={!!busy || edited === 0} label={tx("save")} busyLabel={tx("busy.saving")} onClick={() => void save(false)} />
                  {weapon && skins.some((s) => s.applied && s.weapon === weapon.id) && (
                    <BusyButton className="btn" busy={busy === "revert"} disabled={!!busy} label={tx("revertWeapon", { weapon: weapon.label })} busyLabel={tx("busy.reverting")} onClick={() => void act("revert", () => revertSkin({ weapon: weapon.id }), revertedText(weapon.id))} />
                  )}
                </div>
                <p className="muted small-note">{tx("changedCount", { count: edited - stickerCount })} {stickerCount > 0 && tx("stickersOn", { count: stickerCount })} {tx("clientOnly")}</p>
              </fieldset>
            </>
          ) : (
            <p className="muted">{tx("pickTexture")}</p>
          )}
        </section>
      </div>
    </div>
  );
}

/** A saved skin's servers: send it to one of yours (players download it when they join), or take it off. */
function ServerList({ id }: { id: string }) {
  const toast = useToast();
  const list = useQuery({ queryKey: ["skins", "servers", id], queryFn: () => skinServers(id) });
  const [busy, setBusy] = useState<string | null>(null);
  if (list.isPending) return <Loading text={tx("servers.reading")} />;
  if (list.isError) return <LoadError text={errorText(list.error)} onRetry={() => list.refetch()} />;
  const all = list.data.servers ?? [];
  if (!all.length) return <p className="muted small-note">{tx("servers.none")}</p>;
  const go = async (server: string, remove: boolean, name: string) => {
    setBusy(server);
    try {
      const r = await sendSkin({ id, server, remove });
      if (r.error) return toast(r.error, true);
      toast(r.warning ?? tx(remove ? "servers.removed" : "servers.sent", { server: name }), !!r.warning);
      void list.refetch();
    } finally {
      setBusy(null);
    }
  };
  return (
    <ul className="sks-servers" aria-label={tx("servers.button")}>
      {all.map((v) => (
        <li key={v.id}>
          <span>{v.name}</span>
          <BusyButton className="btn small" busy={busy === v.id} disabled={!!busy} label={tx(v.on ? "servers.remove" : "servers.send")} busyLabel={tx(v.on ? "servers.removing" : "servers.sending")} onClick={() => void go(v.id, v.on, v.name)} />
        </li>
      ))}
      <li className="muted small-note">{tx("servers.note")}</li>
    </ul>
  );
}
