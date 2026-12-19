// A person's Looks (career/persona.rs): their photo, their player model on each side, their voice.
// One button (LooksButton) on their page (Team's sheet, the Locker room's whois, Scouting's card)
// opens the dialog for anyone in the career, and for you (photo and model; your voice is your mic).
// - Mic spam: whether they play music or spam sound clips on the mic (Bots › Mic spammers): By personality,
//   Never, Music or Sound clips, on the night's people line (persona.rs set_micspam); never yours.
//
// - Photo: Change photo picks a PNG, JPG or WebP (checked here by its first bytes and size; the
//   app checks again and keeps a square PNG of 256 at most), cropped on a square (drag it, zoom),
//   or Use the default (their model's picture). Saved with a spinner and "Saving…".
// - Model: CT side / T side, Automatic or an installed model of that side (the stock ones, Skin
//   Studio's player skins, custom models in the game), with the model viewer's preview; a pick that
//   isn't installed any more says so (Automatic until it's back or changed).
// - Voice: only the voices of their sex and of the cast that speaks the language they chat in,
//   each with Play sample (VoicePick), or Automatic.
import { lazy, Suspense, useEffect, useRef, useState, type PointerEvent as RPointerEvent } from "react";
import { getJson, postJson, useActions } from "../../api";
import { useT } from "../../i18n";
import { BusyButton, useToast } from "../../ui";
import { Portrait } from "./models";
import { VoicePick } from "./more/VoicePick";
import { failed, type Career, type Fail, type View } from "./types";
import "./looks.css";

const ModelPreview = lazy(() => import("../tools/classes/ClassPreview"));

type Opt = { value: string; label: string; kind: "stock" | "custom" | "skin"; model: string; base?: string };
export type LooksView = {
  ok: true;
  who: string;
  photo: string;
  models: { ct: string; t: string };
  missing: { ct: boolean; t: boolean };
  options: { ct: Opt[]; t: Opt[] };
  voice: string;
  voices: { installed: boolean; lang?: string; langName?: string; sex?: string; voices: string[] } | null;
  /** mic spam: "never", "music", "sound", "" by personality (null: you) */
  micspam?: string | null;
  photoSide: number;
};
type Side = "ct" | "t";

/** the picked file at most (it's cut down to a square of 256 here before it goes anywhere) */
const FILE_MAX = 20 << 20;
const PIXELS_MAX = 8192;
const OUT = 256;

/** What a picked file is, by its first bytes (never its name): "png", "jpeg", "webp" or null */
export async function pictureKind(f: Blob): Promise<"png" | "jpeg" | "webp" | null> {
  const b = new Uint8Array(await f.slice(0, 12).arrayBuffer());
  if (b[0] === 0x89 && b[1] === 0x50 && b[2] === 0x4e && b[3] === 0x47) return "png";
  if (b[0] === 0xff && b[1] === 0xd8 && b[2] === 0xff) return "jpeg";
  const s = String.fromCharCode(...b);
  if (s.startsWith("RIFF") && s.slice(8, 12) === "WEBP") return "webp";
  return null;
}

/** The Looks button on a person's page */
export function LooksButton({ c, setView, who, className = "btn small" }: { c: Career; setView: (v: View) => void; who: string; className?: string }) {
  const { t } = useT("looks");
  const [open, setOpen] = useState(false);
  return (
    <>
      <button type="button" className={className} onClick={() => setOpen(true)} data-looks={who}>
        {t("button")}
      </button>
      {open && <LooksDialog c={c} setView={setView} who={who} onClose={() => setOpen(false)} />}
    </>
  );
}

