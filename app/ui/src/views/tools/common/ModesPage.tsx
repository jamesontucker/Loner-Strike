// A studio's Modes tab: the game's modes on the left, and what the one picked has in it, with the row's
// own settings. Nothing is in a mode until it's added there (Add…). Weapon Studio and Class Studio use it;
// their changes wait for the studio's Save.

import { useState, type ReactNode } from "react";
import { PickSheet } from "./PickSheet";
import { tr } from "../../../i18n";

export type Thing = { id: string; name: string; /** beside its name in Add… */ note?: string };

export function ModesPage({ modes, things, changed, start, words, how, below, row, onPick, onSet }: {
  /** as they'll be once it's saved, with the names people see; `has`: what's in each, by id */
  modes: { id: string; name: string; has: string[] }[];
  /** everything there is to add */
  things: Thing[];
  /** the modes with unsaved changes */
  changed: string[];
  /** the mode on show (none: the first) */
  start?: string;
  words: { list: string; none: string; nothingYet: string; noThings: string; empty: string; count: (n: number) => string; add: string; addTo: (mode: string) => string; done: string; saving: string; takeOut: (name: string) => string };
  /** how players get what's in it */
  how: (mode: string) => string;
  /** the mode's own settings, under its list */
  below?: (mode: string) => ReactNode;
  row: (mode: string, t: Thing) => ReactNode;
  onPick?: (mode: string) => void;
  /** exactly these are in it now */
  onSet: (mode: string, ids: string[]) => void;
}) {
  const [mode, setMode] = useState(start ?? "");
  const [adding, setAdding] = useState(false);
  const m = modes.find((x) => x.id === mode) ?? modes[0];
  if (!m) return <p className="muted">{words.none}</p>;
  // (what there really is: a list can name one that's gone)
  const inIt = (x: { has: string[] }) => things.filter((t) => x.has.includes(t.id));
  const rows = inIt(m);
  return (
    <div className="ws-modes" data-testid="studio-modes">
      <aside className="panel cs-list" aria-label={words.list}>
        <ul role="listbox" aria-label={words.list}>
          {modes.map((x) => (
            <li key={x.id}>
              <button type="button" role="option" aria-selected={x.id === m.id} className={`cs-item${x.id === m.id ? " on" : ""}`} onClick={() => (setMode(x.id), onPick?.(x.id))}>
                <span className="cs-item-name">
                  <strong>{x.name}</strong>
                  <span className="muted">{inIt(x).length ? words.count(inIt(x).length) : words.empty}</span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <section className="panel ws-modes-main" aria-label={m.name}>
        <h3>{m.name}</h3>
        <p className="cs-note">
          {!things.length ? words.noThings : rows.length ? how(m.id) : words.nothingYet} {changed.includes(m.id) && <em className="sk-soon">{tr("classes:where.onceSaved")}</em>}
        </p>
        {rows.length > 0 && (
          <div className="ws-offers-wrap">
            <table className="ws-offers">
              <tbody>
                {rows.map((t) => (
                  <tr key={t.id}>
                    <td>
                      <strong>{t.name}</strong>
                    </td>
                    <td>{row(m.id, t)}</td>
                    <td>
                      <button type="button" className="btn small" aria-label={words.takeOut(t.name)} title={words.takeOut(t.name)} onClick={() => onSet(m.id, rows.filter((x) => x.id !== t.id).map((x) => x.id))}>
                        ×
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        {things.length > 0 && (
          <button type="button" className={`btn${rows.length ? "" : " primary"} ws-add`} onClick={() => setAdding(true)}>
            {words.add}
          </button>
        )}
        {rows.length > 0 && below?.(m.id)}
        {adding && (
          <PickSheet
            title={words.addTo(m.name)}
            items={things}
            start={rows.map((t) => t.id)}
            empty={words.noThings}
            busyLabel={words.saving}
            saveLabel={words.done}
            // (into the list being edited: Save keeps it)
            onSave={async (ids) => (onSet(m.id, ids), true)}
            onClose={() => setAdding(false)}
          />
        )}
      </section>
    </div>
  );
}
