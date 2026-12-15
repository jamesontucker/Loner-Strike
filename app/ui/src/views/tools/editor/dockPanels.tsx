// P5: every panel the editor can dock, float or pop out. P4 and others: add a panel here (one
// entry) instead of a side tab; it then shows up in View > Panels too.

import { IOPanel } from "./IOPanel"; // P5
import type { ReactNode } from "react";
import { useToolArg } from "../../../stores/tools";
import { Inspector, TextureBrowser, Visibility } from "./Panels";
import { ChecksPanel } from "./ChecksPanel"; // Checks: its own file now
import { OutlinePanel } from "./OutlinePanel";
import { LibraryPanel } from "./LibraryPanel";
import { CompilePanel } from "./CompilePanel";
import { compileRunning } from "./compileApi";
import { ProjectPanel } from "./ProjectPanel";
import { HistoryPanel } from "./HistoryPanel";
import { ContentBrowser } from "./ContentBrowser";
import { BudgetPanel } from "./BudgetPanel";
import { useEditor } from "./store";
import { HintsDock } from "./HintsDock";
import { BotTestPanel } from "./BotTestPanel"; // Try it with bots
import { TimingsPanel } from "./TimingsPanel"; // Timings
import { useInsights } from "./insightsApi";
import { tr } from "../../../i18n";

/** `subtitle`: one line under the panel's tabs and in its tooltips (what it holds). Ids stay as
 *  saved layouts and key settings have them ("library" is the Gameplay panel). */
export type DockPanel = { id: string; title: string; subtitle?: string; render: () => ReactNode; label?: () => string; bad?: () => boolean; busy?: () => boolean;
  /** editor-insights: a long panel: open in the right column, it takes the column's whole height (the other
   *  half folds to its tabs; a click there gives it back). The saved layout isn't changed. */
  tall?: boolean };

function Library() {
  const arg = useToolArg();
  return <LibraryPanel start={arg === "components" ? "components" : arg === "kits" ? "kits" : undefined} />;
}

const checksCount = () => {
  const c = useEditor.getState().checks;
  const problems = c?.issues.filter((i) => i.level === "error").length ?? 0;
  const warnings = c?.issues.filter((i) => i.level === "warning").length ?? 0;
  return problems || warnings ? tr("editor:dockPanels.checksN", { n: problems || warnings }) : tr("editor:dockPanels.checks");
};

export const DOCK_PANELS: DockPanel[] = [
  { id: "content", get title() { return tr("editor:dockPanels.content"); }, get subtitle() { return tr("editor:dockPanels.modelsSpritesSoundsTextures"); }, render: () => <ContentBrowser /> }, // P5: (and GameBanana)
  { id: "inspect", get title() { return tr("editor:dockPanels.inspect"); }, render: () => <Inspector /> },
  { id: "outline", get title() { return tr("editor:dockPanels.outline"); }, render: () => <OutlinePanel extra={<Visibility />} /> },
  { id: "textures", get title() { return tr("editor:dockPanels.textures"); }, render: () => <TextureBrowser /> },
  // (was "Library": the id stays, so saved layouts keep it)
  { id: "library", get title() { return tr("editor:dockPanels.gameplay"); }, get subtitle() { return tr("editor:dockPanels.componentsAndModeKits"); }, render: () => <Library /> },
  { id: "budget", get title() { return tr("editor:dockPanels.budget"); }, get subtitle() { return tr("editor:dockPanels.howCloseTheMap"); }, render: () => <BudgetPanel /> }, // P5
  { id: "io", title: "I/O", get subtitle() { return tr("editor:dockPanels.whatTriggersWhatTargetsMulti"); }, render: () => <IOPanel /> }, // P5
  { id: "checks", get title() { return tr("editor:dockPanels.checks"); }, render: () => <ChecksPanel />, label: checksCount, bad: () => (useEditor.getState().checks?.issues.some((i) => i.level === "error") ?? false) },
  { id: "compile", get title() { return tr("editor:dockPanels.compile"); }, render: () => <CompilePanel />, busy: compileRunning }, // 1.0.1: a running dot
  { id: "project", get title() { return tr("editor:dockPanels.project"); }, render: () => <ProjectPanel /> },
  { id: "history", get title() { return tr("editor:dockPanels.history"); }, render: () => <HistoryPanel /> },
  { id: "hints", get title() { return tr("editor:dockPanels.hints"); }, get subtitle() { return tr("editor:dockPanels.mapHintsForTheBots"); }, render: () => <HintsDock /> },
  { id: "bots", get title() { return tr("insights:panelBots"); }, get subtitle() { return tr("insights:panelBotsSub"); }, render: () => <BotTestPanel />, tall: true, busy: () => useInsights.getState().bots?.run?.state === "running" },
  { id: "timings", get title() { return tr("insights:panelTimings"); }, get subtitle() { return tr("insights:panelTimingsSub"); }, render: () => <TimingsPanel />, tall: true },
];

export const panelById = (id: string) => DOCK_PANELS.find((p) => p.id === id);
