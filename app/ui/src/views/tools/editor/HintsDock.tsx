// The Map editor's Hints panel: the map hints layer (common/HintsPanel) for the map this
// project compiles to, maps/<name>.lsh - the same file the Nav fixer shows for that map. The
// Hint tool (Y) places them: click a floor in a view.

import { useEffect, useState } from "react";
import { HintsPanel } from "../common/HintsPanel";
import { isDirty, useHints } from "../common/hints";
import { useDirty, useSaveOnQuit } from "../../../store";
import { getStatus } from "./compileApi";
import { mapNameProblem } from "./mapName";
import { showPanel } from "./dockState";
import { useEditor } from "./store";
import { tr } from "../../../i18n";

/** The map name the project compiles to (its saved compile name, else the suggested one). */
export function useHintsMap(): string | null {
  const saved = useEditor((s) => (s.doc ? s.doc.editor?.mapName ?? null : null));
  const docId = useEditor((s) => s.doc?.docId ?? null);
  const [suggest, setSuggest] = useState<string | null>(null);
  useEffect(() => {
    if (saved || docId == null) return;
    let live = true;
    void getStatus()
      .then((st) => live && setSuggest((st as { suggestName?: string | null }).suggestName ?? null))
      .catch(() => {});
    return () => {
      live = false;
    };
  }, [saved, docId]);
  const name = (saved || suggest || "").trim();
  return name && !mapNameProblem(name) ? name : null;
}

export function HintsDock() {
  const map = useHintsMap();
  useEffect(() => {
    if (map) void useHints.getState().load(map);
  }, [map]);
  if (!map)
    return (
      <section className="tools-panel hints-panel">
        <h3>{tr("editor:hintsDock.mapHints")}</h3>
        <p className="small-note">{tr("editor:hintsDock.giveTheMapAName")}</p>
      </section>
    );
  return (
    <div className="hints-dock">
      <p className="small-note muted">{tr("editor:hintsDock.forPickTheHintTool", { map })}</p>
      <HintsPanel map={map} where="editor" />
    </div>
  );
}

/** The Hint tool: picking it shows the Hints panel; while it's on, Delete, Enter and Esc work on
 *  the hints (not the brushes). */
export function useHintKeys() {
  const tool = useEditor((s) => s.tool);
  // (unsaved hints: leaving asks first, like unsaved map changes)
  useDirty("editor-hints", useHints(isDirty));
  // 1.2: Save on the way out (QuitGuard)
  useSaveOnQuit("editor-hints", async () => {
    try {
      await useHints.getState().save();
    } catch {
      return false;
    }
    return !isDirty(useHints.getState());
  });
  useEffect(() => {
    if (tool !== "hint") return;
    showPanel("hints");
    const on = (e: KeyboardEvent) => {
      const t = e.target as HTMLElement | null;
      if (t && (t.isContentEditable || ["INPUT", "TEXTAREA", "SELECT"].includes(t.tagName))) return;
      if (e.metaKey || e.ctrlKey || e.altKey || document.querySelector(".sheet-backdrop")) return;
      const h = useHints.getState();
      let did = true;
      if (e.key === "Enter" && h.route.length) h.finishRoute();
      else if ((e.key === "Delete" || e.key === "Backspace") && h.sel != null) h.remove(h.sel);
      else if (e.key === "Escape" && (h.armed || h.route.length || h.sel != null)) h.set(h.armed ? { armed: null } : h.route.length ? { route: [] } : { sel: null });
      else did = false;
      if (did) {
        e.preventDefault();
        e.stopImmediatePropagation();
      }
    };
    window.addEventListener("keydown", on, true);
    return () => window.removeEventListener("keydown", on, true);
  }, [tool]);
}
