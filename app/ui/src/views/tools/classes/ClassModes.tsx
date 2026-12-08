// The modes a class is in (Add to modes…): how players get a class there, and who may have this one.

import { useState } from "react";
import { ModesSheet } from "../common/ModesSheet";
import type { Class } from "./classesApi";
import type { ModeRow } from "./WhereTab";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export type Tuned = { pick: string; team: string };

export function ClassModes({ c, own, modes, picks, start, onSave, onClose }: {
  c: Class;
  /** yours: putting it in a mode its own "only in these modes" leaves out adds that mode there */
  own: boolean;
  modes: ModeRow[];
  picks: string[];
  start: string[];
  onSave: (modes: Record<string, Tuned>) => void;
  onClose: () => void;
}) {
  const [tuned, setTuned] = useState<Record<string, Tuned>>({});
  const of = (id: string): Tuned => {
    const m = modes.find((x) => x.id === id);
    return tuned[id] ?? { pick: m?.pick ?? picks[0], team: m?.classes.find((x) => x.class === c.name)?.team ?? "any" };
  };
  const only = c.modes.split(/[\s,]+/).filter(Boolean);
  return (
    <ModesSheet
      name={c.display || c.name}
      intro={tx("modesIntro")}
      modes={modes}
      start={start}
      row={(id) => {
        const m = modes.find((x) => x.id === id)!, now = of(id), set = (n: Partial<Tuned>) => setTuned({ ...tuned, [id]: { ...now, ...n } });
        return (
          <span className="ps-tune">
            <select value={now.pick} aria-label={tx("pickIn", { mode: m.name })} onChange={(e) => set({ pick: e.target.value })}>
              {picks.map((x) => (
                <option key={x} value={x}>
                  {tx(`modes.pickWord.${x}`)}
                </option>
              ))}
            </select>
            <select value={now.team} aria-label={tx("teamIn", { mode: m.name })} onChange={(e) => set({ team: e.target.value })}>
              {["any", "t", "ct"].map((x) => (
                <option key={x} value={x}>
                  {tx(`team.${x}`)}
                </option>
              ))}
            </select>
            {now.pick !== m.pick && m.classes.some((x) => x.class !== c.name) && <small className="cs-warning">{tx("pickAll")}</small>}
            {(!own || start.includes(id)) && only.length > 0 && !only.includes(id) && <small className="cs-warning">{tx("where.keptOut")}</small>}
          </span>
        );
      }}
      onSave={(ids) => onSave(Object.fromEntries(ids.map((id) => [id, of(id)])))}
      onClose={onClose}
    />
  );
}
