// "Send my classes to…": your own classes (with their player models, sounds and sprites, and the
// custom weapons they name) go to servers of yours, as one marked block in each server's classes.ini;
// the server's own classes are never touched (tools/classsend.rs).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { BusyButton, Sheet, useConfirm, useToast } from "../../../ui";
import { modesDone, modesOff, SendModes } from "../common/SendModes";
import { errorText } from "../common/api";
import { classServers, sendClasses, type SendResult } from "./classesApi";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export function SendClasses({ own, start, onClose }: { own: string[]; start?: string; onClose: () => void }) {
  const toast = useToast();
  const ask = useConfirm();
  const [modes, setModes] = useState(true);
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["tools", "classes", "servers"], queryFn: ({ signal }) => classServers(signal) });
  const servers = q.data?.servers ?? [];
  const [picked, setPicked] = useState<string[]>([]);
  const [names, setNames] = useState<string[]>(start && own.includes(start) ? [start] : []);
  const [busy, setBusy] = useState<string | null>(null);
  const [summary, setSummary] = useState<SendResult | null>(null);
  const toggle = (list: string[], v: string) => (list.includes(v) ? list.filter((x) => x !== v) : [...list, v]);
  const run = async (label: string, ids: string[], add: string[], remove: string[], withModes = false) => {
    setBusy(label);
    try {
      const r = await sendClasses(ids, add, remove, withModes);
      if (r.error) return toast(serverText(r), true);
      setSummary(r);
      toast(r.message ? serverText(r, "message") : tx("send.sent"), !r.ok);
      await qc.invalidateQueries({ queryKey: ["tools", "classes", "servers"] });
    } finally {
      setBusy(null);
    }
  };
  const takeOff = async (s: (typeof servers)[number], name: string) => {
    const off = modesOff(s.modes, name);
    if (off && !(await ask(off, { ok: tx("remove"), danger: true }))) return;
    await run(`rm:${s.id}:${name}`, [s.id], [], [name]);
  };
  return (
    <Sheet className="sheet wide cs-send" label={tx("send.title")} onClose={busy ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{tx("send.title")}</h2>
        <p className="muted">{tx("send.intro")}</p>
        {q.isPending ? (
          <p className="muted">
            <span className="spinner" aria-hidden="true" /> {tx("send.looking")}
          </p>
        ) : q.isError ? (
          <p className="cs-error">{errorText(q.error, tx("send.couldntLook"))}</p>
        ) : q.data?.error ? (
          <p className="cs-error">{serverText(q.data)}</p>
        ) : servers.length === 0 ? (
          <p className="muted">{tx("send.noServers")}</p>
        ) : (
          <div className="cs-send-grid">
            <fieldset>
              <legend>{tx("send.servers")}</legend>
              {servers.map((s) => (
                <label key={s.id} className="tl-check">
                  <input type="checkbox" checked={picked.includes(s.id)} onChange={() => setPicked(toggle(picked, s.id))} /> {s.name}
                  {s.remote && <span className="muted"> {tx("send.uploaded")}</span>}
                </label>
              ))}
            </fieldset>
            <fieldset>
              <legend>{tx("classes")}</legend>
              {own.map((n) => (
                <label key={n} className="tl-check">
                  <input type="checkbox" checked={names.includes(n)} onChange={() => setNames(toggle(names, n))} /> {n}
                </label>
              ))}
            </fieldset>
          </div>
        )}
        {servers.length > 0 && <SendModes servers={servers.filter((s) => picked.includes(s.id))} names={names} on={modes} onChange={setModes} />}
        <div className="row">
          <BusyButton className="btn primary" busy={busy === "send"} disabled={!!busy || !picked.length || !names.length} label={tx("send.send")} busyLabel={tx("send.sending", { count: picked.length })} onClick={() => void run("send", picked, names, [], modes)} />
          <button type="button" className="btn" disabled={!!busy} onClick={onClose}>
            {tx("close")}
          </button>
        </div>
        {summary && (
          <ul className="cs-send-summary" aria-label={tx("send.whatWasSent")}>
            {summary.results.map((r) => (
              <li key={r.id} className={r.ok ? "" : "cs-error"}>
                <strong>{r.name ?? r.id}</strong>:{" "}
                {r.error ? serverText(r) : [(r.sent ?? []).length ? tx("send.resultSent", { list: (r.sent ?? []).join(", ") }) : tx("send.resultNothing"), r.skipped?.length ? tx("send.resultTheirs", { list: r.skipped.join(", ") }) : "", r.kept?.length ? tx("send.resultKept", { list: r.kept.join(", ") }) : "", r.weapons?.length ? tx("send.resultWeapons", { list: r.weapons.join(", ") }) : "", ...modesDone(r)].filter(Boolean).join("; ")}
              </li>
            ))}
          </ul>
        )}
        {servers.length > 0 && <h3 className="cs-send-h">{tx("send.whatsThere")}</h3>}
        {servers.map((s) => (
          <section key={s.id} className="cs-send-server" aria-label={tx("send.on", { name: s.name })}>
            <h4>{s.name}</h4>
            {s.classes.length === 0 ? (
              <p className="muted">{tx("send.none")}</p>
            ) : (
              <ul>
                {s.classes.map((t) => (
                  <li key={t.name} className="row">
                    <span className="cs-send-name">{t.name}</span>
                    <span className={`cs-tag cs-send-${t.state}`}>{tx(`send.state.${t.state}`)}</span>
                    {(t.state === "changed" || t.state === "missing") && (
                      <BusyButton className="btn small" busy={busy === `up:${s.id}:${t.name}`} disabled={!!busy} label={t.state === "changed" ? tx("send.update") : tx("send.add")} busyLabel={tx("send.updating")} onClick={() => void run(`up:${s.id}:${t.name}`, [s.id], [t.name], [])} />
                    )}
                    {(t.state === "current" || t.state === "changed" || t.state === "gone") && (
                      <BusyButton className="btn small" busy={busy === `rm:${s.id}:${t.name}`} disabled={!!busy} label={tx("remove")} busyLabel={tx("send.removing")} onClick={() => void takeOff(s, t.name)} />
                    )}
                  </li>
                ))}
              </ul>
            )}
          </section>
        ))}
      </div>
    </Sheet>
  );
}