export function LooksDialog({ c, setView, who, onClose }: { c: Career; setView: (v: View) => void; who: string; onClose: () => void }) {
  const { t } = useT("looks");
  const toast = useToast();
  const { run, busy } = useActions();
  const you = who === "you";
  const p = c.players.find((x) => x.id === who);
  const name = you ? t("you") : (p?.name ?? who);
  const [lv, setLv] = useState<LooksView | null>(null);
  const [error, setError] = useState("");
  const [side, setSide] = useState<Side>("ct");
  const close = useRef<HTMLButtonElement>(null);
  const base = `/api/career/${encodeURIComponent(c.id)}/looks`;
  useEffect(() => {
    let live = true;
    getJson<LooksView | Fail>(`${base}?who=${encodeURIComponent(who)}`)
      .then((r) => live && (failed(r) ? setError(r.error) : setLv(r)))
      .catch(() => live && setError(t("unreachable")));
    return () => {
      live = false;
    };
  }, [base, who]); // eslint-disable-line react-hooks/exhaustive-deps
  useEffect(() => {
    close.current?.focus();
    const esc = (e: KeyboardEvent) => e.key === "Escape" && onClose();
    window.addEventListener("keydown", esc);
    return () => window.removeEventListener("keydown", esc);
  }, [onClose]);
  const key = (what: string) => `career:looks:${c.id}:${who}:${what}`;
  const send = (what: string, body: Record<string, unknown>, done?: string) =>
    run(key(what), async () => {
      const r = await postJson<(View & { looks?: LooksView }) | Fail>(base, { who, ...body }).catch(() => ({ ok: false as const, error: t("unreachable") }));
      if (failed(r)) return toast(r.error, true);
      setView(r);
      if (r.looks) setLv(r.looks);
      if (done) toast(done);
    }, t("saving"));

  return (
    <>
      <div className="lk-scrim" onClick={onClose} />
      <div className="lk-dlg panel" role="dialog" aria-modal="true" aria-labelledby="lk-title" data-looks-dialog={who}>
        <button ref={close} type="button" className="btn lk-x" aria-label={t("close")} onClick={onClose}>✕</button>
        <h2 id="lk-title">{t("title", { name })}</h2>
        {error && <p className="lk-bad" role="alert">{error}</p>}
        {!lv && !error && (
          <p className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("opening")}</p>
        )}
        {lv && (
          <>
            <PhotoPart game={c.game} who={who} name={name} lv={lv} busy={busy(key("photo"))} onSave={(photo) => send("photo", { photo }, t("photo.saved"))} onClear={() => send("photo", { clearPhoto: true }, t("photo.cleared"))} />
            <section className="lk-part" data-looks-part="model">
              <h3>{t("model.title")}</h3>
              <p className="lk-note">{t(you ? "model.noteYou" : "model.note")}</p>
              <div className="lk-seg" role="tablist" aria-label={t("model.title")}>
                {(["ct", "t"] as const).map((s) => (
                  <button key={s} type="button" className="btn small" role="tab" aria-selected={side === s} onClick={() => setSide(s)}>
                    {t(`model.${s}`)}
                  </button>
                ))}
              </div>
              <ModelPart side={side} lv={lv} busy={busy(key(`model-${side}`))} onPick={(model) => send(`model-${side}`, { side, model })} />
            </section>
            <section className="lk-part" data-looks-part="voice">
              <h3>{t("voice.title")}</h3>
              {you ? (
                <p className="lk-note">{t("voice.you")}</p>
              ) : !lv.voices?.installed ? (
                <p className="lk-note">{t("voice.noPack")}</p>
              ) : (
                <>
                  <p className="lk-note">{t(lv.voices.sex === "f" ? "voice.noteF" : "voice.noteM", { lang: lv.voices.langName ?? "English" })}</p>
                  <VoicePick compact gender={lv.voices.sex ?? ""} age={p?.age ?? 20} value={lv.voice} fit={lv.voices.voices} busy={busy(key("voice"))} onPick={(voice) => send("voice", { voice })} />
                </>
              )}
            </section>
            {!you && (
              <section className="lk-part" data-looks-part="micspam">
                <h3>{t("micspam.title")}</h3>
                <p className="lk-note">{t("micspam.note")}</p>
                <label className="lk-micspam">
                  <select value={lv.micspam ?? ""} aria-label={t("micspam.title")} disabled={busy(key("micspam"))} onChange={(e) => send("micspam", { micspam: e.target.value })}>
                    <option value="">{t("micspam.auto")}</option>
                    <option value="never">{t("micspam.never")}</option>
                    <option value="music">{t("micspam.music")}</option>
                    <option value="sound">{t("micspam.sound")}</option>
                  </select>
                  {busy(key("micspam")) && (
                    <span className="muted small">
                      <span className="spinner" aria-hidden="true" />
                      {t("micspam.saving")}
                    </span>
                  )}
                </label>
              </section>
            )}
          </>
        )}
      </div>
    </>
  );
}

