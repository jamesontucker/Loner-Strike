// The share dialog: a preview of the card first (made by the app, privacy-filtered), then the
// player's choice: save it, copy it, the system's share sheet, post it to their Discord channel
// (asked first), or open X / Reddit / Bluesky with the caption filled in (the picture copied to
// paste in, since those links can't carry one). Nothing is posted without a click.
import { useEffect, useMemo, useRef, useState } from "react";
import { serverText, tr } from "../i18n";
import { BusyButton, Segmented, Sheet, Switch, useAskText, useConfirm, useToast } from "../ui";
import { cardsInfo, copyCard, openLink, postLink, postToDiscord, renderCard, saveCard, setDiscordHook, shareSheet, type Card, type CardSize, type CardsInfo, type Rendered, type Site } from "./cards";
import "./share.css";

const S = (k: string, v?: Record<string, string | number>) => tr(`share:${k}`, v);
const NAME_KEY = "ls-share-show-name";

function savedShowName() {
  try {
    return localStorage.getItem(NAME_KEY) !== "0";
  } catch {
    return true;
  }
}

/** Sizes a template offers (a tall whole-page picture only for page captures). */
export function sizesFor(c: Card): CardSize[] {
  if (c.template === "clan_site" || c.template === "screenshot") return ["wide", "square", "discord", "tall"];
  if (c.template === "story") return ["story", "square", "wide"];
  return ["wide", "square", "discord", "story"];
}

type Busy = "" | "save" | "copy" | "sheet" | "discord" | "hook" | Site;

