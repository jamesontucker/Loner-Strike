// The graph tabs above the canvas, as in Blueprints: the Event Graph, then one tab per open
// Function or Macro. Click to switch, × (or middle-click) to close, drag to reorder.

import { useState } from "react";
import { useStudio } from "./store";
import { useContextMenu } from "./ContextMenu";
import { tr } from "../../../i18n";

export function TabBar() {
  const graph = useStudio((s) => s.graph);
  const tab = useStudio((s) => s.tab);
  const tabs = useStudio((s) => s.tabs);
  const { openTab, closeTab, moveTab } = useStudio.getState();
  const [dragging, setDragging] = useState<string | null>(null);
  const cm = useContextMenu();
  if (!graph) return null;
  const nameOf = (id: string) => graph.functions?.find((f) => f.id === id)?.name ?? graph.macros?.find((m) => m.id === id)?.name ?? graph.timelines?.find((t) => t.id === id)?.name ?? id;
  const kindOf = (id: string) => (graph.macros?.some((m) => m.id === id) ? "mac" : graph.timelines?.some((t) => t.id === id) ? "tl" : "fn");
  return (
    <div className="st-tabs" role="tablist" aria-label={tr("studio:tabBar.graphs")}>
      <button type="button" role="tab" aria-selected={tab === ""} className={`st-tab${tab === "" ? " on" : ""}`} onClick={() => openTab("")}>
        <span className="st-mb-dot ev" /> {tr("studio:tabBar.eventGraph")}
      </button>
      {(graph.eventGraphs ?? []).map((e) => (
        <button key={e.id} type="button" role="tab" aria-selected={tab === e.id} className={`st-tab${tab === e.id ? " on" : ""}`} onClick={() => openTab(e.id)} title={tr("studio:tabBar.anEventGraphCompiled")}>
          <span className="st-mb-dot ev" /> {e.name}
        </button>
      ))}
      {tabs.map((id) => (
        <div
          key={id}
          role="tab"
          aria-selected={tab === id}
          tabIndex={0}
          className={`st-tab${tab === id ? " on" : ""}${dragging === id ? " dragging" : ""}`}
          draggable
          onDragStart={(e) => {
            setDragging(id);
            e.dataTransfer.effectAllowed = "move";
            e.dataTransfer.setData("text/plain", id);
          }}
          onDragEnd={() => setDragging(null)}
          onDragOver={(e) => {
            if (dragging && dragging !== id) e.preventDefault();
          }}
          onDrop={(e) => {
            e.preventDefault();
            if (dragging && dragging !== id) moveTab(dragging, id);
            setDragging(null);
          }}
          onClick={() => openTab(id)}
          onKeyDown={(e) => (e.key === "Enter" || e.key === " ") && openTab(id)}
          onAuxClick={(e) => e.button === 1 && closeTab(id)}
          onContextMenu={(e) =>
            cm.open(e, nameOf(id), [
              { get label() { return tr("studio:tabBar.close"); }, run: () => closeTab(id) },
              { get label() { return tr("studio:tabBar.closeTheOthers"); }, disabled: tabs.length < 2, run: () => tabs.filter((t) => t !== id).forEach(closeTab) },
              { get label() { return tr("studio:tabBar.closeAll"); }, run: () => [...tabs].forEach(closeTab) },
            ])
          }
          title={kindOf(id) === "mac" ? tr("studio:tabBar.macro") : kindOf(id) === "tl" ? tr("studio:tabBar.timeline") : tr("studio:tabBar.function")}
        >
          <span className={`st-mb-dot ${kindOf(id)}`} /> {nameOf(id)}
          <button
            type="button"
            className="st-tab-x"
            aria-label={tr("studio:a11y.closeName", { name: nameOf(id) })}
            onClick={(e) => {
              e.stopPropagation();
              closeTab(id);
            }}
          >
            ×
          </button>
        </div>
      ))}
      {cm.menu}
    </div>
  );
}
