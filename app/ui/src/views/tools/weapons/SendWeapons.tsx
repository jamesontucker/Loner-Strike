// "Send my weapons to…": your own custom weapons (with their models, sounds, sprites and HUD
// entries) go to servers of yours, as one marked block in each server's weapons.ini; the
// server's own weapons are never touched (tools/weaponsend.rs).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useState } from "react";
import { BusyButton, Sheet, useConfirm, useToast } from "../../../ui";
import { errorText } from "../common/api";
import { askOff, modesDone, planFor, useSendModes } from "../common/SendModes";
import { sendWeapons, weaponServers, type SendResult } from "./weaponsApi";
import { serverText, tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

/** shown: the name players see for one of yours (the list goes by the names in files) */
export function SendWeapons({ own, start, onClose, shown = (n) => n }: { own: string[]; start?: string; onClose: () => void; shown?: (name: string) => string }) {
  const toast = useToast();
  const ask = useConfirm();
  const qc = useQueryClient();
  const q = useQuery({ queryKey: ["tools", "weapons", "servers"], queryFn: ({ signal }) => weaponServers(signal) });
  const servers = q.data?.servers ?? [];
  const [picked, setPicked] = useState<string[]>([]);
  const [names, setNames] = useState<string[]>(start && own.includes(start) ? [start] : []);
  const on = useSendModes("weapons", picked, names);
  const [busy, setBusy] = useState<string | null>(null);
  const [summary, setSummary] = useState<SendResult | null>(null);
  const toggle = (list: string[], v: string) => (list.includes(v) ? list.filter((x) => x !== v) : [...list, v]);
  const run = async (label: string, ids: string[], add: string[], remove: string[], plan?: () => Promise<Record<string, string>>) => {
    setBusy(label);
    try {
      const r = await sendWeapons(ids, add, remove, !plan && on.modes, plan ? await plan() : on.plans);
      if (r.error) return toast(serverText(r), true);
      setSummary(r);
      toast(r.message ? serverText(r, "message") : tx("send.sent"), !r.ok);
      await qc.invalidateQueries({ queryKey: ["tools", "weapons", "servers"] });
    } catch (e) {
      toast(errorText(e, tx("send.failed")), true);
    } finally {
      setBusy(null);
    }
  };
  return (
    <Sheet className="sheet wide cs-send" label={tx("send.title")} onClose={busy ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{tx("send.title")}</h2>
        <p className="muted">{tx("send.intro")}</p>
        <p className="muted">{tx("send.online")}</p>
        {q.isPending ? (
          <p className="muted">
            <span className="spinner" aria-hidden="true" /> {tx("send.looking")}
          </p>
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
              <legend>{tx("weapons")}</legend>
              {own.map((n) => (
                <label key={n} className="tl-check">
                  <input type="checkbox" checked={names.includes(n)} onChange={() => setNames(toggle(names, n))} /> <span title={n}>{shown(n)}</span>
                </label>
              ))}
            </fieldset>
          </div>
        )}
        {servers.length > 0 && on.field}
        <div className="row">
          <BusyButton className="btn primary" busy={busy === "send"} disabled={!!busy || !on.ready} label={tx("send.send")} busyLabel={tx("send.sending", { count: picked.length })} onClick={() => void run("send", picked, names, [])} />
          <button type="button" className="btn" disabled={!!busy} onClick={onClose}>
            {tx("close")}
          </button>
        </div>
        {summary && (
          <ul className="cs-send-summary" aria-label={tx("send.whatWasSent")}>
            {summary.results.map((r) => (
              <li key={r.id} className={r.ok ? "" : "cs-error"}>
                <strong>{r.name ?? r.id}</strong>:{" "}
                {r.error ? serverText(r) : [(r.sent ?? []).length ? tx("send.resultSent", { list: (r.sent ?? []).map(shown).join(", ") }) : r.removed?.length ? "" : tx("send.resultNothing"), r.removed?.length ? tx("send.resultRemoved", { list: r.removed.map(shown).join(", ") }) : "", r.skipped?.length ? tx("send.resultTheirs", { list: r.skipped.join(", ") }) : "", r.updated?.length ? tx("send.resultUpdated", { list: r.updated.join(", ") }) : "", r.kept?.length ? tx("send.resultKept", { list: r.kept.join(", ") }) : "", ...modesDone(r)].filter(Boolean).join("; ")}
              </li>
            ))}
          </ul>
        )}
        {servers.length > 0 && <h3 className="cs-send-h">{tx("send.whatsThere")}</h3>}
        {servers.map((s) => (
          <section key={s.id} className="cs-send-server" aria-label={tx("send.on", { name: s.name })}>
            <h4>{s.name}</h4>
            {s.weapons.length === 0 ? (
              <p className="muted">{tx("send.none")}</p>
            ) : (
              <ul>
                {s.weapons.map((t) => (
                  <li key={t.name} className="row">
                    <span className="cs-send-name" title={t.name}>{shown(t.name)}</span>
                    <span className={`cs-tag cs-send-${t.state}`}>{tx(`send.state.${t.state}`)}</span>
                    {(t.state === "changed" || t.state === "missing") && (
                      <BusyButton className="btn small" busy={busy === `up:${s.id}:${t.name}`} disabled={!!busy} label={t.state === "changed" ? tx("send.update") : tx("send.add")} busyLabel={tx("send.updating")} onClick={() => void run(`up:${s.id}:${t.name}`, [s.id], [t.name], [], () => planFor("weapons", s.id, t.name))} />
                    )}
                    {(t.state === "current" || t.state === "changed" || t.state === "gone") && (
                      <BusyButton className="btn small" busy={busy === `rm:${s.id}:${t.name}`} disabled={!!busy} label={tx("remove")} busyLabel={tx("send.removing")} onClick={async () => {
                        const off = await askOff("weapons", s, t.name).catch((e: unknown) => void toast(errorText(e, tx("send.failed")), true));
                        if (!off || (off.text && !(await ask(off.text, { ok: tx("remove"), danger: true })))) return;
                        void run(`rm:${s.id}:${t.name}`, [s.id], [], [t.name], async () => off.plans);
                      }} />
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
