// Version history: the mode's last saves (the app keeps 50, as differences: history.rs). Picking
// one marks the canvas against it (nodes added since in green, changed in amber; ones it had that
// are gone now are listed), and Restore brings it back as one undo step after saving what's
// there now (so nothing is lost).

import { useEffect, useState } from "react";
import { get } from "../common/api";
import { useStudio } from "./store";
import { parseGraph, type Graph } from "./schema";
import * as api from "./studioApi";
import { compareGraphs, useMarks } from "./versionOps";
import { fmtDate, serverText, tr } from "../../../i18n";

export type Version = { n: number; at: number; nodes: number; added: number; removed: number; changed: number };
const when = (ms: number) => {
  const d = new Date(ms);
  const today = new Date().toDateString() === d.toDateString();
  return today ? fmtDate(d, { hour: "2-digit", minute: "2-digit" }) : fmtDate(d, { month: "short", day: "numeric", hour: "2-digit", minute: "2-digit" });
};

export function VersionHistory({ onClose, toast }: { onClose: () => void; toast: (m: string, bad?: boolean) => void }) {
  const graph = useStudio((s) => s.graph);
  const saved = useStudio((s) => s.saved);
  const [list, setList] = useState<Version[] | null>(null);
  const [error, setError] = useState("");
  const [pick, setPick] = useState<{ n: number; graph: Graph; gone: { id: string; title: string }[] } | null>(null);
  const [busy, setBusy] = useState<string | null>(null);
  const id = graph?.mode.id ?? "";
  const load = () =>
    get<{ versions?: Version[]; error?: string }>(`/api/tools/studio/history/${encodeURIComponent(id)}`).then(
      (r) => (r.error ? setError(serverText(r)) : setList(r.versions ?? [])),
      (e: Error) => setError(e.message),
    );
  useEffect(() => {
    void load();
    return () => useMarks.getState().set({});
  }, [id]); // eslint-disable-line react-hooks/exhaustive-deps
  // the marks follow edits made while a version is picked
  useEffect(() => {
    if (pick && graph) useMarks.getState().set(compareGraphs(graph, pick.graph).marks);
  }, [graph, pick]);
  if (!graph) return null;
  const show = async (v: Version) => {
    setBusy(tr("studio:versionHistory.readingTheVersion", { time: when(v.at) }));
    const r = await get<{ graph?: unknown; error?: string }>(`/api/tools/studio/history/${encodeURIComponent(id)}/${v.n}`).catch((e: Error) => ({ error: e.message }) as { graph?: unknown; error?: string });
    setBusy(null);
    if (!r.graph) return toast(r.error ? serverText(r) : tr("studio:versionHistory.couldntReadThatVersion"), true);
    const p = parseGraph(r.graph);
    if ("error" in p) return toast(serverText(p), true);
    const c = compareGraphs(graph, p.graph);
    useMarks.getState().set(c.marks);
    setPick({ n: v.n, graph: p.graph, gone: c.gone });
  };
  const restore = async () => {
    if (!pick) return;
    // what's there now is kept first (it becomes the newest version)
    if (graph !== saved) {
      setBusy(tr("studio:versionHistory.savingWhatsThereNow"));
      const r = await api.saveGraph(graph).catch((e: Error) => ({ error: e.message }));
      if (r && "error" in r && r.error) {
        setBusy(null);
        return toast(serverText(r), true);
      }
      useStudio.getState().markSaved();
    }
    setBusy(null);
    const old = pick.graph;
    // (the mode keeps its id and uid)
    useStudio.getState().edit(() => ({ ...old, mode: { ...old.mode, id: graph.mode.id, uid: graph.mode.uid } }));
    useMarks.getState().set({});
    setPick(null);
    toast(tr("studio:versionHistory.restoredUndoBringsBack"));
    void load();
  };
  const marks = pick ? Object.values(compareGraphs(graph, pick.graph).marks) : [];
  return (
    <aside className="st-help st-versions" role="complementary" aria-label={tr("studio:versionHistory.versionHistory")} data-testid="studio-versions">
      <div className="st-help-head">
        <strong>{tr("studio:versionHistory.versionHistory")}</strong>
        <span className="st-grow" />
        <button type="button" className="btn small" onClick={onClose} aria-label={tr("studio:versionHistory.closeVersionHistory")} title={tr("studio:versionHistory.close")}>
          ✕
        </button>
      </div>
      <p className="st-help-pad st-muted">{tr("studio:versionHistory.last50Saves")}</p>
      {busy && (
        <p className="st-help-pad" role="status">
          <span className="spinner" /> {busy}
        </p>
      )}
      {error ? (
        <p className="st-help-pad st-bad-text">{error}</p>
      ) : !list ? (
        <p className="st-help-pad st-muted" role="status">
          <span className="spinner" /> {tr("studio:versionHistory.readingTheVersions")}
        </p>
      ) : list.length === 0 ? (
        <p className="st-help-pad st-muted">{tr("studio:versionHistory.noSavesYetEachSave")}</p>
      ) : (
        <div className="st-help-list" role="listbox" aria-label={tr("studio:versionHistory.versions")}>
          {list.map((v, i) => (
            <button key={v.n} type="button" role="option" aria-selected={pick?.n === v.n} className={`st-palette-item${pick?.n === v.n ? " cur" : ""}`} onClick={() => void show(v)}>
              <span className="st-palette-title">
                {when(v.at)}
                {i === 0 ? tr("studio:versionHistory.lastSave") : ""}
              </span>
              <span className="st-palette-help">
                {tr("studio:versionHistory.nodeCount", { count: v.nodes })}
                {v.added || v.removed || v.changed
                  ? ` · ${[v.added && tr("studio:versionHistory.addedN", { count: v.added }), v.removed && tr("studio:versionHistory.removedN", { count: v.removed }), v.changed && tr("studio:versionHistory.changedN", { count: v.changed })].filter(Boolean).join(tr("studio:versionHistory.listSep"))}`
                  : ""}
              </span>
            </button>
          ))}
        </div>
      )}
      {pick && (
        <div className="st-help-pad st-versions-pick">
          <p>
            {tr("studio:versionHistory.sinceThen")} <span className="st-mark added">{tr("studio:versionHistory.addedN", { count: marks.filter((m) => m === "added").length })}</span> · <span className="st-mark changed">{tr("studio:versionHistory.changedN", { count: marks.filter((m) => m === "changed").length })}</span> · {tr("studio:versionHistory.removedN", { count: pick.gone.length })}
            {pick.gone.length > 0 && <span className="st-muted"> ({pick.gone.slice(0, 6).map((g) => g.title).join(tr("studio:versionHistory.listSep"))}{pick.gone.length > 6 ? "…" : ""})</span>}
          </p>
          <div className="row">
            <button type="button" className="btn small" onClick={() => (useMarks.getState().set({}), setPick(null))}>
              {tr("studio:versionHistory.stopComparing")}
            </button>
            <button type="button" className="btn small primary" disabled={!!busy} onClick={() => void restore()} data-testid="studio-version-restore">
              {tr("studio:versionHistory.restoreThisVersion")}
            </button>
          </div>
        </div>
      )}
    </aside>
  );
}
