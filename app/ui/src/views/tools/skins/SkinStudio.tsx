// Skin Studio (2.0): new textures on a weapon's models, its attributes untouched. Pick a stock
// or Weapon Studio weapon, then each of its models (first person, in hands, on the ground): its
// textures with thumbnails, a live 3D preview of exactly what the game will draw (8-bit, the
// app's quantizer), and the tools: a picture, hue / saturation / brightness, a tint ("Make it
// pink"), fills by part (the model's UV pieces), export / import as PNG. Saved skins are applied
// to your own game as client-side model files (tools/weaponskins.rs) and shared as .lsskin files.

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { lazy, Suspense, useEffect, useMemo, useRef, useState } from "react";
import { useDirty, useNav } from "../../../store";
import { useToolArg } from "../../../stores/tools";
import { BusyButton, Info, LoadError, Segmented, useConfirm, useToast } from "../../../ui";
import { Loading } from "../common";
import { errorText } from "../common/api";
import { PreviewBoundary } from "../common/StudioKit";
import { tr, type Vars } from "../../../i18n";
import { decodeParts, fitPicture, isPlain, PINK, plainLook, render, type Look } from "./paint";
import {
  applySkin, deleteSkin, exportSkin, exportTexture, getSkin, importSkin, listSkins, modelTextures, quantize, revertSkin, saveSkin, skinBundle, skinWeapons,
  type SavedSkin, type SkinFile, type SkinTexture, type SkinWeapon,
} from "./skinsApi";
import "../creatures/creatures.css";
import "./skins.css";

const ModelView = lazy(() => import("../assets/ModelView").then((m) => ({ default: m.ModelView })));
const tx = (k: string, v?: Vars) => tr(k, v, "skins");
const key = (path: string, i: number) => `${path}#${i}`;

type Slot = "v" | "p" | "w";
/** textures of the hands in first-person models */
const HANDS = /glove|hand|finger|arm|sleeve|view_skin|wrist/i;
/** per texture (path#index): its look, and what that look is as the game's 8-bit texture */
type Edit = { look: Look; png?: string; colors?: number };

