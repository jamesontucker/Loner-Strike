// Which classes each mode has, who may pick each, how players get one (a pick menu, by team, at random
// or set by the mode), when (each spawn or once a round) and when a new pick applies:
// <mode>.classes.ini beside the mode's other files. Classes are opt-in: a mode without a list has none.
// Opened by the Modes tab, or from a class's "Where it's used"; its changes wait for the studio's Save.

import { Segmented } from "../../../ui";
import { ModesPage } from "../common/ModesPage";
import { listsOf, type Class, type ModeLists, type ModesStatus } from "./classesApi";
import type { ModeRow } from "./WhereTab";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "classes");

export function ModesTab({ modes, classes, choices, changed, start, onPick, onChange }: {
  /** as they'll be once it's saved, with the names people see */
  modes: ModeRow[];
  /** every class there is */
  classes: Class[];
  choices: Pick<ModesStatus, "picks" | "whens" | "changes">;
  /** the modes with unsaved changes */
  changed: string[];
  /** the mode to show first */
  start?: string;
  onPick: (mode: string) => void;
  onChange: (mode: string, lists: ModeLists) => void;
}) {
  const of = (id: string) => listsOf(modes.find((m) => m.id === id)!);
  const setting = (d: ModeLists, set: (n: ModeLists) => void, key: "pick" | "when" | "change", values: string[]) => (
    <div className="cs-field">
      <div className="cs-label">
        <span className="cs-label-name">{tx(`modes.${key}`)}</span>
        <span className="cs-label-note">{tx(`modes.${key}Note.${d[key]}`)}</span>
      </div>
      <div className="cs-ctl">
        <Segmented label={tx(`modes.${key}`)} values={values.join(" ")} labels={values.map((x) => tx(`modes.${key}Word.${x}`)).join("|")} current={d[key]} onPick={(v) => set({ ...d, [key]: v })} />
      </div>
    </div>
  );
  return (
    <ModesPage
      modes={modes.map((m) => ({ id: m.id, name: m.name, has: m.classes.map((x) => x.class) }))}
      things={classes.map((c) => ({ id: c.name, name: c.display || c.name }))}
      changed={changed}
      start={start}
      onPick={onPick}
      words={{ list: tx("modes.list"), none: tx("modes.none"), nothingYet: tx("modes.nothing"), noThings: tx("modes.noClasses"), empty: tx("modes.offersNone"), count: (count) => tx("modes.offers", { count }), add: tx("modes.add"), addTo: (mode) => tx("modes.addTo", { mode }), done: tx("done"), saving: tx("busy.saving"), takeOut: (name) => tx("modes.takeOut", { name }) }}
      how={(id) => tx(of(id).pick === "menu" ? "modes.how" : `where.how.${of(id).pick}`)}
      below={(id) => {
        const d = of(id);
        const set = (n: ModeLists) => onChange(id, n);
        return (
          <div className="cs-fields">
            {setting(d, set, "pick", choices.picks)}
            {setting(d, set, "when", choices.whens)}
            {d.pick === "menu" && setting(d, set, "change", choices.changes)}
          </div>
        );
      }}
      row={(id, t) => {
        const d = of(id), c = classes.find((x) => x.name === t.id)!, only = c.modes.split(/[\s,]+/).filter(Boolean);
        return (
          <span className="ps-tune">
            <select value={d.classes.find((x) => x.class === t.id)?.team ?? "any"} aria-label={tx("modes.teamFor", { name: t.name })} title={tx(d.pick === "team" || d.pick === "forced" ? "modes.whoGets" : "modes.whoMay")} onChange={(e) => onChange(id, { ...d, classes: d.classes.map((x) => (x.class === t.id ? { ...x, team: e.target.value } : x)) })}>
              {["any", "t", "ct"].map((x) => (
                <option key={x} value={x}>
                  {tx(`team.${x}`)}
                </option>
              ))}
            </select>
            {only.length > 0 && !only.includes(id) && <small className="cs-warning">{tx("where.keptOut")}</small>}
          </span>
        );
      }}
      onSet={(id, ids) => {
        const d = of(id);
        onChange(id, { ...d, classes: [...d.classes.filter((x) => ids.includes(x.class)), ...ids.filter((n) => !d.classes.some((x) => x.class === n)).map((n) => ({ class: n, team: "any" }))] });
      }}
    />
  );
}
