// A mode made in Game Mode Studio writes its class and weapon lists from its graph each time it's
// built, over whatever the studios' Modes tabs saved. So those tabs (and "Turn it on in…") put their
// list in the graph too.

import { listGraphs, openGraph, saveGraph } from "../studio/studioApi";
import { parseGraph, type Graph } from "../studio/schema";
import { errorText } from "./api";
import { tr } from "../../../i18n";

/** Returns what went wrong, else nothing (also for a mode that isn't yours). `null` takes the list out. */
export async function keepInGraph(mode: string, lists: { classes?: unknown; weapons?: unknown }): Promise<string | null> {
  try {
    const all = await listGraphs();
    if (!Array.isArray(all?.graphs) || !all.graphs.some((g) => g.id === mode && !g.damaged)) return null;
    const got = (await openGraph(mode)).graph;
    if ("error" in parseGraph(got)) return null;
    // (the file's own, with only the list changed)
    const withLists = <T,>(x: T): T => {
      const g = { ...(x as Record<string, unknown>) };
      for (const [k, v] of Object.entries(lists)) {
        if (v === null) delete g[k];
        else g[k] = v;
      }
      return g as T;
    };
    const r = await saveGraph(withLists(got) as Graph);
    if (r.error) return tr("toolsCommon:kit.graphNotSaved", { why: r.error });
    // R-026: the same graph open in Game Mode Studio takes the list too (its next Save, Install or
    // Playtest would put the old one back otherwise), without becoming unsaved
    const { useStudio } = await import("../studio/store");
    useStudio.getState().patchOutside(mode, withLists);
    return null;
  } catch (e) {
    return tr("toolsCommon:kit.graphNotSaved", { why: errorText(e) });
  }
}
