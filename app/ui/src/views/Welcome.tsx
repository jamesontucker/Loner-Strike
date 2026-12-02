import { useEffect, useMemo, useRef, useState } from "react";
import { getJson, isAbort, postJson, useActions } from "../api";
import { useDirty, useNav } from "../store";
import { BusyButton, Info, LoadError, SectionHead, Skeleton, useToast } from "../ui";
import { ShareList } from "./ShareList";
import { serverText, tr } from "../i18n";

type Data = { style: "builtin" | "custom" | "url"; note: string; html: string | null; url: string | null; max: number; error?: string };

const STYLES = () => [
  { id: "builtin", name: tr("misc:welcome.styles.builtin"), blurb: tr("misc:welcome.styles.builtinBlurb") },
  { id: "custom", name: tr("misc:welcome.styles.custom"), blurb: tr("misc:welcome.styles.customBlurb") },
  { id: "url", name: tr("misc:welcome.styles.url"), blurb: tr("misc:welcome.styles.urlBlurb") },
] as const;

const PLACEHOLDERS = (): [string, string][] => [
  ["{server}", tr("misc:welcome.fields.server")],
  ["{player}", tr("misc:welcome.fields.player")],
  ["{map}", tr("misc:welcome.fields.map")],
  ["{mode}", tr("misc:welcome.fields.mode")],
  ["{players}", tr("misc:welcome.fields.players")],
];

const STARTER = `<html><head><style>
body{background:#3e4637;color:#dedfd6;font:15px Verdana,sans-serif;padding:20px}
h1{color:#c4b550;margin:0 0 6px}
</style></head><body>
<h1>{server}</h1>
<p>Welcome, {player}. Now playing {mode} on {map}.</p>
<ul>
<li>No cheating, no spawn camping</li>
<li>Say <b>rtv</b> to vote for a new map</li>
</ul>
</body></html>`;

const SAMPLE = (): Record<string, string> => ({ "{server}": tr("misc:welcome.sampleServer"), "{player}": "Loner", "{map}": "de_dust2", "{mode}": "Classic", "{players}": "9" });

