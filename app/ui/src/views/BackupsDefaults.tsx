// Settings ▸ Backups & defaults: everything that's different from Loner-Strike's defaults, grouped
// by area, each restorable; "Restore all defaults"; how much room the backups take, and clearing
// old ones. The backups themselves: app/src-tauri/src/safety.rs. Loaded lazily (AppSettings).

import { useQuery, useQueryClient } from "@tanstack/react-query";
import { BusyButton, LoadError, SectionHead, useConfirm, useToast } from "../ui";
import { get, post, useBusy } from "./tools/common/api";
import { HistoryButton, sizeText, type SafetyFile } from "./tools/common/History";
import "./tools/common/history.css";
import { serverText, tr } from "../i18n";

type Changed = { files: SafetyFile[]; usage: { bytes: number; files: number; versions: number; cap: number } };

// the areas the app files defaults under (its English names), and their keys (backup:defaults.area.<id>)
const AREAS = ["Bot people", "Settings files", "Game modes", "Plugins", "Maps & nav", "Sprays & textures"];
const AREA_ID: Record<string, string> = { "Bot people": "people", "Settings files": "settings", "Game modes": "modes", Plugins: "plugins", "Maps & nav": "maps", "Sprays & textures": "sprays" };

export default function BackupsDefaults() {
  const q = useQuery({ queryKey: ["safety-changed"], queryFn: ({ signal }) => get<Changed>("/api/safety/changed", signal) });
  const qc = useQueryClient();
  const ask = useConfirm();
  const toast = useToast();
  const { working, run } = useBusy();
  const files = (q.data?.files ?? []).filter((f) => f.default);
  const usage = q.data?.usage;
  const groups = AREAS.map((a) => [a, files.filter((f) => f.area === a)] as const).filter(([, l]) => l.length);

  const done = (r: { error?: string; message?: string }) => {
    if (r.error) toast(serverText(r), true);
    else if (r.message) toast(r.message);
    qc.invalidateQueries();
  };
  const restore = async (list: SafetyFile[], label: string) => {
    const names = list.map((f) => f.rel);
    const text =
      list.length === 1
        ? tr(list[0].default === "original" ? (list[0].defaultGone ? "backup:defaults.askOneOriginalGone" : "backup:defaults.askOneOriginal") : "backup:defaults.askOneShipped", { name: names[0] })
        : tr("backup:defaults.askMany", { count: list.length, names: names.join(", ") });
    if (!(await ask(text, { ok: list.length === 1 ? tr("backup:defaults.restoreDefault") : tr("backup:defaults.restoreDefaults"), danger: true }))) return;
    await run(label, async () => done(await post("/api/safety/defaults", { ids: list.map((f) => f.id) })));
  };
  const restoreAll = async () => {
    if (!(await ask(tr("backup:defaults.askAll", { count: files.length }), { ok: tr("backup:defaults.continue"), danger: true }))) return;
    if (!(await ask(tr("backup:defaults.sure", { count: files.length, names: files.length > 12 ? tr("backup:defaults.andMore", { names: files.map((f) => f.name).slice(0, 12).join(", "), count: files.length - 12 }) : files.map((f) => f.name).join(", ") }), { ok: tr("backup:defaults.restoreAll"), danger: true }))) return;
    await run(tr("backup:defaults.restoringAll"), async () => done(await post("/api/safety/defaults", { ids: files.map((f) => f.id) })));
  };
  const clear = async () => {
    if (!(await ask(tr("backup:defaults.clearAsk"), { ok: tr("backup:defaults.clear"), danger: true }))) return;
    await run(tr("backup:defaults.clearing"), async () => done(await post("/api/safety/clear")));
  };

  return (
    <section>
      <SectionHead docs="backups" title={tr("backup:defaults.title")} note={tr("backup:defaults.note")} />
      <div className="panel settings-list">
        {q.isError && !q.data && <LoadError text={tr("backup:defaults.readFailed")} onRetry={() => q.refetch()} />}
        {q.isPending && (
          <p className="muted" role="status">
            <span className="spinner" aria-hidden="true" /> {tr("backup:defaults.checking")}
          </p>
        )}
        {working && (
          <p className="muted" role="status">
            <span className="spinner" aria-hidden="true" /> {working}
          </p>
        )}
        {q.data && !files.length && <p className="muted">{tr("backup:defaults.allShipped")}</p>}
        {groups.map(([area, list]) => (
          <div key={area} className="bk-group setting-line">
            <div className="row between">
              <h4>{tr(`backup:defaults.area.${AREA_ID[area]}`)}</h4>
              {list.length > 1 && (
                <button className="btn small" disabled={!!working} onClick={() => restore(list, tr("backup:defaults.restoringArea", { area: tr(`backup:defaults.area.${AREA_ID[area]}`).toLowerCase() }))}>
                  {tr("backup:defaults.restoreAllN", { count: list.length })}
                </button>
              )}
            </div>
            <ul className="bk-files">
              {list.map((f) => (
                <li key={f.id}>
                  <div>
                    <b>{f.name}</b>
                    <p className="muted mono">{f.rel}</p>
                  </div>
                  <div className="row nowrap">
                    {f.versions.length > 0 && <HistoryButton match={[f.rel]} label={tr("backup:defaults.history")} title={tr("backup:defaults.historyOf", { name: f.name })} />}
                    <button className="btn" disabled={!!working} onClick={() => restore([f], tr("backup:defaults.restoring"))}>
                      {tr("backup:defaults.restoreDefault")}
                    </button>
                  </div>
                </li>
              ))}
            </ul>
          </div>
        ))}
        {files.length > 1 && (
          <div className="row between setting-line">
            <div>
              <b>{tr("backup:defaults.restoreAll")}</b>
              <p className="muted">{tr("backup:defaults.allNote")}</p>
            </div>
            <button className="btn danger" disabled={!!working} onClick={restoreAll}>{tr("backup:defaults.restoreAll")}</button>
          </div>
        )}
        <div className="row between setting-line">
          <div>
            <b>{tr("backup:defaults.backups")}</b> {usage && <span className="muted">{sizeText(usage.bytes)}</span>}
            <p className="muted">
              {usage ? tr("backup:defaults.usage", { files: tr("backup:defaults.files", { count: usage.files }), versions: tr("backup:defaults.versions", { count: usage.versions }), cap: sizeText(usage.cap) }) : tr("backup:defaults.usageNone")}
            </p>
          </div>
          <BusyButton busy={working === tr("backup:defaults.clearing")} disabled={!usage?.versions || !!working} label={tr("backup:defaults.clear")} busyLabel={tr("backup:defaults.clearing")} onClick={clear} />
        </div>
      </div>
    </section>
  );
}
