// The View menu: Tidy up, the minimap, and bookmarks: up to nine named views of a big graph to
// jump between (Ctrl+Shift+1-9 keeps the view, Ctrl+1-9 goes back; on a Mac, Cmd). Bookmarks are
// kept per mode in this browser: a view, not part of the mode.

import { useEffect, useRef, useState } from "react";
import { useReactFlow } from "@xyflow/react";
import { useStudio } from "./store";
import { loadBookmarks, saveBookmarks, type Bookmark } from "./tidyOps";
import { usePanels } from "./panels";
import { useAskText, useToast } from "../../../ui";
import { refreshReport, refreshSummary } from "./refreshOps";
import { tr } from "../../../i18n";
import { modPrefix, shortcut } from "../../../i18n/keys";

// (Ctrl+ or ⌘ in the app's language: i18n/keys.ts)
const MOD = () => modPrefix();

export function ViewMenu({ onTidy }: { onTidy: () => void }) {
  const graph = useStudio((s) => s.graph);
  const rf = useReactFlow();
  const [open, setOpen] = useState(false);
  const [list, setList] = useState<(Bookmark | null)[]>([]);
  const box = useRef<HTMLDivElement>(null);
  const minimap = usePanels((p) => p.minimap);
  const askText = useAskText();
  const toast = useToast();
  const uid = graph?.mode.uid || graph?.mode.id || "";
  useEffect(() => {
    if (!open) return;
    setList(loadBookmarks(uid));
    const away = (e: PointerEvent) => box.current && !box.current.contains(e.target as Node) && setOpen(false);
    const esc = (e: KeyboardEvent) => e.key === "Escape" && setOpen(false);
    window.addEventListener("pointerdown", away, true);
    window.addEventListener("keydown", esc);
    return () => {
      window.removeEventListener("pointerdown", away, true);
      window.removeEventListener("keydown", esc);
    };
  }, [open, uid]);
  const tabName = (t: string) => (t ? (graph?.functions?.find((f) => f.id === t)?.name ?? graph?.macros?.find((m) => m.id === t)?.name ?? graph?.eventGraphs?.find((e) => e.id === t)?.name ?? tr("studio:bookmarksMenu.aGraph")) : tr("studio:bookmarksMenu.eventGraph"));
  const set = async (i: number) => {
    const vp = rf.getViewport();
    setOpen(false);
    const name = await askText(tr("studio:bookmarksMenu.nameBookmark", { number: i + 1 }), { get label() { return tr("studio:bookmarksMenu.name"); }, placeholder: tr("studio:bookmarksMenu.bookmarkN", { number: i + 1 }), max: 30 }, { get ok() { return tr("studio:bookmarksMenu.keepThisView"); } });
    if (name === null) return;
    const next = [...list];
    next[i] = { tab: useStudio.getState().tab, x: vp.x, y: vp.y, zoom: vp.zoom, name: name.trim().slice(0, 30) || `Bookmark ${i + 1}` };
    saveBookmarks(uid, next);
    setList(next);
  };
  const go = (b: Bookmark) => {
    const other = b.tab !== useStudio.getState().tab;
    if (other) useStudio.getState().openTab(b.tab);
    setTimeout(() => void rf.setViewport({ x: b.x, y: b.y, zoom: b.zoom }, { duration: 250 }), other ? 120 : 0);
    setOpen(false);
  };
  const clear = (i: number) => {
    const next = [...list];
    next[i] = null;
    saveBookmarks(uid, next);
    setList(next);
  };
  const free = list.findIndex((b) => !b);
  return (
    <div className="st-help-menu" ref={box}>
      <button type="button" className="btn" aria-haspopup="menu" aria-expanded={open} onClick={() => setOpen(!open)} title={tr("studio:bookmarksMenu.tidyUpTheMinimap", { mod: MOD() })} data-testid="studio-view-menu">
        {tr("studio:bookmarksMenu.view2")}
      </button>
      {open && (
        <div className="st-help-menu-list st-bookmarks" role="menu" aria-label={tr("studio:bookmarksMenu.view")}>
          <button type="button" role="menuitem" onClick={() => (setOpen(false), onTidy())}>
            {tr("studio:bookmarksMenu.tidyUp")} <span className="st-muted">{tr("studio:bookmarksMenu.nodesLeftToRight")}</span>
          </button>
          <button type="button" role="menuitem" onClick={() => (setOpen(false), graph && toast(refreshSummary(refreshReport(graph)), refreshReport(graph).length > 0))}>
            {tr("studio:bookmarksMenu.refreshNodes")} <span className="st-muted">{tr("studio:bookmarksMenu.whatAnUpdateChanged")}</span>
          </button>
          <button type="button" role="menuitemcheckbox" aria-checked={minimap} onClick={() => usePanels.getState().set({ minimap: !minimap })}>
            {minimap ? "✓ " : ""}{tr("studio:bookmarksMenu.showTheMinimap")}
          </button>
          <div className="st-menu-head">{tr("studio:bookmarksMenu.bookmarks")}</div>
          {list.map((b, i) =>
            b ? (
              <div key={i} className="st-bookmark-row">
                <button type="button" role="menuitem" onClick={() => go(b)}>
                  {b.name} <span className="st-muted">· {tabName(b.tab)}</span> <kbd>{shortcut(`Mod+${i + 1}`)}</kbd>
                </button>
                <button type="button" className="st-bookmark-x" aria-label={tr("studio:bookmarksMenu.clearBookmark", { number: i + 1 })} title={tr("studio:bookmarksMenu.clear")} onClick={() => clear(i)}>
                  ×
                </button>
              </div>
            ) : null,
          )}
          {free >= 0 ? (
            <button type="button" role="menuitem" onClick={() => void set(free)}>
              {tr("studio:bookmarksMenu.bookmark")} <kbd>{shortcut(`Mod+Shift+${free + 1}`)}</kbd>
            </button>
          ) : (
            <p className="st-muted st-menu-note">{tr("studio:bookmarksMenu.allNineAreKeptClear")}</p>
          )}
        </div>
      )}
    </div>
  );
}