function PhotoPart({ game, who, name, lv, busy, onSave, onClear }: { game: string; who: string; name: string; lv: LooksView; busy: boolean; onSave: (dataUrl: string) => Promise<unknown>; onClear: () => void }) {
  const { t } = useT("looks");
  const toast = useToast();
  const file = useRef<HTMLInputElement>(null);
  const [img, setImg] = useState<{ el: HTMLImageElement; url: string } | null>(null);
  const [zoom, setZoom] = useState(1);
  const [at, setAt] = useState({ x: 0.5, y: 0.5 });
  const drag = useRef<{ x: number; y: number; at: { x: number; y: number } } | null>(null);
  const BOX = 220;
  useEffect(() => () => void (img && URL.revokeObjectURL(img.url)), [img]);
  const pick = async (f: File | undefined) => {
    if (!f) return;
    if (f.size > FILE_MAX) return toast(t("photo.tooBig"), true);
    if (!(await pictureKind(f))) return toast(t("photo.notPicture"), true);
    const url = URL.createObjectURL(f);
    const el = new Image();
    el.onload = () => {
      if (el.naturalWidth > PIXELS_MAX || el.naturalHeight > PIXELS_MAX) {
        URL.revokeObjectURL(url);
        return toast(t("photo.tooManyPixels"), true);
      }
      if (el.naturalWidth < 16 || el.naturalHeight < 16) {
        URL.revokeObjectURL(url);
        return toast(t("photo.tooSmall"), true);
      }
      setZoom(1);
      setAt({ x: 0.5, y: 0.5 });
      setImg({ el, url });
    };
    el.onerror = () => {
      URL.revokeObjectURL(url);
      toast(t("photo.unreadable"), true);
    };
    el.src = url;
  };
  // the square cut from the picture: its side in the picture's pixels and its top left
  const cut = () => {
    if (!img) return { s: 0, x: 0, y: 0 };
    const w = img.el.naturalWidth, h = img.el.naturalHeight;
    const s = Math.min(w, h) / zoom;
    return { s, x: (w - s) * at.x, y: (h - s) * at.y };
  };
  const down = (e: RPointerEvent<HTMLDivElement>) => {
    (e.target as HTMLElement).setPointerCapture?.(e.pointerId);
    drag.current = { x: e.clientX, y: e.clientY, at };
  };
  const move = (e: RPointerEvent<HTMLDivElement>) => {
    const d = drag.current;
    if (!d || !img) return;
    const k = cut();
    const w = img.el.naturalWidth, h = img.el.naturalHeight;
    const px = k.s / BOX;
    const nx = w > k.s ? d.at.x - ((e.clientX - d.x) * px) / (w - k.s) : 0.5;
    const ny = h > k.s ? d.at.y - ((e.clientY - d.y) * px) / (h - k.s) : 0.5;
    setAt({ x: Math.max(0, Math.min(1, nx)), y: Math.max(0, Math.min(1, ny)) });
  };
  const save = () => {
    if (!img) return;
    const k = cut();
    const cv = document.createElement("canvas");
    cv.width = cv.height = OUT;
    const g = cv.getContext("2d");
    if (!g) return toast(t("photo.unreadable"), true);
    g.imageSmoothingQuality = "high";
    g.drawImage(img.el, k.x, k.y, k.s, k.s, 0, 0, OUT, OUT);
    // (the crop stays, its button saying Saving…, until the photo is in)
    void onSave(cv.toDataURL("image/png")).then(() => setImg(null));
  };
  const k = cut();
  const scale = img ? BOX / k.s : 1;
  return (
    <section className="lk-part" data-looks-part="photo">
      <h3>{t("photo.title")}</h3>
      {!img ? (
        <div className="lk-photo">
          <Portrait id={who === "you" ? "you" : who} name={name} game={game} size={112} />
          <div className="lk-photo-acts">
            <p className="lk-note">{t(lv.photo ? "photo.noteOwn" : "photo.note")}</p>
            <div className="row">
              <button type="button" className="btn" disabled={busy} onClick={() => file.current?.click()} data-looks="photo-change">
                {t("photo.change")}
              </button>
              {lv.photo && <BusyButton className="btn" busy={busy} label={t("photo.default")} busyLabel={t("saving")} onClick={onClear} />}
              {busy && !lv.photo && <span className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("saving")}</span>}
            </div>
          </div>
          <input ref={file} type="file" accept="image/png,image/jpeg,image/webp" hidden onChange={(e) => (void pick(e.target.files?.[0]), (e.target.value = ""))} data-looks="photo-file" />
        </div>
      ) : (
        <div className="lk-crop">
          <div className="lk-crop-box" style={{ width: BOX, height: BOX }} onPointerDown={down} onPointerMove={move} onPointerUp={() => (drag.current = null)} onPointerCancel={() => (drag.current = null)} role="img" aria-label={t("photo.cropLabel")} data-looks="crop">
            <img src={img.url} alt="" draggable={false} style={{ width: img.el.naturalWidth * scale, height: img.el.naturalHeight * scale, transform: `translate(${-k.x * scale}px, ${-k.y * scale}px)` }} />
          </div>
          <div className="lk-crop-acts">
            <p className="lk-note">{t("photo.cropNote")}</p>
            <label className="lk-zoom">
              <span>{t("photo.zoom")}</span>
              <input type="range" min={1} max={4} step={0.05} value={zoom} onChange={(e) => setZoom(Number(e.target.value))} />
            </label>
            <div className="row">
              <BusyButton className="btn primary" busy={busy} label={t("photo.save")} busyLabel={t("saving")} onClick={save} />
              <button type="button" className="btn" disabled={busy} onClick={() => setImg(null)}>{t("photo.cancel")}</button>
            </div>
          </div>
        </div>
      )}
    </section>
  );
}

