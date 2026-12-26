// Skin Studio (2.0): new textures on a weapon's models, its attributes untouched. Pick a stock
// or Weapon Studio weapon, then each of its models (first person, in hands, on the ground): its
// textures with thumbnails, a live 3D preview of exactly what the game will draw (8-bit, the
// app's quantizer), and the tools: a picture, hue / saturation / brightness, a tint (any color,
// or a quick one), a recolor by part (the model's own parts in plain words: grip, barrel, slide,
// stock; tools/skinparts.rs: picked on the 3D model, the texture or a list), export / import as PNG. Saved skins are applied
// to your own game as client-side model files (tools/weaponskins.rs) and shared as .lsskin files.
// 2.0: stickers (a picture, text or shape placed on the model in 3D and baked into the textures
// under it: goldsrc/decal.rs), the player models and the first-person hands, and Send to a server.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { StudioPlayAction } from "../../../stores/studioPlay";
import { giveInGame, liveStatus as weaponLive } from "../weapons/weaponsApi";
import { getAnimation, type Animation, type ModelBundle } from "../assets/assetsApi";
import { lazy, Suspense, useEffect, useMemo, useRef, useState } from "react";
import { useDirty, useNav, useSaveOnQuit } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { BusyButton, Info, LoadError, Segmented, useConfirm, useToast } from "../../../ui";
import { NumBox } from "../../../numberSlider";
import { Loading } from "../common";
import { MenuButton } from "../common/Menu";
import { holdPointer } from "../common/pointerHold";
import { errorText, post } from "../common/api";
import { PreviewBoundary } from "../common/StudioKit";
import { ActionBar } from "../common/ActionBar";
import { DraftBanner, discardDraft, draftText, useDraft } from "../common/drafts";
import { gameLanguage, hasText, serverList, serverText, tr, type Vars } from "../../../i18n";
import { decodeParts, fitPicture, glow, isPlain, plainLook, render, START_COLOR, TINTS, type Fill, type Look, type RecolorMode } from "./paint";
import {
  applySkin, decals, deleteSkin, exportSkin, exportTexture, getSkin, importSkin, listSkins, modelTextures, quantize, revertSkin, saveSkin, sendSkin, skinBundle, skinServers, skinWeapons, spot,
  type DecalTexture, type ModelTextures, type SavedSkin, type SkinFile, type SkinFileLook, type SkinFileTexture, type SkinLayer, type SkinPart, type SkinTexture, type SkinWeapon,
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
/** per texture (path#index): its look, and what that look is as the game's 8-bit texture;
 *  `baked`: opened from a skin saved before looks were kept (its colors are in its picture) */
type Edit = { look: Look; png?: string; colors?: number; baked?: boolean };
/** Skin Studio's recovery copy (common/drafts.tsx): the open skin as it's being edited */
type SkinDraft = { weaponId: string; slot?: Slot; current?: boolean; edits?: Record<string, Edit>; layers?: Record<string, SkinLayer[]>; name?: string; skinId?: string; dither?: boolean; fit?: "stretch" | "cover" };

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

function useModel(path: string | undefined, current: boolean, weapon: string) {
  return useQuery({ queryKey: ["skins", "model", path, current], queryFn: () => modelTextures(path!, current, weapon), enabled: !!path, ...KEEP });
}

/** A part's recolor as it starts (the first change to a part makes it). */
type PartDraft = Omit<Fill, "part">;
const DRAFT: PartDraft = { mode: "tint", color: START_COLOR, hue: 60, amount: 100 };
/** each texture's part labels (decoded once per model answer) */
const labelCache = new WeakMap<SkinTexture, Uint8Array>();
const labelsOf = (t: SkinTexture) => {
  let l = labelCache.get(t);
  if (!l) labelCache.set(t, (l = decodeParts(t.parts, t.width * t.height)));
  return l;
};

/** A texture's look as the skin file keeps it: its parts by id (grip, barrel), not the page's
 *  numbers; `base`: the texture it started from when that was what you had in the game. */
function fileLook(e: Edit, mi: ModelTextures, base?: string): SkinFileLook {
  const l = e.look;
  const fills = l.fills.flatMap((f) => {
    const id = mi.parts?.[f.part - 1]?.id;
    return id ? [{ part: id, mode: f.mode, color: f.color, hue: f.hue, amount: f.amount }] : [];
  });
  return { hue: l.hue, saturation: l.saturation, brightness: l.brightness, tint: l.tint, fills, picture: l.picture, base: l.base ?? base, ...(e.baked ? { baked: true } : {}) };
}

/** A saved texture opened to edit: its look again (changes start over from the game's texture, so
 *  a recolor replaces the last instead of going on top of it), or, for a skin saved before looks
 *  were kept (or a part this model no longer has), its picture with the colors baked in. */
function editOf(t: SkinFileTexture, mi: ModelTextures | null): Edit {
  const baked: Edit = { look: { ...plainLook(), picture: t.png }, png: t.png, baked: true };
  const l = t.look;
  if (!l || !mi) return baked;
  const fills: Fill[] = [];
  for (const f of l.fills) {
    const label = (mi.parts ?? []).findIndex((p) => p.id === f.part) + 1;
    if (!label) return baked;
    fills.push({ part: label, mode: f.mode, color: f.color, hue: f.hue, amount: f.amount });
  }
  const look: Look = { hue: l.hue, saturation: l.saturation, brightness: l.brightness, tint: l.tint, fills, picture: l.picture, base: l.base };
  return { look, png: t.png, ...(l.baked ? { baked: true } : {}) };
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
  // the part picked (its id: grip, barrel...), the one lit up on the model and the texture, and
  // how a part not yet recolored starts
  const [selPart, setSelPart] = useState<string | null>(null);
  const [lit, setLit] = useState<string | null>(null);
  const [draft, setDraft] = useState<PartDraft>(DRAFT);
  const [busy, setBusy] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);
  // stickers per model path, the selected one, and what they make of the textures
  const [layers, setLayers] = useState<Record<string, SkinLayer[]>>({});
  const [sel, setSel] = useState(-1);
  const [stuck, setStuck] = useState<{ path: string; urls: Record<number, string>; outlines: (number[][] | null)[] }>({ path: "", urls: {}, outlines: [] });
  const [servers, setServers] = useState<string | null>(null);
  // the tools' tab, and the saved skins' list (opened from the top bar)
  const [tab, setTab] = useState<"color" | "picture" | "stickers">("color");
  const [skinsOpen, setSkinsOpen] = useState(false);
  // a picture as it was chosen, per texture (Fit fits it again)
  const sources = useRef<Record<string, string>>({});
  const pickRef = useRef<Pick | null>(null);
  // dev builds: the browser tests find the model's surface on screen
  if (import.meta.env.DEV) (window as unknown as { __lsSkinPick?: typeof pickRef }).__lsSkinPick = pickRef;
  // (a new skin with changes is unsaved too, before anything else is touched)
  const unsavedRef = useRef(false);
  const savedId = useRef<string | undefined>(undefined);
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
  const info = useModel(model?.path, current, weaponId);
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
  const parts = useMemo(() => (tex ? labelsOf(tex) : undefined), [tex]);
  // the model's parts that are on the textures shown (the hands skin: the hands' only)
  const modelParts: SkinPart[] = useMemo(() => {
    const shown = new Set(textures.map((t) => t.index));
    return (info.data?.parts ?? []).filter((p) => p.textures.some((i) => shown.has(i)));
  }, [info.data, textures]);
  const labelOfPart = (id: string | null) => (id ? (info.data?.parts ?? []).findIndex((p) => p.id === id) + 1 : 0);
  // (the app's words for a part, else the name the app sent: a part this page doesn't know yet)
  const partName = (p: SkinPart) => (hasText(`partName.${p.id}`, "skins") ? tx(`partName.${p.id}`) : p.name);
  const edit = tex && model ? edits[key(model.path, tex.index)] : undefined;
  const look = edit?.look ?? plainLook();

  useEffect(() => (setPicked(null), setSel(-1), setSelPart(null), setLit(null)), [model?.path]);

  // Undo / Redo: the design (every texture's look and every model's stickers) before each change.
  // One step per change, never by the clock: everything one press changes while it's down (a sticker
  // dragged over the model, a slider dragged) is one step, from the press to its let-go (or the press
  // lost), however long it pauses; a click's change (it comes after the let-go) is a step of its own;
  // typing in one field, or one color picker's session, is one step until that field is left or its
  // value is set (the native change event); anything else (a slider's arrow key, a list pick) is one.
  type Snap = { edits: Record<string, Edit>; layers: Record<string, SkinLayer[]> };
  const hist = useRef<{ past: Snap[]; future: Snap[] }>({ past: [], future: [] });
  const [, histTick] = useState(0);
  const nowSnap = useRef<Snap>({ edits, layers });
  nowSnap.current = { edits, layers };
  /** the press now down in the studio, and whether it has its step yet */
  const press = useRef<{ stepped: boolean } | null>(null);
  /** the field being typed in (or color picker open) whose changes are one step so far */
  const field = useRef<Element | null>(null);
  const push = () => {
    const h = hist.current;
    h.past.push(nowSnap.current);
    if (h.past.length > 100) h.past.shift();
    h.future = [];
    histTick((n) => n + 1);
  };
  const remember = () => {
    const p = press.current;
    if (p) {
      if (!p.stepped) push();
      p.stepped = true;
      return;
    }
    const a = document.activeElement;
    const typing = (a instanceof HTMLInputElement && /^(text|search|color|number)$/.test(a.type)) || a instanceof HTMLTextAreaElement;
    if (typing && field.current === a) return;
    push();
    field.current = typing ? a : null;
  };
  // (a field left, or its value set, ends its step)
  useEffect(() => {
    const done = () => void (field.current = null);
    window.addEventListener("focusout", done, true);
    window.addEventListener("change", done, true);
    return () => {
      window.removeEventListener("focusout", done, true);
      window.removeEventListener("change", done, true);
    };
  }, []);
  const onPress = (e: React.PointerEvent) => {
    // (outside every view's own handlers: the press is open before a sticker drag's first move)
    if (press.current) return;
    press.current = { stepped: false };
    field.current = null;
    holdPointer(e.nativeEvent, {
      capture: false,
      early: true,
      end: () => void (press.current = null),
    });
  };
  const travel = (back: boolean) => {
    const h = hist.current;
    const to = (back ? h.past : h.future).pop();
    if (!to) return;
    (back ? h.future : h.past).push(nowSnap.current);
    field.current = null;
    if (press.current) press.current.stepped = false;
    setEdits(to.edits);
    setLayers(to.layers);
    setSel(-1);
    setDirty(true);
    histTick((n) => n + 1);
  };
  const forget = () => {
    hist.current = { past: [], future: [] };
    histTick((n) => n + 1);
  };
  useEffect(() => {
    const keys = (e: KeyboardEvent) => {
      if (!(e.ctrlKey || e.metaKey) || e.altKey) return;
      const t = e.target as HTMLElement | null;
      if (t && (t.isContentEditable || /^(INPUT|TEXTAREA|SELECT)$/.test(t.tagName))) return;
      const k = e.key.toLowerCase();
      if (k === "z" || k === "y") {
        e.preventDefault();
        travel(k === "z" && !e.shiftKey);
      }
    };
    window.addEventListener("keydown", keys);
    return () => window.removeEventListener("keydown", keys);
  });

  // each changed look becomes the 8-bit texture (a moment after the last change)
  const pending = useRef(0);
  const remake = async (t: SkinTexture, l: Look, k: string) => {
    const n = ++pending.current;
    try {
      const rgba = await render(t.png, t.width, t.height, l, labelsOf(t));
      const q = await quantize({ png: rgba, width: t.width, height: t.height, masked: t.masked, dither });
      if (q.error) return toast(serverText(q), true);
      setEdits((e) => (e[k] && e[k].look === l ? { ...e, [k]: { look: l, png: q.png, colors: q.colors } } : e));
    } catch (e) {
      if (n === pending.current) toast(errorText(e, tx("couldntMake")), true);
    }
  };
  const timer = useRef<number>();
  const setLook = (l: Look, t = tex, path = model?.path) => {
    if (!t || !path) return;
    const k = key(path, t.index);
    remember();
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
  const baseUrls = useMemo(() => (info.data?.textures ?? []).map((t) => urls[textures.findIndex((x) => x.index === t.index)] ?? t.png), [info.data, textures, urls]);
  // a part lit up (picked a moment ago, or under the mouse in the list): its textures with it glowing
  const [litUrls, setLitUrls] = useState<{ key: string; urls: Record<number, string> }>({ key: "", urls: {} });
  const urlsGen = useRef(0);
  const gen = useMemo(() => ++urlsGen.current, [baseUrls]);
  const litKey = lit && info.data ? `${model?.path}|${lit}|${gen}` : "";
  useEffect(() => {
    if (!lit || !info.data) return;
    const label = labelOfPart(lit);
    const part = info.data.parts?.[label - 1];
    if (!part) return;
    let gone = false;
    void (async () => {
      const out: Record<number, string> = {};
      for (const i of part.textures) {
        const t = info.data!.textures[i];
        if (t) out[i] = await glow(baseUrls[i], t.width, t.height, labelsOf(t), label).catch(() => baseUrls[i]);
      }
      if (!gone) setLitUrls({ key: litKey, urls: out });
    })();
    return () => void (gone = true);
  }, [litKey]); // eslint-disable-line react-hooks/exhaustive-deps
  const viewUrls = useMemo(() => (litKey && litUrls.key === litKey ? baseUrls.map((u, i) => litUrls.urls[i] ?? u) : baseUrls), [baseUrls, litUrls, litKey]);
  const flashTimer = useRef<number>();
  const flash = (id: string) => {
    setLit(id);
    window.clearTimeout(flashTimer.current);
    flashTimer.current = window.setTimeout(() => setLit((l) => (l === id ? null : l)), 1200);
  };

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
          toast(serverText(r), true);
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

  /** `follow`: the rest of a change already in its step (a text sticker's picture, made after its words) */
  const setMine = (f: (l: SkinLayer[]) => SkinLayer[], follow = false) => {
    if (!model) return;
    const path = model.path;
    if (!follow) remember();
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
    setMine((l) => l.map((x, k) => (k === i && x.text === text ? { ...x, png: pic.png, height: (x.width * pic.height) / pic.width } : x)), true);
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
      const fitted = await fitPicture(url, tex.width, tex.height, fit);
      if (model) sources.current[key(model.path, tex.index)] = url;
      setLook({ ...look, picture: fitted });
    } catch {
      toast(tx("pictureUnreadable"), true);
    }
  };

  /** Stretch / Fill and crop: the picture already used is fitted again. */
  const pickFit = async (f: "stretch" | "cover") => {
    setFit(f);
    const src = tex && model ? sources.current[key(model.path, tex.index)] : undefined;
    if (!tex || !src || !look.picture) return;
    try {
      setLook({ ...look, picture: await fitPicture(src, tex.width, tex.height, f) });
    } catch {
      toast(tx("pictureUnreadable"), true);
    }
  };

  // Recolor by part: a part picked on the model, the texture or the list; its recolor goes on every
  // texture of this model it's on, as one step (one Undo)
  const partUnder = (e: React.MouseEvent<HTMLElement>) => {
    if (!tex || !parts) return 0;
    const r = e.currentTarget.getBoundingClientRect();
    const x = Math.floor(((e.clientX - r.left) / r.width) * tex.width), y = Math.floor(((e.clientY - r.top) / r.height) * tex.height);
    return parts[Math.min(tex.height - 1, Math.max(0, y)) * tex.width + Math.min(tex.width - 1, Math.max(0, x))];
  };
  const [hoverPart, setHoverPart] = useState(0);
  const bigWidth = tex ? `min(100%, ${Math.min(480, Math.round((360 * tex.width) / tex.height))}px)` : undefined;
  const selectPart = (id: string, fromModel = false) => {
    const p = info.data?.parts?.find((x) => x.id === id);
    if (!p) return;
    setSelPart(id);
    setTab("color");
    flash(id);
    // (its texture in the tools, when the picked one isn't one of its)
    if (!tex || !p.textures.includes(tex.index)) {
      const i = textures.findIndex((t) => p.textures.includes(t.index));
      if (i >= 0) setPicked(i);
    }
    if (fromModel) document.getElementById("sks-part-controls")?.scrollIntoView({ block: "nearest" });
  };
  const partAt = (e: React.MouseEvent<HTMLElement>) => {
    const label = partUnder(e);
    const p = label ? info.data?.parts?.[label - 1] : undefined;
    if (!p) return toast(tx("noPartThere"));
    selectPart(p.id);
  };
  /** The part's recolor now (from the first of its textures that has one). */
  const fillOf = (id: string | null): Fill | undefined => {
    const label = labelOfPart(id);
    const p = info.data?.parts?.[label - 1];
    if (!p || !model) return undefined;
    for (const i of p.textures) {
      const f = edits[key(model.path, i)]?.look.fills.find((x) => x.part === label);
      if (f) return f;
    }
    return undefined;
  };
  const partTimer = useRef<number>();
  const partQueue = useRef<[SkinTexture, Look, string][]>([]);
  /** Recolors a part (null: takes its recolor off), on each of its textures in this model. */
  const setPartFill = (id: string, fill: PartDraft | null) => {
    const label = labelOfPart(id);
    const p = info.data?.parts?.[label - 1];
    if (!p || !model || !info.data) return;
    const path = model.path;
    const list = p.textures.map((i) => info.data!.textures[i]).filter(Boolean);
    remember();
    setDirty(true);
    setEdits((e) => {
      const n = { ...e };
      const queue: [SkinTexture, Look, string][] = [];
      for (const t of list) {
        const k = key(path, t.index);
        const was = n[k]?.look ?? plainLook();
        const l: Look = { ...was, fills: [...was.fills.filter((f) => f.part !== label), ...(fill ? [{ ...fill, part: label }] : [])] };
        if (isPlain(l)) delete n[k];
        else {
          n[k] = { ...n[k], look: l };
          queue.push([t, l, k]);
        }
      }
      partQueue.current = queue;
      return n;
    });
    window.clearTimeout(partTimer.current);
    partTimer.current = window.setTimeout(() => {
      for (const [t, l, k] of partQueue.current) void remake(t, l, k);
    }, 180);
  };
  const changePart = (patch: Partial<PartDraft>) => {
    if (!selPart) return;
    const now = fillOf(selPart);
    const next: PartDraft = { ...(now ? { mode: now.mode, color: now.color, hue: now.hue, amount: now.amount } : draft), ...patch };
    setDraft(next);
    setPartFill(selPart, next);
  };
  // a click on the 3D model (not a drag that turns it) picks the part under it, on the Color tab
  const down = useRef<{ x: number; y: number; t: number } | null>(null);
  const pickOnModel = (e: React.PointerEvent) => {
    const d = down.current;
    down.current = null;
    if (!d || tab !== "color" || e.button !== 0 || !(e.target instanceof HTMLCanvasElement) || Math.hypot(e.clientX - d.x, e.clientY - d.y) > 5 || Date.now() - d.t > 700) return;
    const hit = pickRef.current?.(e.clientX, e.clientY);
    if (!hit) return;
    const t = hit.texture != null ? info.data?.textures[hit.texture] : undefined;
    const label = t && hit.texel ? labelsOf(t)[hit.texel[1] * t.width + hit.texel[0]] : 0;
    const p = label ? info.data?.parts?.[label - 1] : undefined;
    if (!p || !modelParts.includes(p)) return toast(tx("noPartThere"));
    selectPart(p.id, true);
  };

  // the same color changes on every texture of the weapon's three models (a picture also goes on
  // the textures of the same name and size), and each recolored part on that part of the others
  // (the grip on every model that has a grip)
  const partFills = (): Record<string, Fill> => {
    const out: Record<string, Fill> = {};
    if (!model || !info.data) return out;
    for (const t of info.data.textures) {
      for (const f of edits[key(model.path, t.index)]?.look.fills ?? []) {
        const id = info.data.parts?.[f.part - 1]?.id;
        if (id && !out[id]) out[id] = f;
      }
    }
    return out;
  };
  const allModels = async () => {
    if (!tex || !model) return;
    remember();
    setBusy("all");
    const byPart = partFills();
    try {
      for (const m of models) {
        const mi: ModelTextures = await qc.fetchQuery({ queryKey: ["skins", "model", m.path, current], queryFn: () => modelTextures(m.path, current, weaponId), ...KEEP });
        for (const t of mi.textures) {
          if (m.path === model.path && t.index === tex.index) continue;
          // (the player's hands and sleeves keep their look: only the gun changes)
          if (isHand(t.name) && !isHand(tex.name)) continue;
          const k = key(m.path, t.index);
          const same = t.name.toLowerCase() === tex.name.toLowerCase() && t.width === tex.width && t.height === tex.height;
          // (this model's parts keep their own recolors; the others get this model's, part by part)
          const fills: Fill[] =
            m.path === model.path
              ? edits[k]?.look.fills ?? []
              : (mi.parts ?? []).flatMap((p, i) => (byPart[p.id] && p.textures.includes(t.index) ? [{ ...byPart[p.id], part: i + 1 }] : []));
          const l: Look = { hue: look.hue, saturation: look.saturation, brightness: look.brightness, tint: look.tint, fills, picture: same ? look.picture : undefined, base: edits[k]?.look.base };
          if (isPlain(l)) continue;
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
      const mi = await qc.fetchQuery({ queryKey: ["skins", "model", m.path, current], queryFn: () => modelTextures(m.path, current, weaponId), ...KEEP });
      const list = mi.textures.filter((t) => edits[key(m.path, t.index)]);
      if (!list.length && !ml.length) continue;
      const tex: SkinFile["models"][number]["textures"] = [];
      for (const t of list) {
        const e = edits[key(m.path, t.index)];
        let png = e.png;
        if (!png) {
          const q = await quantize({ png: await render(t.png, t.width, t.height, e.look, labelsOf(t)), width: t.width, height: t.height, masked: t.masked, dither });
          if (q.error) throw new Error(q.error);
          png = q.png;
        }
        tex.push({ index: t.index, name: t.name, width: t.width, height: t.height, masked: t.masked, png, look: fileLook(e, mi, current ? t.png : undefined) });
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
      if (r.error || !r.id) return (toast(r.error ? serverText(r) : tx("couldntSave"), true), false);
      setSkinId(r.id);
      savedId.current = r.id;
      setDirty(false);
      if (andApply) {
        const a = await applySkin(r.id);
        gameChanged();
        if (a.error) return (toast(serverText(a), true), false);
        toast(a.skipped?.length ? tx("appliedSome", { skipped: serverList(a, "skipped").join("; ") }) : tx("applied", { name: f.name }));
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

  // 2.0 (UX audit C): like every studio, unsaved work is kept in a recovery copy and saved on quit
  const unsaved = dirty || (!skinId && edited > 0);
  unsavedRef.current = unsaved;
  useSaveOnQuit("skins", async () => !unsavedRef.current || save(false), () => void discardDraft("skins"));
  useDraft("skins", unsaved, () => (edited > 0 ? { name: name.trim() || draftText("untitled"), data: { weaponId, slot, current, edits, layers, name, skinId, dither, fit } satisfies SkinDraft } : null));
  const recover = (d: SkinDraft) => {
    if (!d?.weaponId || !weapons.data?.weapons.some((w) => w.id === d.weaponId)) return false;
    forget();
    setWeaponId(d.weaponId);
    setSlot(d.slot ?? "v");
    setCurrent(!!d.current);
    setEdits(d.edits ?? {});
    setLayers(d.layers ?? {});
    setSel(-1);
    setName(d.name ?? "");
    setSkinId(d.skinId);
    setDither(d.dither ?? true);
    setFit(d.fit ?? "stretch");
    setDirty(true);
    return true;
  };

  /** Playtest (the header's button): puts the skin on (saved first when changed), then starts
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
        if (a.error) return toast(serverText(a), true);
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

  const open = async (s: SavedSkin, quiet = false) => {
    if (!quiet && dirty && !(await ask(tx("dropChanges"), { ok: tx("open") }))) return;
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
      // (the model's parts, to turn the file's part ids back into the page's part numbers)
      const mi = m.textures.some((t) => t.look)
        ? await qc.fetchQuery({ queryKey: ["skins", "model", m.path, false], queryFn: () => modelTextures(m.path, false, f.weapon), ...KEEP }).catch(() => null)
        : null;
      for (const t of m.textures) next[key(m.path, t.index)] = editOf(t, mi);
      if (m.layers?.length) nextLayers[m.path] = m.layers;
    }
    setEdits(next);
    setLayers(nextLayers);
    setSel(-1);
    setSlot((f.models[0]?.slot as Slot) ?? "v");
    setDirty(false);
    forget();
    setSkinsOpen(false);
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
    forget();
  };

  /** New skin for this weapon or model: from the game's own look, or from what's in the game now. */
  const fresh = async (fromCurrent = false, quiet = false) => {
    if (!quiet && dirty && !(await ask(tx("dropChanges"), { ok: tx("startOver") }))) return;
    setCurrent(fromCurrent);
    forget();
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
      if (r.error) toast(serverText(r), true);
      else if (!r.cancelled && done) toast(done);
      void qc.invalidateQueries({ queryKey: ["skins", "list"] });
      gameChanged();
    } finally {
      setBusy(null);
    }
  };

  /** saved first when there's anything unsaved (as every studio's Publish… and Send to servers… are), then `next` with its id */
  const savedThen = async (next: (id: string) => unknown) => {
    if (unsaved && !(await save(false))) return;
    const id = savedId.current ?? skinId;
    if (id) await next(id);
  };
  /** "Undo changes": back to the saved skin (or a new one, if it was never saved) */
  const undoChanges = async () => {
    const s = (saved.data?.skins ?? []).find((x) => x.id === skinId);
    if (s) await open(s, true);
    else await fresh(current, true);
    discardDraft("skins");
  };
  const workingLabel = !busy ? null : busy === "save" ? tx("busy.saving") : busy === "apply" || busy.startsWith("apply:") ? tx("busy.applying") : busy === "revert" || busy.startsWith("revert:") ? tx("busy.reverting") : busy === "play" ? tx("busy.play") : busy === "import" ? tx("busy.opening") : busy === "all" ? tx("busy.all") : tx("busy.working");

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

  const cat = kind === "player" ? "players" : kind === "hands" ? "hands" : "weapons";
  const firstOf = { weapons: stock[0]?.id ?? custom[0]?.id, players: players[0]?.id, hands: hands?.id } as Record<string, string | undefined>;
  const cats = (["weapons", "players", "hands"] as const).filter((c) => firstOf[c]);
  const open1 = skins.find((s) => s.id === skinId);
  const status = dirty || (!skinId && edited > 0) ? "unsaved" : open1?.applied ? "inGame" : skinId ? "saved" : "new";
  const appliedHere = !!weapon && skins.some((s) => s.applied && s.weapon === weapon.id);
  const handTex = kind === "weapon" && model?.slot === "v" ? textures.filter((t) => isHand(t.name)) : [];
  const gunTex = textures.filter((t) => !handTex.includes(t));
  const texButton = (t: SkinTexture) => {
    const i = textures.indexOf(t);
    return (
      <button key={t.index} type="button" role="option" aria-selected={t === tex} className="sks-tex" onClick={() => setPicked(i)} title={`${t.name} (${t.width}×${t.height})`}>
        <img src={urls[i]} alt="" />
        <span>{t.name.replace(/\.bmp$/i, "")}</span>
        {model && edits[key(model.path, t.index)] && <i className="sks-changed" aria-label={tx("changed")} />}
      </button>
    );
  };

  return (
    <div className="cs sks tl-page" onPointerDownCapture={onPress}>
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

      <DraftBanner<SkinDraft> tool="skins" hidden={unsaved} onRecover={(d) => recover(d)} />
      {/* the top bar: your skins, a new one, what it's for and its name (saving is the bar at the bottom, as in every studio) */}
      <div className="panel sks-bar" role="group" aria-label={tx("bar")}>
        <div className="sks-bar-row">
          <div className="sks-bar-part">
            <button type="button" className="btn" aria-expanded={skinsOpen} aria-controls="sks-drawer" onClick={() => setSkinsOpen((o) => !o)}>
              {tx("yourSkinsCount", { count: skins.length })} <span aria-hidden="true">{skinsOpen ? "▴" : "▾"}</span>
            </button>
            <MenuButton
              label={<>{tx("newSkin")} <span aria-hidden="true">▾</span></>}
              icon={false}
              align="start"
              items={[
                { label: tx("newFromGame"), note: tx("newFromGameNote"), onClick: () => void fresh(false) },
                { label: tx("newFromCurrent"), note: tx("fromCurrentHelp"), onClick: () => void fresh(true) },
              ]}
            />
          </div>
          <div className="sks-bar-part">
            <span className="sks-bar-label" aria-hidden="true">{tx("skinFor")}</span>
            <Segmented label={tx("skinFor")} options={cats.map((c) => [c, tx(`cat.${c}`)] as const)} current={cat} onPick={(c) => firstOf[c] && c !== cat && void pickWeapon(firstOf[c]!)} />
            {cat !== "hands" && (
              <select value={weaponId} onChange={(e) => void pickWeapon(e.target.value)} aria-label={tx("weapon")}>
                {cat === "weapons" ? (
                  <>
                    <optgroup label={tx("stockWeapons")}>{stock.map((w) => <option key={w.id} value={w.id}>{w.label}</option>)}</optgroup>
                    {custom.length > 0 && <optgroup label={tx("customWeapons")}>{custom.map((w) => <option key={w.id} value={w.id}>{w.label}</option>)}</optgroup>}
                  </>
                ) : (
                  players.map((w) => <option key={w.id} value={w.id}>{tx(`team.${w.team ?? "ct"}`, { name: w.label })}</option>)
                )}
              </select>
            )}
            {cat === "hands" && <span className="muted">{tx("handsLabel")}</span>}
          </div>
        </div>
        <div className="sks-bar-row">
          <div className="sks-bar-part sks-bar-name">
            <label className="sks-bar-label" htmlFor="sks-name">{tx("name")}</label>
            <input id="sks-name" type="text" maxLength={40} value={name} placeholder={tx("namePlaceholder", { weapon: weapon?.label ?? "" })} onChange={(e) => (setName(e.target.value), setDirty(true))} />
            {(status === "inGame" || status === "saved") && <span className={`sks-status ${status}`} role="status">{tx(`status.${status}`)}</span>}
          </div>
        </div>
      </div>

      {skinsOpen && (
        <section id="sks-drawer" className="panel sks-drawer" aria-label={tx("yourSkins")}>
          <div className="sks-drawer-head">
            <h3>{tx("yourSkins")}</h3>
            <BusyButton className="btn small" busy={busy === "import"} disabled={!!busy} label={tx("openFile")} busyLabel={tx("busy.opening")} onClick={() => void act("import", importSkin, tx("imported"))} />
          </div>
          {skins.length === 0 && <p className="muted small-note">{tx("noneYet")}</p>}
          <ul className="sks-saved" aria-label={tx("savedSkins")}>
            {skins.map((s) => (
              <li key={s.id} className={s.id === skinId ? "on" : ""}>
                <button type="button" className="sks-saved-open" onClick={() => void open(s)} title={tx("openToEdit")}>
                  {s.thumb ? <img src={s.thumb} alt="" /> : <span className="sks-no-thumb" aria-hidden="true" />}
                  <span className="cs-item-name">
                    {s.name}
                    <span className="muted">
                      {label(s.weapon)}
                      {s.applied && <> · {tx("inGame")}</>}
                    </span>
                  </span>
                  {s.earned && <span className="cs-tag" title={s.earned.label ?? ""}>{tx("earned")}</span>}
                </button>
                {s.applied ? (
                  <BusyButton className="btn small" busy={busy === `revert:${s.id}`} disabled={!!busy} label={tx("takeOut")} busyLabel={tx("busy.reverting")} onClick={() => void act(`revert:${s.id}`, () => revertSkin({ id: s.id }), revertedText(s.weapon))} />
                ) : (
                  <BusyButton className="btn small" busy={busy === `apply:${s.id}`} disabled={!!busy} label={tx("putInGame")} busyLabel={tx("busy.applying")} onClick={() => void act(`apply:${s.id}`, () => applySkin(s.id), tx("applied", { name: s.name }))} />
                )}
                <MenuButton
                  label=""
                  className="btn small"
                  title={tx("moreFor", { name: s.name })}
                  items={[
                    { label: tx("edit"), onClick: () => void open(s) },
                    { label: tx("saveFile"), note: tx("shareHelp"), disabled: !!busy, onClick: () => void act(`share:${s.id}`, () => exportSkin(s.id), tx("sharedFile")) },
                    { label: tr("toolsCommon:studio.publish"), note: tx("publishHelp"), onClick: () => useNav.getState().go("tools", `community:publish:skin:${s.id}`) },
                    { label: tx("servers.menu"), note: tx("servers.help"), hidden: !sendable(s.weapon), onClick: () => setServers(servers === s.id ? null : s.id) },
                    { label: tx("delete"), danger: true, separator: true, disabled: !!busy, onClick: async () => void ((await ask(tx("deleteAsk", { name: s.name }), { ok: tx("delete"), danger: true })) && act(`del:${s.id}`, () => deleteSkin(s.id), tx("deleted", { name: s.name }))) },
                  ]}
                />
                {servers === s.id && <ServerList id={s.id} />}
              </li>
            ))}
          </ul>
          <p className="muted small-note">{tx("whatIsIt", { game: weapons.data.game === "czero" ? "Condition Zero" : "Counter-Strike 1.6" })} {tx("sharingNote")}</p>
        </section>
      )}

      <div className="sks-grid">
        <section className="panel sks-show" aria-label={tx("preview")}>
          {!model ? (
            <p className="muted">{tx("noModels")}</p>
          ) : (
            <>
              <div className="row sks-viewbar">
                <Segmented label={tx("model")} options={models.map((m) => [m.slot, tx(`slot.${m.slot}`)] as const)} current={model.slot} onPick={(v) => setSlot(v as Slot)} />
                {model.slot === "v" && <Segmented label={tx("view.label")} values="game 360" labels={[tx("view.game"), tx("view.360")].join("|")} current={view3d} onPick={(v) => setView3d(v as View3d)} />}
              </div>
              <div
                className={firstPerson ? "sks-view sks-fp" : "sks-view"}
                onPointerDown={(e) => void (down.current = e.button === 0 ? { x: e.clientX, y: e.clientY, t: Date.now() } : null)}
                onPointerUp={pickOnModel}
              >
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
              <p className="muted small-note sks-viewnote">
                {tx(firstPerson ? "view.gameNote" : "view.360Note")} {tab === "color" && modelParts.length > 0 && tx("recolor.clickModel")} {kind !== "hands" && tx(sel >= 0 ? "stickers.dragNote" : "stickers.dropNote")}
                {current && <> {tx("fromCurrentOn")}</>}
              </p>
              <div className="row sks-viewbar sks-share">
                <label className="tl-check">
                  <input type="checkbox" checked={dither} onChange={(e) => setDither(e.target.checked)} />
                  {tx("dither")} <Info text={tx("ditherHelp")} />
                </label>
                <span className="sks-grow" />
                <button type="button" className="btn small" disabled={!hist.current.past.length} onClick={() => travel(true)} title={tx("undoKey")}>{tx("undo")}</button>
                <button type="button" className="btn small" disabled={!hist.current.future.length} onClick={() => travel(false)} title={tx("redoKey")}>{tx("redo")}</button>
                <ShareButton
                  label={tr("toolsCommon:studio.pictureCard")}
                  card={() => {
                    const facts: Pair[] = [[tx("shareFacts.textures"), edited - stickerCount], [tx("shareFacts.stickers"), stickerCount]];
                    const main = canvasIn(document.querySelector(".sks-view"));
                    return card("skin", { name: name.trim() || tx("namePlaceholder", { weapon: weapon?.label ?? "" }), kind: tx("shareKind", { weapon: label(weaponId) }), facts }, main ? { images: { main } } : {});
                  }}
                />
              </div>
              <div className="sks-texgroups" role="listbox" aria-label={tx("textures")}>
                {info.isPending && <Loading text={tx("readingTextures")} />}
                {info.isError && <LoadError text={errorText(info.error, tx("couldntOpenModel"))} onRetry={() => info.refetch()} />}
                {handTex.length > 0 && <h4 className="sks-texgroup-head">{tx("texGun")}</h4>}
                <div className="sks-textures">{gunTex.map(texButton)}</div>
                {handTex.length > 0 && (
                  <>
                    <h4 className="sks-texgroup-head">
                      {tx("texHands")} <span className="muted small-note">{tx("texHandsNote")}</span>
                    </h4>
                    <div className="sks-textures">{handTex.map(texButton)}</div>
                  </>
                )}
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
              {edit?.baked && <p className="muted small-note sks-baked" role="note">{tx("bakedNote")}</p>}
              <div className="chips sks-tabs" role="tablist" aria-label={tx("tools")}>
                {(["color", "picture", ...(kind !== "hands" ? ["stickers"] : [])] as const).map((t) => (
                  <button key={t} type="button" role="tab" className="chip" aria-selected={tab === t || (t === "color" && tab === "stickers" && kind === "hands")} onClick={() => setTab(t as typeof tab)}>
                    {t === "stickers" ? tx("tab.stickersCount", { count: mine.length }) : tx(`tab.${t}`)}
                  </button>
                ))}
              </div>

              {(tab === "color" || (tab === "stickers" && kind === "hands")) && (
                <>
                  <fieldset className="sks-group">
                    <legend>{tx("color")}</legend>
                    <div className="row sks-swatches" role="group" aria-label={tx("quickColors")}>
                      <span className="muted">{tx("quickColors")}</span>
                      {TINTS.map(([k, c]) => (
                        <button key={k} type="button" className="sks-swatch" style={{ background: c }} aria-label={tx(`quickColor.${k}`)} title={tx(`quickColor.${k}`)} aria-pressed={look.tint?.color === c && look.tint.amount > 0} onClick={() => setLook({ ...look, tint: { color: c, amount: look.tint?.amount || 85 } })} />
                      ))}
                    </div>
                    {(["hue", "saturation", "brightness"] as const).map((k) => (
                      <label key={k} className="cs-ctl sks-slider">
                        <span>{tx(k)}</span>
                        <input type="range" min={k === "hue" ? -180 : -100} max={k === "hue" ? 180 : 100} value={look[k]} aria-label={tx(k)} onChange={(e) => setLook({ ...look, [k]: Number(e.target.value) })} />
                        <NumBox value={look[k]} min={k === "hue" ? -180 : -100} max={k === "hue" ? 180 : 100} label={tx(k)} onChange={(n) => setLook({ ...look, [k]: n })} />
                      </label>
                    ))}
                    <div className="row sks-tint">
                      <label className="cs-ctl">
                        <span>{tx("tint")}</span>
                        <input type="color" value={look.tint?.color ?? START_COLOR} onChange={(e) => setLook({ ...look, tint: { color: e.target.value, amount: look.tint?.amount || 70 } })} aria-label={tx("tintColor")} />
                      </label>
                      <label className="cs-ctl sks-slider">
                        <span>{tx("tintAmount")}</span>
                        <input type="range" min={0} max={100} value={look.tint?.amount ?? 0} aria-label={tx("tintAmount")} onChange={(e) => setLook({ ...look, tint: { color: look.tint?.color ?? START_COLOR, amount: Number(e.target.value) } })} />
                        <NumBox value={look.tint?.amount ?? 0} min={0} max={100} label={tx("tintAmount")} onChange={(amount) => setLook({ ...look, tint: { color: look.tint?.color ?? START_COLOR, amount } })} />
                      </label>
                    </div>
                  </fieldset>
                  <PartsPanel
                    parts={modelParts}
                    name={partName}
                    sel={selPart}
                    fill={fillOf}
                    draft={draft}
                    onSelect={(id) => selectPart(id)}
                    onHover={(id) => (id ? setLit(id) : setLit(null))}
                    onChange={changePart}
                    onClear={(id) => setPartFill(id, null)}
                  />
                  {/* the texture, always; picking a part on it when the model's parts are known */}
                  <fieldset className="sks-group">
                    <legend>{tx("recolor.texture", { name: tex.name.replace(/\.bmp$/i, "") })}</legend>
                    <div className="sks-big-wrap">
                      {modelParts.length > 0 ? (
                        <button type="button" className="sks-big" style={{ width: bigWidth }} onClick={partAt} onMouseMove={(e) => setHoverPart(partUnder(e))} onMouseLeave={() => setHoverPart(0)} aria-label={tx("clickPart")} title={tx("clickPart")}>
                          <img src={urls[textures.indexOf(tex)]} alt={tex.name} style={{ aspectRatio: `${tex.width} / ${tex.height}` }} />
                          <PartGlow parts={parts} width={tex.width} height={tex.height} part={hoverPart || labelOfPart(selPart)} />
                        </button>
                      ) : (
                        <div className="sks-big sks-big-plain" style={{ width: bigWidth }}>
                          <img src={urls[textures.indexOf(tex)]} alt={tex.name} style={{ aspectRatio: `${tex.width} / ${tex.height}` }} />
                        </div>
                      )}
                    </div>
                    {modelParts.length > 0 && (
                      <p className="muted small-note">
                        {hoverPart && info.data?.parts?.[hoverPart - 1] ? partName(info.data.parts[hoverPart - 1]) : tx("recolor.textureNote")}
                      </p>
                    )}
                  </fieldset>
                </>
              )}

              {tab === "picture" && (
                <fieldset className="sks-group">
                  <legend>{tx("picture")}</legend>
                  <p className="muted small-note sks-tight">{tx("pictureWhat")}</p>
                  <div className="row">
                    <Segmented label={tx("fit")} values="stretch cover" labels={[tx("fitStretch"), tx("fitCover")].join("|")} current={fit} onPick={(v) => void pickFit(v as typeof fit)} />
                    <button type="button" className="btn" onClick={() => file.current?.click()}>{tx("replacePicture")}</button>
                    <input ref={file} type="file" accept="image/png,image/jpeg" hidden aria-label={tx("replacePicture")} onChange={(e) => (void pickPicture(e.target.files?.[0]), (e.target.value = ""))} />
                  </div>
                  <div className="row">
                    <button type="button" className="btn small" onClick={() => void act("export-tex", () => exportTexture({ png: urls[textures.indexOf(tex)], width: tex.width, height: tex.height, name: tex.name }), tx("exported"))}>{tx("exportPng")}</button>
                    {look.picture && <button type="button" className="btn small" onClick={() => setLook({ ...look, picture: undefined })}>{tx("backToGame")}</button>}
                  </div>
                  <p className="muted small-note">{tx("pictureNote")}</p>
                </fieldset>
              )}

              {tab === "stickers" && kind !== "hands" && (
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

              <div className="row sks-foot">
                {kind === "weapon" && models.length > 1 && <BusyButton className="btn small" busy={busy === "all"} disabled={!!busy || (isPlain(look) && Object.keys(partFills()).length === 0)} label={tx("allModels")} busyLabel={tx("busy.all")} onClick={() => void allModels()} />}
                <button type="button" className="btn small" disabled={!edit} onClick={() => setLook(plainLook())}>{tx("resetTexture")}</button>
              </div>
              <p className="muted small-note">{tx("changedCount", { count: edited - stickerCount })} {stickerCount > 0 && tx("stickersOn", { count: stickerCount })} {tx("clientOnly")}</p>
            </>
          ) : (
            <p className="muted">{tx("pickTexture")}</p>
          )}
        </section>
      </div>
      <ActionBar
        saveKey
        dirty={unsaved}
        working={workingLabel}
        where={tx("barWhere")}
        save={{ onClick: () => save(false), busyLabel: tx("busy.saving"), disabled: !unsaved || edited === 0 }}
        undo={() => void undoChanges()}
        actions={[
          { label: tx("takeOutWeapon", { weapon: weapon ? label(weapon.id) : "" }), busyLabel: tx("busy.reverting"), hidden: !appliedHere || !weapon, onClick: () => weapon && act("revert", () => revertSkin({ weapon: weapon.id }), revertedText(weapon.id)) },
          { label: unsaved ? tx("saveApply") : tx("putInGameBar"), busyLabel: tx("busy.applying"), hidden: !unsaved && (!skinId || !!open1?.applied), disabled: edited === 0 && !skinId, onClick: () => (unsaved ? save(true) : skinId && act("apply", () => applySkin(skinId), tx("applied", { name: name.trim() }))) },
        ]}
        publish={{
          disabled: edited === 0 && !skinId,
          title: edited === 0 && !skinId ? tr("toolsCommon:studio.pickFirst") : tx("publishHelp"),
          // (after the save is seen: leaving at once would still ask about unsaved changes)
          onClick: () => void savedThen((id) => setTimeout(() => useNav.getState().go("tools", `community:publish:skin:${id}`))),
        }}
        send={{
          disabled: (edited === 0 && !skinId) || !sendable(weaponId),
          title: !sendable(weaponId) ? tx("servers.notSendable") : edited === 0 && !skinId ? tr("toolsCommon:studio.pickFirst") : tx("servers.help"),
          onClick: () => void savedThen((id) => (setSkinsOpen(true), setServers(id))),
        }}
        more={[
          { label: tx("saveFile"), note: tx("shareHelp"), disabled: edited === 0 && !skinId, onClick: () => void savedThen((id) => act(`share:${id}`, () => exportSkin(id), tx("sharedFile"))) },
          { label: tx("openFile"), onClick: () => void act("import", importSkin, tx("imported")) },
          { label: tx("delete"), danger: true, hidden: !skinId, onClick: async () => void (skinId && (await ask(tx("deleteAsk", { name: name.trim() || skinId }), { ok: tx("delete"), danger: true })) && act(`del:${skinId}`, () => deleteSkin(skinId), tx("deleted", { name: name.trim() || skinId })).then(() => fresh(current, true))) },
        ]}
        reset={false}
      />
    </div>
  );
}

/** The part of the texture under the mouse (else the one picked), lit up over the texture. */
function PartGlow({ parts, width, height, part }: { parts?: Uint8Array; width: number; height: number; part: number }) {
  const ref = useRef<HTMLCanvasElement>(null);
  useEffect(() => {
    const c = ref.current;
    const g = c?.getContext("2d");
    if (!c || !g) return;
    c.width = width;
    c.height = height;
    if (!parts || !part) return;
    const img = g.createImageData(width, height);
    for (let i = 0; i < width * height; i++) if (parts[i] === part) img.data.set([255, 225, 74, 120], i * 4);
    g.putImageData(img, 0, 0);
  }, [parts, width, height, part]);
  return <canvas ref={ref} className="sks-partglow" aria-hidden="true" />;
}

/** Recolor a part: the model's parts in plain words (pick one here, on the 3D model or on the
 *  texture), and the picked part's recolor: Tint, Hue or Color, its color or hue turn, strength. */
function PartsPanel(p: {
  parts: SkinPart[];
  name: (part: SkinPart) => string;
  sel: string | null;
  fill: (id: string | null) => Fill | undefined;
  draft: PartDraft;
  onSelect: (id: string) => void;
  onHover: (id: string | null) => void;
  onChange: (patch: Partial<PartDraft>) => void;
  onClear: (id: string) => void;
}) {
  const picked = p.parts.find((x) => x.id === p.sel);
  const now = p.fill(p.sel);
  const v: PartDraft = now ?? p.draft;
  const label = picked ? p.name(picked) : "";
  const modes: RecolorMode[] = ["tint", "hue", "color"];
  // (a part not recolored yet shows nothing as picked: no mode, no color, no strength; a color
  // picked then starts it, in the last mode used unless that was Hue, which takes no color)
  const startMode: RecolorMode = p.draft.mode === "hue" ? "tint" : p.draft.mode;
  const start = { amount: p.draft.amount || 100 };
  const pickColor = (color: string) => p.onChange(now ? { color } : { ...start, color, mode: startMode });
  return (
    <fieldset className="sks-group sks-parts">
      <legend>
        {tx("recolor.title")} <Info text={tx("recolor.help")} />
      </legend>
      {p.parts.length === 0 ? (
        <p className="muted small-note">{tx("recolor.none")}</p>
      ) : (
        <>
          <p className="muted small-note sks-tight">{tx("recolor.pick")}</p>
          <div className="sks-partlist" role="listbox" aria-label={tx("recolor.list")} onMouseLeave={() => p.onHover(null)}>
            {p.parts.map((x) => {
              const f = p.fill(x.id);
              return (
                <button key={x.id} type="button" role="option" aria-selected={x.id === p.sel} className="sks-part" onClick={() => p.onSelect(x.id)} onMouseEnter={() => p.onHover(x.id)} onFocus={() => p.onHover(x.id)} onBlur={() => p.onHover(null)}>
                  <i className={f ? "sks-part-swatch on" : "sks-part-swatch"} style={f && f.mode !== "hue" ? { background: f.color } : undefined} aria-hidden="true">{f?.mode === "hue" ? "↻" : ""}</i>
                  <span>{p.name(x)}</span>
                  {f && <span className="sr-only">{tx("recolor.recolored")}</span>}
                </button>
              );
            })}
          </div>
          {picked ? (
            <div id="sks-part-controls" className="sks-partctl" role="group" aria-label={tx("recolor.controls", { part: label })}>
              <div className="row sks-partctl-head">
                <strong>{label}</strong>
                <span className="muted">{now ? tx(`recolor.state.${now.mode}`, { deg: now.hue > 0 ? `+${now.hue}` : String(now.hue) }) : tx("recolor.state.none")}</span>
                <span className="sks-grow" />
                <button type="button" className="btn small" disabled={!now} onClick={() => p.onClear(picked.id)} aria-label={tx("recolor.clearPart", { part: label })}>{tx("recolor.clear")}</button>
              </div>
              <Segmented label={tx("recolor.mode")} values={modes.join(" ")} labels={modes.map((m) => tx(`recolor.modes.${m}`)).join("|")} current={now?.mode ?? ""} onPick={(m) => p.onChange(now ? { mode: m as RecolorMode } : { ...start, mode: m as RecolorMode })} />
              {now?.mode === "hue" ? (
                <label className="cs-ctl sks-slider">
                  <span>{tx("recolor.turn")}</span>
                  <input type="range" min={-180} max={180} value={v.hue} aria-label={tx("recolor.turn")} onChange={(e) => p.onChange({ hue: Number(e.target.value) })} />
                  <NumBox value={v.hue} min={-180} max={180} suffix="°" label={tx("recolor.turn")} onChange={(hue) => p.onChange({ hue })} />
                </label>
              ) : (
                <div className="row sks-swatches" role="group" aria-label={tx("recolor.colors")}>
                  {TINTS.map(([k, c]) => (
                    <button key={k} type="button" className="sks-swatch" style={{ background: c }} aria-label={tx(`quickColor.${k}`)} title={tx(`quickColor.${k}`)} aria-pressed={!!now && now.color === c} onClick={() => pickColor(c)} />
                  ))}
                  {/* (not recolored: a plain "Custom…" over the color picker, not a color that looks
                      picked; the same input either way, so a picker open when the recolor starts stays open) */}
                  <span className={now ? "sks-color" : "btn small sks-custom"}>
                    {!now && tx("recolor.custom")}
                    <input type="color" value={v.color} onChange={(e) => pickColor(e.target.value)} aria-label={tx("recolor.color", { part: label })} title={tx("recolor.color", { part: label })} />
                  </span>
                </div>
              )}
              <label className="cs-ctl sks-slider">
                <span>{tx("recolor.amount")}</span>
                <input type="range" min={0} max={100} value={now ? v.amount : 0} disabled={!now} aria-label={tx("recolor.amount")} onChange={(e) => p.onChange({ amount: Number(e.target.value) })} />
                {/* (empty until a color is picked, as the "–" was) */}
                <NumBox value={now ? v.amount : null} min={0} max={100} disabled={!now} label={tx("recolor.amount")} onChange={(amount) => p.onChange({ amount })} />
              </label>
              <p className="muted small-note">{now ? tx(`recolor.note.${now.mode}`) : tx("recolor.pickColor")}</p>
            </div>
          ) : (
            <p className="muted small-note">{tx("recolor.pickFirst")}</p>
          )}
        </>
      )}
    </fieldset>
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
      if (r.error) return toast(serverText(r), true);
      toast(r.warning ? serverText(r, "warning") : tx(remove ? "servers.removed" : "servers.sent", { server: name }), !!r.warning);
      void list.refetch();
    } finally {
      setBusy(null);
    }
  };
  return (
    <ul className="sks-servers" aria-label={tx("servers.button")}>
      {all.map((v) => (
        <li key={v.id}>
          <span>{v.name}{v.fits === false && !v.on && <small className="muted"> · {tx("servers.czOnly")}</small>}</span>
          <BusyButton className="btn small" busy={busy === v.id} disabled={!!busy || (v.fits === false && !v.on)} title={v.fits === false && !v.on ? tx("servers.czOnlyWhy") : undefined} label={tx(v.on ? "servers.remove" : "servers.send")} busyLabel={tx(v.on ? "servers.removing" : "servers.sending")} onClick={() => void go(v.id, v.on, v.name)} />
        </li>
      ))}
      <li className="muted small-note">{tx("servers.note")}</li>
    </ul>
  );
}
