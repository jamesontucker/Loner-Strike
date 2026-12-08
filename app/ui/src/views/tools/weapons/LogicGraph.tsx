// A weapon's logic graph (docs/WEAPONS.md §7.5): optional, for what settings and behaviors don't
// cover. It's an ordinary Game Mode Studio graph marked with the weapon (mode.weapon), opened on the
// Studio's own canvas; compiled, it always loads with the weapons. Most weapons never need one.

import { useState } from "react";
import { BusyButton, useToast } from "../../../ui";
import { serverText, tr, type Vars } from "../../../i18n";
import { errorText, fetchOk, ToolsError } from "../common/api";
import { useLeaveFor } from "../common/shell";
import { emptyGraph, parseGraph, type Graph } from "../studio/schema";
import { saveGraph } from "../studio/studioApi";
import { Section, useOpen } from "./WeaponForm";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

/** The graph id a weapon's logic lives under (24 letters at most, as weaponkind.rs logic_id). */
export const logicId = (name: string) => `lsw_${name}`.slice(0, 24).replace(/_+$/, "");

/** A weapon's logic: there, not there (and nothing in its place), or why that can't be told. Only
 *  "not there" may be answered with a new graph: anything else could be someone's work. */
export async function findLogic(name: string): Promise<"none" | "here"> {
  const r = await fetchOk(`/api/tools/studio/graph/${encodeURIComponent(logicId(name))}`).catch((e) => {
    if (e instanceof ToolsError && e.status === 404) return null;
    throw e;
  });
  if (!r) return "none";
  const v = (await r.json().catch(() => null)) as { graph?: unknown; error?: string; error_key?: string } | null;
  // (the app says a missing one in words, with 200)
  if (v?.error && (/graphIsntThereAny$/.test(v.error_key ?? "") || v.error === "That graph isn't there any more.")) return "none";
  if (!v || v.error) throw new Error(v?.error ? serverText(v) : tx("logic.unreadable"));
  const g = parseGraph(v.graph);
  if ("error" in g) throw new Error(tx("logic.damaged", { id: logicId(name) }));
  // (two long names can come to the same 24 letters)
  if (g.graph.mode.weapon && g.graph.mode.weapon !== name) throw new Error(tx("logic.others", { other: g.graph.mode.weapon }));
  return "here";
}

export function LogicGraph({ name, display, saved }: { name: string; display: string; saved: boolean }) {
  const [busy, setBusy] = useState(false);
  const toast = useToast();
  const leaveFor = useLeaveFor();
  const { isOpen, toggle } = useOpen();
  const open = async () => {
    setBusy(true);
    try {
      const id = logicId(name);
      if ((await findLogic(name)) === "none") {
        // a new graph with the weapon's first event on it, ready to wire
        const g: Graph = { ...emptyGraph(id, tx("logic.graphName", { name: display }).slice(0, 40)), nodes: [{ id: "n1", type: "wpn.on_fire", pos: { x: 80, y: 80 }, params: { name } }] };
        g.mode = { ...g.mode, weapon: name };
        const r = await saveGraph(g);
        if ((r as { error?: string }).error) throw new Error((r as { error?: string }).error);
      }
      await leaveFor(`studio:${id}`);
    } catch (e) {
      toast(errorText(e), true);
    } finally {
      setBusy(false);
    }
  };
  return (
    <Section id="logic" title={tx("logic.title")} hint={tx("section.hint.kind")} open={isOpen("logic", false)} onToggle={(o) => toggle("logic", o)} problems={0}>
      <p className="cs-note">{tx("logic.note")}</p>
      <BusyButton className="btn" busy={busy} disabled={busy || !saved} label={tx("logic.open")} busyLabel={tx("logic.opening")} onClick={() => void open()} />
      {!saved && <p className="cs-note">{tx("logic.saveFirst")}</p>}
    </Section>
  );
}