/** The page players see when they join (the game's MOTD window), for the game or server being managed. */
export function Welcome({ target }: { target: string }) {
  const toast = useToast();
  const server = useNav((s) => s.server);
  const [d, setD] = useState<Data | null>(null);
  const [error, setError] = useState("");
  const code = useRef<HTMLTextAreaElement>(null);
  const [style, setStyle] = useState<Data["style"]>("builtin");
  const [note, setNote] = useState("");
  const [html, setHtml] = useState("");
  const [url, setUrl] = useState("");
  const { run, busy } = useActions();
  // bumped when this page starts using a shared welcome page: load it again
  const [version, setVersion] = useState(0);

  useEffect(() => {
    setD(null);
    setError("");
    getJson<Data>("/api/welcome")
      .then((r) => {
        if (r.error) return setError(r.error);
        setD(r);
        setStyle(r.style);
        setNote(r.note);
        setHtml(r.html ?? "");
        setUrl(r.url ?? "");
      })
      .catch((e) => !isAbort(e) && setError(tr("misc:welcome.unreachable")));
  }, [target, version]);

  const preview = useMemo(() => Object.entries(SAMPLE()).reduce((h, [k, v]) => h.split(k).join(v), html), [html]);
  const dirty = !!d && (style !== d.style || note !== d.note || html !== (d.html ?? "") || url !== (d.url ?? ""));
  // a server's tab bar asks before leaving with unsaved edits
  useDirty("welcome", dirty);
  if (error)
    return (
      <div className="stack">
        <SectionHead docs="welcome-page" title={tr("misc:welcome.title")} />
        <LoadError text={error} onRetry={() => setVersion((v) => v + 1)} />
      </div>
    );
  if (!d)
    return (
      <div className="stack">
        <SectionHead docs="welcome-page" title={tr("misc:welcome.title")} />
        <Skeleton />
      </div>
    );
  // the app counts bytes (an accented letter or emoji is more than one), so count the same
  const size = new TextEncoder().encode(html).length;
  const tooLong = size > d.max;

  /** Puts a fill-in where the cursor is (or over the selection), and keeps typing from there. */
  const insert = (k: string) => {
    const el = code.current;
    const start = el?.selectionStart ?? html.length;
    const end = el?.selectionEnd ?? html.length;
    setHtml(html.slice(0, start) + k + html.slice(end));
    requestAnimationFrame(() => {
      el?.focus();
      el?.setSelectionRange(start + k.length, start + k.length);
    });
  };

  const save = () => run(`welcome:${target}:save`, async () => {
    const r = await postJson<{ ok?: boolean; error?: string }>("/api/welcome", { style, note, html, url }).catch(() => ({ error: tr("misc:welcome.unreachable") }));
    if (r.error) return toast(serverText(r), true);
    setD({ ...d, style, note, html: html || null, url: url || null });
    toast(tr("misc:welcome.saved"));
  }, tr("misc:welcome.saving"));

  return (
    <div className="stack">
      <SectionHead
        docs="welcome-page"
        title={tr("misc:welcome.title")}
        note={
          <>
            {tr(server ? "misc:welcome.noteServer" : "misc:welcome.note")}
          </>
        }
      />
      <ShareList list="welcome" onShared={() => setVersion((v) => v + 1)} />
      <div className="methods" role="radiogroup" aria-label={tr("misc:welcome.title")}>
        {STYLES().map((s) => (
          <button key={s.id} className="method" role="radio" aria-checked={style === s.id} onClick={() => setStyle(s.id)}>
            <span className="method-name">{tr(`misc:welcome.style.${s.id}.name`)}</span>
            <span className="method-blurb">{tr(`misc:welcome.style.${s.id}.blurb`)}</span>
          </button>
        ))}
      </div>

      {style === "builtin" && (
        <div className="panel">
          <label className="field">
            <span>{tr("misc:welcome.message")}</span>
            <textarea className="invite short" maxLength={300} placeholder={tr("misc:welcome.messagePlaceholder")} value={note} onChange={(e) => setNote(e.target.value)} />
            <small>{tr("misc:welcome.messageNote", { count: 300 - note.length })}</small>
          </label>
        </div>
      )}

      {style === "custom" && (
        <div className="welcome-edit">
          <div className="panel">
            <div className="row between">
              <h3>{tr("misc:welcome.page")}<Info text={tr("misc:welcome.pageInfo")} /></h3>
              {!html && <button className="btn small" onClick={() => setHtml(STARTER)}>{tr("misc:welcome.example")}</button>}
            </div>
            <textarea ref={code} className="invite code" spellCheck={false} aria-label={tr("misc:welcome.pageHtml")} value={html} onChange={(e) => setHtml(e.target.value)} placeholder="<h1>{server}</h1>" />
            <p className={tooLong ? "err-text" : "muted"}>
              {tooLong ? tr("misc:welcome.sizeTooLong", { size, max: d.max }) : tr("misc:welcome.size", { size, max: d.max })}
            </p>
            <div className="chips">
              {PLACEHOLDERS().map(([k, label]) => (
                <button key={k} className="chip" title={tr("misc:welcome.fillsIn", { what: tr(`misc:welcome.placeholder.${k.slice(1, -1)}`) })} onClick={() => insert(k)}>{k}</button>
              ))}
            </div>
          </div>
          <div className="panel">
            <h3>{tr("misc:welcome.previewTitle")}</h3>
            <iframe className="motd-preview" title={tr("misc:welcome.preview")} sandbox="" srcDoc={preview} />
            <p className="muted">{tr("misc:welcome.previewNote")}</p>
          </div>
        </div>
      )}

      {style === "url" && (
        <div className="panel">
          <label className="field">
            <span>{tr("misc:welcome.address")}</span>
            <input className="search" type="url" placeholder="https://example.com/welcome" value={url} onChange={(e) => setUrl(e.target.value)} spellCheck={false} />
            <small>{tr("misc:welcome.addressNote")}</small>
          </label>
        </div>
      )}

      <div className="row">
        <BusyButton className="btn primary" busy={busy(`welcome:${target}:save`)} disabled={style === "custom" && tooLong} label={tr("misc:welcome.save")} busyLabel={tr("misc:welcome.savingShort")} onClick={save} />
        {dirty && <span className="muted">{tr("misc:welcome.notSaved")}</span>}
      </div>
    </div>
  );
}
