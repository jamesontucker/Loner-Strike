import { useState, type ReactNode } from "react";
import { postJson, useActions } from "../api";
import { tr, useT, serverText } from "../i18n";
import { BusyButton, Sheet, useToast } from "../ui";
import { bytes } from "./Backup";

/** A pack on the Mods page. */
export type OwnPack = { id: string; name: string; plugins: string[]; files: number };
type PackPlugin = { name: string; compile: boolean; on: boolean; can: boolean; reason?: string | null };
/** A download looked through (pluginpack.rs, summary): what installing it would do. */
export type PackSummary = {
  token: string;
  name: string;
  updates?: string | null;
  plugins: PackPlugin[];
  ordered: boolean;
  counts: Partial<Record<(typeof KINDS)[number], number>>;
  bytes: number;
  same: number;
  conflicts: string[];
  conflicts_total: number;
  changed: string[];
  left: { path: string; why: string }[];
  left_total: number;
  modules: string[];
};
type Lists = { plugins?: string[]; packs?: OwnPack[] };
type Reply = Lists & { ok?: boolean; error?: string; name?: string };

const KINDS = ["models", "sounds", "sprites", "maps", "configs", "other"] as const;
const WHY = ["program", "control", "reserved", "place", "name", "loose", "doc", "deeper", "game", "source", "list", "link", "archive", "big", "broken", "twice"];

/** A folded list of files. */
function Files({ title, note, children }: { title: string; note?: string; children: ReactNode }) {
  return (
    <details className="advanced pack-files">
      <summary>{title}</summary>
      {note && <p className="muted small-note">{note}</p>}
      <ul className="plain-list">{children}</ul>
    </details>
  );
}

/** What's in a plugin download and what installing it does: Install or Cancel. */
export function PluginPack({ pack, busyKey, onDone, onClose }: { pack: PackSummary; busyKey: string; onDone: (r: Lists) => void; onClose: () => void }) {
  const { t } = useT("mods");
  const toast = useToast();
  const { run, busy } = useActions();
  const [rows, setRows] = useState(pack.plugins);
  const [error, setError] = useState("");
  const working = busy(busyKey);
  const chosen = rows.filter((p) => p.on && p.can).map((p) => p.name);
  const move = (i: number, by: number) => setRows((r) => {
    const n = [...r];
    [n[i], n[i + by]] = [n[i + by], n[i]];
    return n;
  });
  const tick = (name: string, on: boolean) => setRows((r) => r.map((p) => (p.name === name ? { ...p, on } : p)));
  const close = () => {
    void postJson("/api/mods/plugins/cancel", { token: pack.token }).catch(() => {});
    onClose();
  };
  const install = () => run(busyKey, async () => {
    setError("");
    const r = await postJson<Reply>("/api/mods/plugins/install", { token: pack.token, plugins: chosen }).catch((): Reply => ({ error: t("unreachable") }));
    if (r.error) return setError(serverText(r));
    toast(t("addedNext", { name: pack.name }));
    onDone(r);
    onClose();
  }, t("pack.installingLong", { name: pack.name }));
  const counts = KINDS.filter((k) => pack.counts[k]).map((k) => t(`pack.${k}`, { count: pack.counts[k] ?? 0 }));
  const title = pack.updates ? t("pack.updateTitle", { name: pack.name }) : t("pack.title", { name: pack.name });
  return (
    <Sheet label={title} className="sheet wide" onClose={working ? undefined : close}>
      <div className="sheet-body pack-sheet">
        <h2>{title}</h2>
        {pack.updates && <p className="measure">{t("pack.updates", { name: pack.updates })}</p>}
        <p className="measure">{tr("servers:goodPractice.onlyInstallModsMapsAnd")}</p>
        {pack.modules.length > 0 && <p className="err-text measure">{t("pack.needsModule", { modules: pack.modules.join(tr("common:listSep")) })}</p>}
        <h3>{t("pack.plugins")}</h3>
        <p className="muted small-note">{pack.ordered ? t("pack.orderTheirs") : t("pack.orderYours")}</p>
        <div className="pick-list" role="group" aria-label={t("pack.plugins")}>
          {rows.map((p, i) => (
            <div key={p.name} className="pick-row pack-row">
              <label className="grow">
                <input type="checkbox" checked={p.on && p.can} disabled={!p.can || working} onChange={(e) => tick(p.name, e.target.checked)} />
                <span className="grow">
                  <span className="pack-name">{p.name}</span>
                  {p.reason ? <small className="err-text">{serverText(p, "reason")}</small> : p.compile ? <small className="muted">{t("pack.compiled")}</small> : null}
                </span>
              </label>
              {rows.length > 1 && p.can && (
                <span className="pack-move">
                  <button type="button" className="btn small" disabled={i === 0 || working} aria-label={t("pack.up", { name: p.name })} title={t("pack.up", { name: p.name })} onClick={() => move(i, -1)}>↑</button>
                  <button type="button" className="btn small" disabled={i === rows.length - 1 || working} aria-label={t("pack.down", { name: p.name })} title={t("pack.down", { name: p.name })} onClick={() => move(i, 1)}>↓</button>
                </span>
              )}
            </div>
          ))}
        </div>
        <h3>{t("pack.files")}</h3>
        <p>{[...counts, t("pack.size", { size: bytes(pack.bytes) })].join(tr("common:listSep"))}</p>
        {pack.same > 0 && <p className="muted small-note">{t("pack.same", { count: pack.same })}</p>}
        {pack.conflicts_total > 0 && (
          <Files title={t("pack.conflicts", { count: pack.conflicts_total })} note={t("pack.conflictsNote")}>
            {pack.conflicts.map((p) => <li key={p} className="mono">{p}</li>)}
            {pack.conflicts_total > pack.conflicts.length && <li>{t("pack.more", { count: pack.conflicts_total - pack.conflicts.length })}</li>}
          </Files>
        )}
        {pack.changed.length > 0 && (
          <Files title={t("pack.changed", { count: pack.changed.length })} note={t("pack.changedNote")}>
            {pack.changed.map((p) => <li key={p} className="mono">{p}</li>)}
          </Files>
        )}
        {pack.left_total > 0 && (
          <Files title={t("pack.left", { count: pack.left_total })}>
            {pack.left.map((f, i) => (
              <li key={i}><span className="mono">{f.path}</span> <span className="muted">{WHY.includes(f.why) ? t(`pack.why.${f.why}`) : ""}</span></li>
            ))}
            {pack.left_total > pack.left.length && <li>{t("pack.more", { count: pack.left_total - pack.left.length })}</li>}
          </Files>
        )}
        {error && <p className="err-text" role="alert">{error}</p>}
        <div className="row">
          <BusyButton className="btn primary" busy={working} disabled={!chosen.length} label={t("pack.install")} busyLabel={t("pack.installing")} onClick={install} />
          <button className="btn" disabled={working} onClick={close}>{tr("common:cancel")}</button>
          {!chosen.length && <span className="muted small-note">{t("pack.pickOne")}</span>}
        </div>
      </div>
    </Sheet>
  );
}