function ModelPart({ side, lv, busy, onPick }: { side: Side; lv: LooksView; busy: boolean; onPick: (v: string) => void }) {
  const { t } = useT("looks");
  const pick = lv.models[side];
  const opts = lv.options[side];
  const cur = opts.find((o) => o.value === pick);
  const groups: [Opt["kind"], string][] = [["stock", t("model.stock")], ["skin", t("model.skins")], ["custom", t("model.custom")]];
  return (
    <div className="lk-model" data-side={side}>
      <div className="lk-model-pick">
        <label className="lk-fld">
          <span>{t(`model.${side}Label`)}</span>
          <select value={cur ? pick : ""} disabled={busy} onChange={(e) => onPick(e.target.value || "auto")} data-looks={`model-${side}`}>
            <option value="">{t("model.auto")}</option>
            {groups.map(([k, label]) => {
              const list = opts.filter((o) => o.kind === k);
              return list.length ? (
                <optgroup key={k} label={label}>
                  {list.map((o) => (
                    <option key={o.value} value={o.value}>{o.label}</option>
                  ))}
                </optgroup>
              ) : null;
            })}
          </select>
        </label>
        {busy && <p className="muted" role="status"><span className="spinner" aria-hidden="true" /> {t("saving")}</p>}
        {lv.missing[side] && <p className="lk-warn" role="status">{t("model.missing", { pick: pick.replace(/^(custom|skin):/, "") })}</p>}
        {!cur && !lv.missing[side] && <p className="lk-note">{t("model.autoNote")}</p>}
        {cur?.kind === "skin" && <p className="lk-note">{t("model.skinNote", { base: cur.base ?? "" })}</p>}
        {cur?.kind === "custom" && <p className="lk-note">{t("model.customNote")}</p>}
      </div>
      <div className="lk-preview" aria-label={t("model.preview")}>
        {cur ? (
          <Suspense fallback={<p className="muted"><span className="spinner" aria-hidden="true" /> {t("model.opening")}</p>}>
            <ModelPreview key={cur.model} path={`models/player/${cur.model}/${cur.model}.mdl`} />
          </Suspense>
        ) : (
          <p className="muted lk-preview-none">{t("model.previewAuto")}</p>
        )}
      </div>
    </div>
  );
}
