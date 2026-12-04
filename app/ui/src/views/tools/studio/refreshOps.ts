// "Refresh nodes" (View menu): the graph against the node definitions this app has. A node's pins
// always come from the current definitions, so refreshing changes nothing on its own; it lists
// what an update left behind (StudioCompat.md): orphaned wires and settings, which stay until
// they're re-wired, cleared or deleted, and older nodes that still work but have a replacement.

import { nodeDef } from "./registry";
import { fmtList, quoted, tr } from "../../../i18n";
import { orphanValues, pinsOf } from "./pins";
import type { Graph } from "./schema";

export type RefreshItem = { node: string; what: "wire" | "setting" | "deprecated"; text: string };

export function refreshReport(g: Graph): RefreshItem[] {
  const out: RefreshItem[] = [];
  for (const n of g.nodes) {
    const def = nodeDef(n.type);
    if (!def) {
      out.push({ node: n.id, what: "deprecated", text: tr("studio:ops.refreshNoNode", { type: n.type }) });
      continue;
    }
    const p = pinsOf(g, n);
    for (const pin of [...p.inputs, ...p.outputs].filter((x) => x.orphan)) out.push({ node: n.id, what: "wire", text: tr("studio:ops.refreshWire", { node: def.title, pin: quoted(pin.id) }) });
    for (const k of orphanValues(n)) out.push({ node: n.id, what: "setting", text: tr("studio:ops.refreshSetting", { node: def.title, setting: quoted(k) }) });
    const dep = (def as { deprecated?: string }).deprecated;
    if (dep) out.push({ node: n.id, what: "deprecated", text: tr("studio:ops.refreshOlder", { node: def.title, newer: dep }) });
  }
  return out;
}

/** The report as one line for a toast. */
export function refreshSummary(items: RefreshItem[]): string {
  if (!items.length) return tr("studio:ops.refreshNone");
  const count = (w: RefreshItem["what"]) => items.filter((i) => i.what === w).length;
  const parts = [
    count("wire") ? tr("studio:ops.orphanedWires", { count: count("wire") }) : "",
    count("setting") ? tr("studio:ops.orphanedSettings", { count: count("setting") }) : "",
    count("deprecated") ? tr("studio:ops.olderNodes", { count: count("deprecated") }) : "",
  ].filter(Boolean);
  return tr("studio:ops.refreshed", { parts: fmtList(parts, "unit"), list: `${items.slice(0, 3).map((i) => i.text).join("; ")}${items.length > 3 ? "; ..." : ""}` });
}
