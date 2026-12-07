// A weapon's logic graph (docs/WEAPONS.md §7.5): optional, for what settings and behaviors don't
// cover. It's an ordinary Game Mode Studio graph marked with the weapon (mode.weapon), opened on the
// Studio's own canvas; compiled, it always loads with the weapons. Most weapons never need one.

import { useState } from "react";
import { useNav } from "../../../store";
import { BusyButton, useToast } from "../../../ui";
import { tr, type Vars } from "../../../i18n";
import { errorText } from "../common/api";
import { emptyGraph, type Graph } from "../studio/schema";
import { openGraph, saveGraph } from "../studio/studioApi";
import { Section, useOpen } from "./WeaponForm";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

/** The graph id a weapon's logic lives under (24 letters at most, like any mode id). */
export const logicId = (name: string) => `lsw_${name}`.slice(0, 24);

export function LogicGraph({ name, display, saved }: { name: string; display: string; saved: boolean }) {
  const [busy, setBusy] = useState(false);
  const toast = useToast();
  const { isOpen, toggle } = useOpen();
  const open = async () => {
    setBusy(true);
    try {
      const id = logicId(name);
      const have = await openGraph(id).then(() => true, () => false);
      if (!have) {
        // a new graph with the weapon's first event on it, ready to wire
        const g: Graph = { ...emptyGraph(id, tx("logic.graphName", { name: display }).slice(0, 40)), nodes: [{ id: "n1", type: "wpn.on_fire", pos: { x: 80, y: 80 }, params: { name } }] };
        g.mode = { ...g.mode, weapon: name };
        const r = await saveGraph(g);
        if ((r as { error?: string }).error) throw new Error((r as { error?: string }).error);
      }
      useNav.getState().go("tools", `studio:${id}`);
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
