// One mode's whole class list: which classes it has, who may pick each, how players get one (a
// pick menu, by team, at random or set by the mode), when (each spawn or once a round) and when a
// new pick applies: <mode>.classes.ini beside the mode's other files. Classes are opt-in: a mode
// without a list has none. Opened from a class's "Where it's used"; like everything on the page, what's
// changed here is kept by the page's Save.

import { useState } from "react";
import { Segmented, Sheet } from "../../../ui";
import { listsOf, type Class, type ModeLists, type ModesStatus } from "./classesApi";
import type { ModeRow } from "./WhereTab";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export function ModeSheet({ modes, classes, choices, start, onChange, onClose }: { /** as they are now, unsaved changes and all */ modes: ModeRow[]; /** every class there is */ classes: Class[]; choices: Pick<ModesStatus, "picks" | "whens" | "changes">; /** the mode to show first */ start?: string; onChange: (mode: string, lists: ModeLists) => void; onClose: () => void }) {
  const [mode, setMode] = useState(start ?? "");
  const m = modes.find((x) => x.id === mode) ?? modes[0];
  if (!m) return null;
  const d = listsOf(m);
  const setD = (n: ModeLists) => onChange(m.id, n);
  const data = { ...choices, classes };
  const lineOf = (name: string) => d.classes.find((x) => x.class === name);
  const setLine = (name: string, team: string | null) =>
    setD({ ...d, classes: team === null ? d.classes.filter((x) => x.class !== name) : lineOf(name) ? d.classes.map((x) => (x.class === name ? { ...x, team } : x)) : [...d.classes, { class: name, team }] });
  const offered = data.classes.filter((c) => lineOf(c.name)).map((c) => c.display || c.name);
  const teamWord = d.pick === "team" || d.pick === "forced" ? "modes.whoGets" : "modes.whoMay";


  return (
    <Sheet label={tx("modes.title")} className="sheet wide cl-mode" onClose={onClose}>
      <div className="sheet-body">
        <h2>{tx("modes.title")}</h2>
        <label className="cl-field">
          <span>{tx("modes.mode")}</span>
          <select
            value={m.id}
            aria-label={tx("modes.mode")}
            onChange={(e) => setMode(e.target.value)}
          >
            {modes.map((x) => (
              <option key={x.id} value={x.id}>
                {x.name} ({x.classes.length ? tx("modes.offers", { count: x.classes.length }) : tx("modes.offersNone")})
              </option>
            ))}
          </select>
        </label>
        {offered.length > 0 && (
        <div className="cs-fields">
          <div className="cs-field">
            <div className="cs-label">
              <span className="cs-label-name">{tx("modes.pick")}</span>
              <span className="cs-label-note">{tx(`modes.pickNote.${d.pick}`)}</span>
            </div>
            <div className="cs-ctl">
              <Segmented label={tx("modes.pick")} values={data.picks.join(" ")} labels={data.picks.map((x) => tx(`modes.pickWord.${x}`)).join("|")} current={d.pick} onPick={(v) => setD({ ...d, pick: v })} />
            </div>
          </div>
          <div className="cs-field">
            <div className="cs-label">
              <span className="cs-label-name">{tx("modes.when")}</span>
              <span className="cs-label-note">{tx(`modes.whenNote.${d.when}`)}</span>
            </div>
            <div className="cs-ctl">
              <Segmented label={tx("modes.when")} values={data.whens.join(" ")} labels={data.whens.map((x) => tx(`modes.whenWord.${x}`)).join("|")} current={d.when} onPick={(v) => setD({ ...d, when: v })} />
            </div>
          </div>
          {d.pick === "menu" && (
            <div className="cs-field">
              <div className="cs-label">
                <span className="cs-label-name">{tx("modes.change")}</span>
                <span className="cs-label-note">{tx(`modes.changeNote.${d.change}`)}</span>
              </div>
              <div className="cs-ctl">
                <Segmented label={tx("modes.change")} values={data.changes.join(" ")} labels={data.changes.map((x) => tx(`modes.changeWord.${x}`)).join("|")} current={d.change} onPick={(v) => setD({ ...d, change: v })} />
              </div>
            </div>
          )}
        </div>
        )}
        {data.classes.length === 0 ? (
          <p className="muted">{tx("modes.noClasses")}</p>
        ) : (
          <div className="ws-offers-wrap">
            <table className="ws-offers">
              <thead>
                <tr>
                  <th>{tx("modes.class")}</th>
                  <th>{tx("modes.offered")}</th>
                  <th>{tx(teamWord)}</th>
                </tr>
              </thead>
              <tbody>
                {data.classes.map((c) => {
                  const l = lineOf(c.name);
                  return (
                    <tr key={c.name}>
                      <td>
                        <strong>{c.display || c.name}</strong>
                      </td>
                      <td>
                        <input type="checkbox" aria-label={tx("modes.offerFor", { name: c.display || c.name })} checked={!!l} onChange={(e) => setLine(c.name, e.target.checked ? (c.team || "any") : null)} />
                      </td>
                      <td>
                        <select value={l?.team ?? c.team ?? "any"} disabled={!l} aria-label={tx("modes.teamFor", { name: c.display || c.name })} onChange={(e) => setLine(c.name, e.target.value)}>
                          {["any", "t", "ct"].map((t) => (
                            <option key={t} value={t}>
                              {tx(`team.${t}`)}
                            </option>
                          ))}
                        </select>
                      </td>
                    </tr>
                  );
                })}
              </tbody>
            </table>
          </div>
        )}
        <div className="row cl-mode-foot">
          <button type="button" className="btn primary" onClick={onClose}>
            {tx("done")}
          </button>
          <span className="cl-note">{tx("keptOnSave")}</span>
          {d.classes.length > 0 && (
            <button type="button" className="btn danger cl-end" onClick={() => setD({ ...d, classes: [] })}>
              {tx("modes.reset")}
            </button>
          )}
        </div>
      </div>
    </Sheet>
  );
}
