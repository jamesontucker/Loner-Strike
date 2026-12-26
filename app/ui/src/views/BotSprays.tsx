import { useEffect, useRef, useState } from "react";
import { serverText, tr } from "../i18n";
import { getJson, postJson } from "../api";
import { BusyButton, useConfirm } from "../ui";

type Spray = { file: string; name: string; sample: boolean; on: boolean; preview?: string | null };
type SprayList = { items: Spray[]; max?: number; maxOwn?: number; side?: number; error?: string };

/** The biggest picture file the page sends (the app makes it a small sprite). */
const MAX_FILE = 10 << 20;

function readDataUrl(f: File): Promise<string> {
  return new Promise((ok, fail) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result));
    r.onerror = () => fail(r.error);
    r.readAsDataURL(f);
  });
}

/** Bots > Habits: the pictures bots spray on walls (botsprays.rs). Each becomes a flat sprite the
 *  server sends players like any other file; a change takes effect on the next map. */
export function BotSprays() {
  const [d, setD] = useState<SprayList | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const [msg, setMsg] = useState<{ text: string; err: boolean } | null>(null);
  const input = useRef<HTMLInputElement>(null);
  const ask = useConfirm();
  const load = () => getJson<SprayList>("/api/botsprays").then(setD).catch(() => setD({ items: [], error: tr("bots:sprays.loadFailed") }));
  useEffect(() => {
    load();
  }, []);
  if (!d) return null;
  const items = d.items ?? [];
  const max = d.max ?? 12;
  const on = items.filter((s) => s.on).length;

  const act = async (key: string, run: () => Promise<{ ok?: boolean; error?: string; on?: boolean }>, done?: string) => {
    setBusy(key);
    setMsg(null);
    const r = await run().catch(() => ({ error: tr("bots:sprays.saveFailed") }) as { error: string });
    setBusy(null);
    if (r.error) setMsg({ text: serverText(r), err: true });
    else if (done) setMsg({ text: done, err: false });
    await load();
  };

  const add = async (files: FileList | null) => {
    if (!files?.length) return;
    setBusy("add");
    setMsg(null);
    let added = 0;
    let full = false;
    for (const f of Array.from(files)) {
      if (f.size > MAX_FILE) {
        setMsg({ text: tr("bots:sprays.tooBig", { name: f.name }), err: true });
        continue;
      }
      const image = await readDataUrl(f).catch(() => "");
      const name = f.name.replace(/\.[^.]+$/, "").slice(0, 32);
      const r = await postJson<{ ok?: boolean; error?: string; on?: boolean }>("/api/botsprays/add", { name, image }).catch(() => ({ error: tr("bots:sprays.saveFailed") }) as { error: string; on?: boolean });
      if (r.error) {
        setMsg({ text: `${f.name}: ${serverText(r)}`, err: true });
        break;
      }
      added++;
      if (r.on === false) full = true;
    }
    setBusy(null);
    if (input.current) input.current.value = "";
    if (added) setMsg({ text: full ? tr("bots:sprays.addedOff", { count: added, max }) : tr("bots:sprays.added", { count: added }), err: false });
    await load();
  };

  return (
    <div className="bot-sprays">
      <h4>{tr("bots:sprays.title")}</h4>
      <p className="muted small-note">{tr("bots:sprays.note", { max })}</p>
      {d.error && <p className="err-text small-note">{serverText(d)}</p>}
      <ul className="bot-spray-grid">
        {items.map((s) => (
          <li key={s.file} className={`bot-spray${s.on ? "" : " off"}`}>
            {s.preview ? <img src={s.preview} alt="" width={64} height={64} /> : <span className="bot-spray-none" aria-hidden="true" />}
            <span className="bot-spray-name" title={s.name}>{s.sample ? serverText({ m: s.name, m_key: "botsprays.logo" }, "m") : s.name}</span>
            <span className="muted small-note">{s.sample ? tr("bots:sprays.sample") : tr("bots:sprays.yours")}</span>
            <div className="bot-spray-actions">
              <BusyButton
                className="btn small"
                busy={busy === `set:${s.file}`}
                disabled={busy !== null || (!s.on && on >= max)}
                title={!s.on && on >= max ? tr("bots:sprays.full", { max }) : undefined}
                label={s.on ? tr("bots:sprays.turnOff") : tr("bots:sprays.turnOn")}
                busyLabel={tr("bots:sprays.saving")}
                onClick={() => act(`set:${s.file}`, () => postJson("/api/botsprays/set", { file: s.file, on: !s.on }))}
              />
              {!s.sample && (
                <BusyButton
                  className="btn small danger"
                  busy={busy === `rm:${s.file}`}
                  disabled={busy !== null}
                  label={tr("bots:sprays.remove")}
                  busyLabel={tr("bots:sprays.removing")}
                  onClick={async () => {
                    // (the converted picture is gone for good: it has to be added again)
                    if (await ask(tr("bots:sprays.removeAsk", { name: s.name }), { ok: tr("bots:sprays.remove"), danger: true })) act(`rm:${s.file}`, () => postJson("/api/botsprays/remove", { file: s.file }));
                  }}
                />
              )}
            </div>
          </li>
        ))}
      </ul>
      <div className="row">
        <input ref={input} type="file" accept="image/png,image/jpeg,image/bmp,image/webp,image/gif,.tga" multiple hidden onChange={(e) => add(e.target.files)} aria-label={tr("bots:sprays.add")} />
        <BusyButton className="btn" busy={busy === "add"} disabled={busy !== null} label={tr("bots:sprays.add")} busyLabel={tr("bots:sprays.adding")} onClick={() => input.current?.click()} />
        <span className="muted small-note">{tr("bots:sprays.inUse", { count: on, max })}</span>
      </div>
      {msg && <p className={`small-note ${msg.err ? "err-text" : "muted"}`} role="status">{msg.text}</p>}
    </div>
  );
}