function useModel(path: string | undefined, current: boolean) {
  return useQuery({ queryKey: ["skins", "model", path, current], queryFn: () => modelTextures(path!, current), enabled: !!path, staleTime: 60_000 });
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
  const [picked, setPicked] = useState(0);
  const [name, setName] = useState("");
  const [skinId, setSkinId] = useState<string | undefined>();
  const [dither, setDither] = useState(true);
  const [fit, setFit] = useState<"stretch" | "cover">("stretch");
  const [partColor, setPartColor] = useState(PINK);
  const [partMode, setPartMode] = useState<"tint" | "paint">("tint");
  const [busy, setBusy] = useState<string | null>(null);
  const [dirty, setDirty] = useState(false);
  useDirty("skins", dirty);
  const file = useRef<HTMLInputElement>(null);

  // opened from Weapon Studio's "Change look" (skins:<weapon id>)
  useEffect(() => {
    if (arg && weapons.data?.weapons.some((w) => w.id === arg)) setWeaponId(arg);
  }, [arg, weapons.data]);

  const weapon: SkinWeapon | undefined = weapons.data?.weapons.find((w) => w.id === weaponId);
  const models = weapon?.models.filter((m) => m.exists) ?? [];
  const model = models.find((m) => m.slot === slot) ?? models[0];
  const info = useModel(model?.path, current);
  const bundle = useQuery({ queryKey: ["skins", "bundle", model?.path, current], queryFn: ({ signal }) => skinBundle(model!.path, current, signal), enabled: !!model, staleTime: 60_000 });
  const textures = info.data?.textures ?? [];
  const tex: SkinTexture | undefined = textures[Math.min(picked, Math.max(0, textures.length - 1))];
  const parts = useMemo(() => (tex ? decodeParts(tex.islands, tex.width * tex.height) : undefined), [tex]);
  const edit = tex && model ? edits[key(model.path, tex.index)] : undefined;
  const look = edit?.look ?? plainLook();

  useEffect(() => setPicked(0), [model?.path]);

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

  const urls = useMemo(() => textures.map((t) => (model && edits[key(model.path, t.index)]?.png) || t.png), [textures, edits, model]);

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
        const mi = await qc.fetchQuery({ queryKey: ["skins", "model", m.path, current], queryFn: () => modelTextures(m.path, current), staleTime: 60_000 });
        for (const t of mi.textures) {
          if (m.path === model.path && t.index === tex.index) continue;
          // (the player's hands and sleeves keep their look: only the gun changes)
          if (HANDS.test(t.name) && !HANDS.test(tex.name)) continue;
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

  const edited = Object.keys(edits).length;
  const toFile = async (): Promise<SkinFile | null> => {
    const out: SkinFile = { id: skinId, name: name.trim(), weapon: weaponId, dither, models: [] };
    for (const m of weapon?.models ?? []) {
      if (!m.exists || !Object.keys(edits).some((k) => k.startsWith(`${m.path}#`))) continue;
      const mi = await qc.fetchQuery({ queryKey: ["skins", "model", m.path, current], queryFn: () => modelTextures(m.path, current), staleTime: 60_000 });
      const list = mi.textures.filter((t) => edits[key(m.path, t.index)]);
      if (!list.length) continue;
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
      out.models.push({ slot: m.slot, path: m.path, textures: tex });
    }
    return out.models.length ? out : null;
  };

  const save = async (andApply: boolean) => {
    if (!name.trim()) return toast(tx("nameIt"), true);
    setBusy(andApply ? "apply" : "save");
    try {
      const f = await toFile();
      if (!f) return toast(tx("nothingChanged"), true);
      const r = await saveSkin(f);
      if (r.error || !r.id) return toast(r.error ?? tx("couldntSave"), true);
      setSkinId(r.id);
      setDirty(false);
      if (andApply) {
        const a = await applySkin(r.id);
        if (a.error) return toast(a.error, true);
        toast(a.skipped?.length ? tx("appliedSome", { skipped: a.skipped.join("; ") }) : tx("applied", { name: f.name }));
      } else toast(r.reapplied ? tx("savedReapplied", { name: f.name }) : tx("saved", { name: f.name }));
      void qc.invalidateQueries({ queryKey: ["skins", "list"] });
    } catch (e) {
      toast(errorText(e, tx("couldntSave")), true);
    } finally {
      setBusy(null);
    }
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
    for (const m of f.models) for (const t of m.textures) next[key(m.path, t.index)] = { look: { ...plainLook(), picture: t.png }, png: t.png };
    setEdits(next);
    setDirty(false);
  };

  const fresh = async () => {
    if (dirty && !(await ask(tx("dropChanges"), { ok: tx("startOver") }))) return;
    setEdits({});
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
    } finally {
      setBusy(null);
    }
  };

  if (weapons.isPending) return <Loading text={tx("reading")} />;
  if (weapons.isError) return <LoadError text={errorText(weapons.error, tx("couldntRead"))} onRetry={() => weapons.refetch()} />;
  const stock = weapons.data.weapons.filter((w) => !w.custom);
  const custom = weapons.data.weapons.filter((w) => w.custom);
  const skins = saved.data?.skins ?? [];
  const label = (id: string) => weapons.data.weapons.find((w) => w.id === id)?.label ?? id.replace(/^custom:/, "");

  return (
    <div className="cs sks tl-page">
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
                  {s.thumb && <img src={s.thumb} alt="" />}
                  <span className="cs-item-name">
                    {s.name}
                    <span className="muted">{label(s.weapon)}</span>
                  </span>
                  {s.applied && <span className="cs-tag own">{tx("inGame")}</span>}
                </button>
                <span className="sks-saved-act">
                  {s.applied ? (
                    <BusyButton className="btn small" busy={busy === `revert:${s.id}`} disabled={!!busy} label={tx("revert")} busyLabel={tx("busy.reverting")} onClick={() => void act(`revert:${s.id}`, () => revertSkin({ id: s.id }), tx("reverted", { weapon: label(s.weapon) }))} />
                  ) : (
                    <BusyButton className="btn small" busy={busy === `apply:${s.id}`} disabled={!!busy} label={tx("apply")} busyLabel={tx("busy.applying")} onClick={() => void act(`apply:${s.id}`, () => applySkin(s.id), tx("applied", { name: s.name }))} />
                  )}
                  <button type="button" className="btn small" disabled={!!busy} onClick={() => void act(`share:${s.id}`, () => exportSkin(s.id), tx("sharedFile"))} title={tx("shareHelp")}>{tx("share")}</button>
                  <button type="button" className="btn small" disabled={!!busy} onClick={() => useNav.getState().go("tools", `community:publish:skin:${s.id}`)} title={tx("publishHelp")}>{tx("publish")}</button>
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
              <select value={weaponId} onChange={(e) => (setWeaponId(e.target.value), setSlot("v"))} aria-label={tx("weapon")}>
                <optgroup label={tx("stockWeapons")}>
                  {stock.map((w) => <option key={w.id} value={w.id}>{w.label}</option>)}
                </optgroup>
                {custom.length > 0 && (
                  <optgroup label={tx("customWeapons")}>
                    {custom.map((w) => <option key={w.id} value={w.id}>{w.label}</option>)}
                  </optgroup>
                )}
              </select>
            </label>
            <Segmented
              label={tx("model")}
              values={models.map((m) => m.slot).join(" ")}
              labels={models.map((m) => tx(`slot.${m.slot}`)).join("|")}
              current={model?.slot ?? "v"}
              onPick={(v) => setSlot(v as Slot)}
            />
          </div>
          {!model ? (
            <p className="muted">{tx("noModels")}</p>
          ) : (
            <>
              <div className="sks-view">
                {bundle.isError ? (
                  <LoadError text={errorText(bundle.error, tx("couldntOpenModel"))} onRetry={() => bundle.refetch()} />
                ) : !bundle.data || !info.data ? (
                  <p className="muted cs-preview-wait"><span className="spinner" aria-hidden="true" /> {tx("loading3d")}</p>
                ) : (
                  <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {tx("loading3d")}</p>}>
                    <PreviewBoundary reset={model.path}>
                      <ModelView item={{ folder: "", path: model.path }} bundle={bundle.data} skin={0} body={[]} anim={null} playing={false} wire={false} camera="skins" textureUrls={urls} />
                    </PreviewBoundary>
                  </Suspense>
                )}
              </div>
              <p className="muted small-note">{tx("previewNote", { file: model.path })}</p>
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
                <button type="button" className="btn sks-pink" onClick={() => setLook({ ...look, tint: { color: PINK, amount: 85 } })}>{tx("makePink")}</button>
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
                    <input type="color" value={look.tint?.color ?? PINK} onChange={(e) => setLook({ ...look, tint: { color: e.target.value, amount: look.tint?.amount ?? 70 } })} aria-label={tx("tintColor")} />
                  </label>
                  <label className="cs-ctl sks-slider">
                    <span>{tx("tintAmount")}</span>
                    <input type="range" min={0} max={100} value={look.tint?.amount ?? 0} onChange={(e) => setLook({ ...look, tint: { color: look.tint?.color ?? PINK, amount: Number(e.target.value) } })} />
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

              <div className="row sks-wide">
                <BusyButton className="btn" busy={busy === "all"} disabled={!!busy || isPlain(look)} label={tx("allModels")} busyLabel={tx("busy.all")} onClick={() => void allModels()} />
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
                    <BusyButton className="btn" busy={busy === "revert"} disabled={!!busy} label={tx("revertWeapon", { weapon: weapon.label })} busyLabel={tx("busy.reverting")} onClick={() => void act("revert", () => revertSkin({ weapon: weapon.id }), tx("reverted", { weapon: weapon.label }))} />
                  )}
                </div>
                <p className="muted small-note">{tx("changedCount", { count: edited })} {tx("clientOnly")}</p>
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
