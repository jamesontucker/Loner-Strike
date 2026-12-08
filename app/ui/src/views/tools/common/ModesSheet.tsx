// "Add to modes…": the modes a weapon or a class is in, the same panel in both studios. All of the game's
// modes, yours first, searchable; a checked one's own settings under it. Like everything there, it waits
// for the studio's Save.

import { useQuery } from "@tanstack/react-query";
import type { ReactNode } from "react";
import { listGraphs } from "../studio/studioApi";
import { PickSheet } from "./PickSheet";
import { tr } from "../../../i18n";

export function ModesSheet({ name, intro, modes, start, row, onSave, onClose }: {
  name: string;
  /** how players get it */
  intro: string;
  /** with the names people see */
  modes: { id: string; name: string }[];
  /** the ones it's in */
  start: string[];
  /** a checked mode's settings */
  row: (id: string) => ReactNode;
  /** exactly these have it now */
  onSave: (ids: string[]) => void;
  onClose: () => void;
}) {
  const graphs = useQuery({ queryKey: ["tools", "studio", "graphs"], queryFn: () => listGraphs(), staleTime: 30_000, retry: false });
  const mine = new Set((Array.isArray(graphs.data?.graphs) ? graphs.data.graphs : []).map((g) => g.id));
  return (
    <PickSheet
      className="ps-modes"
      title={tr("weapons:where.title", { name })}
      intro={`${intro} ${tr("classes:keptOnSave")}`}
      items={[...modes].sort((a, b) => Number(mine.has(b.id)) - Number(mine.has(a.id))).map((m) => ({ id: m.id, name: m.name, group: tr(`toolsCommon:kit.${mine.has(m.id) ? "yourModes" : "gameModes"}`) }))}
      start={start}
      empty={tr("weapons:modes.none")}
      busyLabel={tr("weapons:busy.saving")}
      saveLabel={tr("classes:done")}
      row={row}
      onSave={async (ids) => (onSave(ids), true)}
      onClose={onClose}
    />
  );
}