export function ShareDialog({ make, onClose, title }: { make: () => Card | Promise<Card>; onClose: () => void; title?: string }) {
  const toast = useToast();
  const ask = useConfirm();
  const askText = useAskText();
  const [base, setBase] = useState<Card | null>(null);
  const [info, setInfo] = useState<CardsInfo | null>(null);
  const [size, setSize] = useState<CardSize>("wide");
  const [caption, setCaption] = useState("");
  const [showName, setShowName] = useState(savedShowName);
  const [shown, setShown] = useState<Rendered | null>(null);
  const [rendering, setRendering] = useState(true);
  const [error, setError] = useState("");
  const [busy, setBusy] = useState<Busy>("");
  const [hookOpen, setHookOpen] = useState(false);
  const [hook, setHook] = useState("");
  const [hookError, setHookError] = useState("");
  const seq = useRef(0);

  // the card from the page, and what the app says about sharing
  useEffect(() => {
    let live = true;
    Promise.resolve()
      .then(make)
      .then((c) => {
        if (!live) return;
        setBase(c);
        setSize(c.size ?? sizesFor(c)[0]);
        setCaption(c.caption ?? "");
      })
      .catch((e) => live && setError(S("failed", { reason: String(e?.message ?? e) })));
    cardsInfo().then((i) => live && setInfo(i)).catch(() => live && setInfo({ templates: [], name: null, discord: false, share_sheet: false }));
    return () => {
      live = false;
    };
    // (make is read once, when the dialog opens)
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, []);

  const current: Card | null = useMemo(() => (base ? { ...base, size, caption, show_name: showName } : null), [base, size, caption, showName]);

  // the preview, again after each change (the caption a moment after typing stops)
  useEffect(() => {
    if (!current) return;
    const n = ++seq.current;
    setRendering(true);
    const t = setTimeout(() => {
      renderCard(current)
        .then((r) => {
          if (n !== seq.current) return;
          if (r.error || !r.png) setError(S("failed", { reason: r.error ? serverText(r) : "?" }));
          else {
            setError("");
            setShown(r);
          }
        })
        .catch((e) => n === seq.current && setError(S("failed", { reason: String(e?.message ?? e) })))
        .finally(() => n === seq.current && setRendering(false));
    }, shown ? 300 : 0);
    return () => clearTimeout(t);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [current]);

  const nameSwitch = (on: boolean) => {
    setShowName(on);
    try {
      localStorage.setItem(NAME_KEY, on ? "1" : "0");
    } catch {
      /* not remembered */
    }
  };

  const run = async (what: Busy, f: () => Promise<void>) => {
    if (busy || !current) return;
    setBusy(what);
    try {
      await f();
    } catch (e) {
      toast(String((e as Error)?.message ?? e), true);
    } finally {
      setBusy("");
    }
  };

  /** The picture downloaded by the page itself (the browser dev server has no save dialog). */
  const download = () => {
    if (!shown) return;
    const a = document.createElement("a");
    a.href = `data:image/png;base64,${shown.png}`;
    a.download = shown.file;
    a.click();
    toast(S("downloaded", { file: shown.file }));
  };

  const save = () =>
    run("save", async () => {
      const r = await saveCard(current!);
      if (r.cancelled) return;
      // (the browser dev server has no save dialog: share.saveNeedsWindow)
      if (r.error && (r as { error_key?: string }).error_key === "share.saveNeedsWindow") return download();
      if (r.error) throw new Error(serverText(r));
      toast(r.message ? serverText(r, "message") : "");
    });

  const copy = async (quiet = false) => {
    const r = await copyCard(current!);
    if (r.error) {
      if (!quiet) toast(serverText(r), true);
      return false;
    }
    if (!quiet) toast(r.message ? serverText(r, "message") : S("copied"));
    return true;
  };

  const sheet = (e: React.MouseEvent) => {
    const b = (e.currentTarget as HTMLElement).getBoundingClientRect();
    return run("sheet", async () => {
      const r = await shareSheet(current!, b.left + b.width / 2, b.top);
      if (r.error) throw new Error(serverText(r));
    });
  };

  const discord = async () => {
    if (busy || !current) return;
    // asked first (with the message to go with it); only a yes posts
    const message = await askText(S("discordAsk"), { label: S("discordMessage"), value: caption, max: 1900 }, { ok: S("discordOk") });
    if (message === null) return;
    await run("discord", async () => {
      const r = await postToDiscord(current, message);
      if (r.error) throw new Error(serverText(r));
      toast(r.message ? serverText(r, "message") : S("posted"));
    });
  };

  const saveHook = (url: string) =>
    run("hook", async () => {
      setHookError("");
      const r = await setDiscordHook(url);
      if (r.error) {
        setHookError(serverText(r));
        return;
      }
      setInfo((i) => (i ? { ...i, discord: !!r.discord } : i));
      setHookOpen(false);
      setHook("");
      toast(r.message ? serverText(r, "message") : "");
    });

  const removeHook = async () => {
    if (!(await ask(S("discordRemove") + "?", { ok: S("discordRemove"), danger: true }))) return;
    await saveHook("");
    toast(S("discordRemoved"));
  };

  const link = (site: Site) =>
    run(site, async () => {
      const ok = await copy(true);
      toast(ok ? S("linkCopied") : S("linkNotCopied"), !ok);
      await openLink(postLink(site, caption));
    });

  const sizes = base ? sizesFor(base) : [];
  const disabled = !shown || !!busy || rendering;
  return (
    <Sheet label={title ?? S("title")} onClose={busy ? undefined : onClose} className="sheet wide share-sheet">
      <div className="sheet-body share-dialog">
        <h2>{title ?? S("title")}</h2>
        <div className="share-layout">
          <div className="share-preview-col">
            <div className={`share-preview size-${size}`} aria-busy={rendering}>
              {shown ? <img src={`data:image/png;base64,${shown.png}`} alt={S("preview")} width={shown.width} height={shown.height} /> : null}
              {rendering && (
                <div className="share-making" role="status">
                  <span className="spinner" aria-hidden="true" />
                  {S("making")}
                </div>
              )}
            </div>
            {error && <p className="err-text">{error}</p>}
            <p className="muted small-note share-privacy">
              {S("privacy")}
              {base?.captured ? <> <b className="share-captured">{S("captured")}</b></> : shown?.hidden ? <> {tr("share:hidden", { count: shown.hidden })}</> : null}
            </p>
          </div>
          <div className="share-controls">
            {sizes.length > 1 && (
              <div className="field">
                <span>{S("size.label")}</span>
                <Segmented options={sizes.map((z) => [z, S(`size.${z}`)] as const)} current={size} onPick={(v) => setSize(v as CardSize)} label={S("size.label")} />
                <small className="muted">{S(`sizeHint.${size}`)}</small>
              </div>
            )}
            <label className="field">
              <span>{S("caption")}</span>
              <textarea className="share-caption" rows={2} maxLength={280} value={caption} placeholder={S("captionPlaceholder")} onChange={(e) => setCaption(e.target.value)} />
            </label>
            <div className="setting share-name">
              <span className="name">{info?.name ? S("showName", { name: info.name }) : S("showNameNoName")}</span>
              <Switch on={showName} onChange={nameSwitch} label={info?.name ? S("showName", { name: info.name }) : S("showNameNoName")} />
            </div>
            <div className="share-actions">
              <BusyButton className="btn primary" busy={busy === "save"} label={S("save")} busyLabel={S("saving")} disabled={disabled && busy !== "save"} onClick={save} />
              <BusyButton className="btn" busy={busy === "copy"} label={S("copy")} busyLabel={S("copying")} disabled={disabled && busy !== "copy"} onClick={() => run("copy", async () => void (await copy()))} />
              {info?.share_sheet && (
                <button type="button" className="btn" disabled={disabled} onClick={sheet}>
                  {busy === "sheet" ? <><span className="spinner" aria-hidden="true" />{S("sheetOpening")}</> : S("sheet")}
                </button>
              )}
            </div>
            <div className="share-discord">
              {info?.discord && !hookOpen ? (
                <div className="row">
                  <BusyButton className="btn discord" busy={busy === "discord"} label={S("discord")} busyLabel={S("posting")} disabled={disabled && busy !== "discord"} onClick={discord} />
                  <button type="button" className="link small-note" onClick={() => setHookOpen(true)}>{S("discordChange")}</button>
                </div>
              ) : !hookOpen ? (
                <button type="button" className="btn discord" disabled={disabled} onClick={() => setHookOpen(true)}>{S("discord")}</button>
              ) : (
                <form className="share-hook" onSubmit={(e) => { e.preventDefault(); saveHook(hook); }}>
                  <label className="field">
                    <span>{S("discordSetup")}</span>
                    <input type="url" value={hook} placeholder={S("discordPlaceholder")} onChange={(e) => setHook(e.target.value)} autoComplete="off" spellCheck={false} />
                  </label>
                  <p className="muted small-note">{S("discordSetupHint")}</p>
                  {hookError && <p className="err-text">{hookError}</p>}
                  <div className="row">
                    <BusyButton type="submit" className="btn primary" busy={busy === "hook"} label={S("discordSave")} busyLabel={S("discordSaving")} disabled={!hook.trim() || (!!busy && busy !== "hook")} />
                    <button type="button" className="btn" onClick={() => { setHookOpen(false); setHookError(""); }}>{S("close")}</button>
                    {info?.discord && <button type="button" className="link danger" onClick={removeHook}>{S("discordRemove")}</button>}
                  </div>
                </form>
              )}
            </div>
            <div className="share-links">
              <span className="share-links-label">{S("postOn")}</span>
              {(["x", "reddit", "bluesky"] as Site[]).map((site) => (
                <BusyButton key={site} className={`btn small site-${site}`} busy={busy === site} label={S(site)} busyLabel={S("copying")} disabled={disabled && busy !== site} onClick={() => link(site)} />
              ))}
              <p className="muted small-note">{S("linkNote")}</p>
            </div>
            <div className="row share-close">
              <button type="button" className="btn" onClick={onClose} disabled={!!busy}>{S("close")}</button>
            </div>
          </div>
        </div>
      </div>
    </Sheet>
  );
}
