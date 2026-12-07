// "What this shows": what on the range is the game's own rule, what's close to it, and what's set up
// for show, which can be turned off here. Both studios use it.

import { useState } from "react";
import { Popover } from "../common/Popover";
import { RangeSim, type Setup, type Staged } from "./sim";
import "./viewmenu.css";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "range");

/** The staged things this weapon, item or class has. */
export function stagedFor(setup: Setup): Staged[] {
  const s = new RangeSim({ ...setup, staged: undefined });
  return [...(s.actors.some((a) => a.role === "extra") ? (["others"] as Staged[]) : []), ...(s.actors.some((a) => a.hp < a.max) ? (["hurt"] as Staged[]) : []), "revive"];
}

export function RangeInfo({ setup, onStaged, doing }: { setup: Setup; onStaged: (k: Staged, on: boolean) => void; /** what the target does by itself now */ doing?: string }) {
  const [open, setOpen] = useState(false);
  return (
    <span className="vm-anchor">
      <button type="button" className="info-dot" aria-label={tx("shows.title")} title={tx("shows.title")} aria-haspopup="dialog" aria-expanded={open} onClick={() => setOpen(!open)}>
        ?
      </button>
      <Popover open={open} onClose={() => setOpen(false)} label={tx("shows.title")} className="vm rg-shows">
        {open && (
          <>
            <h4>{tx("shows.real")}</h4>
            <p>{tx(setup.cls ? "shows.realClass" : "shows.realText")}</p>
            <h4>{tx("shows.close")}</h4>
            <p>{tx(setup.cls ? "shows.closeClass" : "shows.closeText")}</p>
            <h4>{tx("shows.staged")}</h4>
            {doing && <p>{doing}</p>}
            {stagedFor(setup).map((k) => (
              <label key={k} className="vm-row">
                <input type="checkbox" checked={setup.staged?.[k] !== false} onChange={(e) => onStaged(k, e.target.checked)} /> {tx(`staged.${k}`)}
              </label>
            ))}
          </>
        )}
      </Popover>
    </span>
  );
}
