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

/** `subtitle`: one line under the panel's tabs and in its tooltips (what it holds). Ids stay as
 *  saved layouts and key settings have them ("library" is the Gameplay panel). */
export type DockPanel = { id: string; title: string; subtitle?: string; render: () => ReactNode; label?: () => string; bad?: () => boolean; busy?: () => boolean };

function Library() {
  const arg = useToolArg();
  return <LibraryPanel start={arg === "components" ? "components" : arg === "kits" ? "kits" : undefined} />;
}

const checksCount = () => {
  const c = useEditor.getState().checks;
  const problems = c?.issues.filter((i) => i.level === "error").length ?? 0;
  const warnings = c?.issues.filter((i) => i.level === "warning").length ?? 0;
  return problems ? `Checks (${problems})` : warnings ? `Checks (${warnings})` : "Checks";
};

export const DOCK_PANELS: DockPanel[] = [
  { id: "content", title: "Content", subtitle: "Models, sprites, sounds, textures and prefabs", render: () => <ContentBrowser /> }, // P5: (and GameBanana)
  { id: "inspect", title: "Inspect", render: () => <Inspector /> },
  { id: "outline", title: "Outline", render: () => <OutlinePanel extra={<Visibility />} /> },
  { id: "textures", title: "Textures", render: () => <TextureBrowser /> },
  // (was "Library": the id stays, so saved layouts keep it)
  { id: "library", title: "Gameplay", subtitle: "Components and mode kits for game modes", render: () => <Library /> },
  { id: "budget", title: "Budget", subtitle: "How close the map is to the engine's limits", render: () => <BudgetPanel /> }, // P5
  { id: "io", title: "I/O", subtitle: "What triggers what: targets, multi_managers, masters, broken links", render: () => <IOPanel /> }, // P5
  { id: "checks", title: "Checks", render: () => <ChecksPanel />, label: checksCount, bad: () => (useEditor.getState().checks?.issues.some((i) => i.level === "error") ?? false) },
  { id: "compile", title: "Compile", render: () => <CompilePanel />, busy: compileRunning }, // 1.0.1: a running dot
  { id: "project", title: "Project", render: () => <ProjectPanel /> },
  { id: "history", title: "History", render: () => <HistoryPanel /> },
  { id: "hints", title: "Hints", subtitle: "Map hints for the bots, like waypoints: camp and sniper spots, buttons, jumps, places to avoid", render: () => <HintsDock /> },
];

export const panelById = (id: string) => DOCK_PANELS.find((p) => p.id === id);
