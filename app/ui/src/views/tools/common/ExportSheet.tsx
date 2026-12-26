// "Export for any server": a mode, weapon, class or creature as one zip for a plain ReHLDS /
// AMX Mod X server without Loner-Strike (tools/standalone.rs). The sheet shows what the zip
// will hold and what the server needs before anything is made.

import { useQuery } from "@tanstack/react-query";
import { useState } from "react";
import { BusyButton, Sheet, useToast } from "../../../ui";
import { errorText, get, post } from "./api";
import { serverList, serverText, tr, type Vars } from "../../../i18n";
import "./exportSheet.css";
import { DocsLink } from "../../DocsLink";
const tx = (k: string, v?: Vars) => tr(`export.${k}`, v, "toolsCommon");

export type ExportKind = "mode" | "weapon" | "class" | "creature";

type Need = { what: string; level: "required" | "optional" | "included"; why: string; url?: string };
export type ExportPlan = {
  kind: ExportKind;
  name: string;
  title: string;
  file: string;
  plugins: string[];
  runtime: string[];
  files: string[];
  configs: string[];
  merge: string[];
  lang: string[];
  fastdl: string[];
  needs: Need[];
  blockers: string[];
  notes: string[];
  weapons: string[];
  classes: string[];
  creatures: string[];
  languages: string[];
  path?: string;
  error?: string;
};

export const exportPlan = (kind: ExportKind, name: string, signal?: AbortSignal) => get<ExportPlan>(`/api/tools/export/plan?kind=${kind}&name=${encodeURIComponent(name)}`, signal);
export const exportStandalone = (kind: ExportKind, name: string) => post<ExportPlan>("/api/tools/export/standalone", { kind, name });
export const revealExport = (file: string) => post<{ ok: boolean }>("/api/tools/export/reveal", { file });

/** A list that shows its first few and how many more. */
function Few({ items, max = 6 }: { items: string[]; max?: number }) {
  const [all, setAll] = useState(false);
  if (!items.length) return null;
  const shown = all ? items : items.slice(0, max);
  return (
    <ul className="ex-list">
      {shown.map((x) => (
        <li key={x}>
          <code>{x}</code>
        </li>
      ))}
      {items.length > max && !all && (
        <li>
          <button type="button" className="link" onClick={() => setAll(true)}>
            {tx("more", { count: items.length - max })}
          </button>
        </li>
      )}
    </ul>
  );
}

export function ExportSheet({ kind, name, onClose }: { kind: ExportKind; name: string; onClose: () => void }) {
  const toast = useToast();
  const q = useQuery({ queryKey: ["tools", "export", kind, name], queryFn: ({ signal }) => exportPlan(kind, name, signal), staleTime: 0 });
  const [busy, setBusy] = useState(false);
  const [done, setDone] = useState<ExportPlan | null>(null);
  const plan = done ?? q.data;
  const run = async () => {
    setBusy(true);
    try {
      const r = await exportStandalone(kind, name);
      if (r.error) return toast(serverText(r), true);
      setDone(r);
      toast(tx("made", { file: r.file }));
    } catch (e) {
      toast(errorText(e, tx("failed")), true);
    } finally {
      setBusy(false);
    }
  };
  const show = async () => {
    if (!done) return;
    const r = await revealExport(done.file);
    if (r.error) toast(serverText(r), true);
  };
  const level = (l: Need["level"]) => tx(`level.${l}`);
  return (
    <Sheet className="sheet wide ex-sheet" label={tx("title")} onClose={busy ? undefined : onClose}>
      <div className="sheet-body">
        <h2>{tx("title")}</h2>
        <p className="muted">{tx("intro")} <DocsLink to="export-any-server" what={tx("title")} /></p>
        {q.isPending ? (
          <p className="muted">
            <span className="spinner" aria-hidden="true" /> {tx("looking")}
          </p>
        ) : q.isError ? (
          <p className="ex-error">{errorText(q.error)}</p>
        ) : plan?.error ? (
          <p className="ex-error">{serverText(plan)}</p>
        ) : plan ? (
          <>
            {plan.blockers.length > 0 && (
              <div className="ex-blockers" role="alert">
                <strong>{tx("blocked")}</strong>
                <ul>
                  {serverList(plan, "blockers").map((b) => (
                    <li key={b}>{b}</li>
                  ))}
                </ul>
              </div>
            )}
            <section>
              <h3>{tx("needsTitle")}</h3>
              <ul className="ex-needs">
                {plan.needs.map((n) => (
                  <li key={n.what} className={`ex-need ${n.level}`}>
                    <span className="ex-level">{level(n.level)}</span>
                    <div>
                      <strong>{serverText(n, "what")}</strong>
                      <p className="muted">
                        {serverText(n, "why")}
                        {n.url && (
                          <>
                            {" "}
                            <a href={n.url} target="_blank" rel="noreferrer">
                              {tx("where")}
                            </a>
                          </>
                        )}
                      </p>
                    </div>
                  </li>
                ))}
              </ul>
            </section>
            <section className="ex-grid">
              <div>
                <h3>{tx("plugins")}</h3>
                <Few items={plan.plugins} />
              </div>
              {plan.files.length > 0 && (
                <div>
                  <h3>{tx("files", { count: plan.files.length })}</h3>
                  <Few items={plan.files} />
                </div>
              )}
              {plan.merge.length > 0 && (
                <div>
                  <h3>{tx("merge")}</h3>
                  <p className="muted small">{tx("mergeNote")}</p>
                  <Few items={plan.merge.map((m) => m.split("/").pop() ?? m)} />
                </div>
              )}
              {(plan.weapons.length > 0 || plan.classes.length > 0 || plan.creatures.length > 0) && (
                <div>
                  <h3>{tx("carries")}</h3>
                  <Few items={[...plan.weapons, ...plan.classes, ...plan.creatures]} />
                </div>
              )}
              {plan.languages.length > 0 && (
                <div>
                  <h3>{tx("languages")}</h3>
                  <p>{["en", ...plan.languages].join(", ")}</p>
                </div>
              )}
            </section>
            {plan.notes.length > 0 && (
              <ul className="ex-notes muted">
                {serverList(plan, "notes").map((n) => (
                  <li key={n}>{n}</li>
                ))}
              </ul>
            )}
            <p className="muted small">{tx("inside")}</p>
            {done && (
              <p className="ex-done" role="status">
                {tx("saved")} <code>{done.path ?? done.file}</code>
              </p>
            )}
          </>
        ) : null}
        <div className="row">
          {done ? (
            <button type="button" className="btn primary" onClick={() => void show()}>
              {tx("showFolder")}
            </button>
          ) : (
            <BusyButton className="btn primary" busy={busy} disabled={!plan || !!plan.error || (plan.blockers?.length ?? 0) > 0} label={tx("export")} busyLabel={tx("exporting")} onClick={() => void run()} />
          )}
          <button type="button" className="btn" disabled={busy} onClick={onClose}>
            {tx("close")}
          </button>
        </div>
      </div>
    </Sheet>
  );
}
