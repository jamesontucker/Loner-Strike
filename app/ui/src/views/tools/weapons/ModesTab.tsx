// Which custom weapons each mode offers, at what price, to which side, and how (bought from the
// weapons menu, given at every spawn, or not at all): <mode>.weapons.ini beside the mode's other
// files. A weapon is on only in the modes that list it: the tab shows what's on, and Add weapons… picks
// from the rest. Its changes wait for the studio's Save, like the weapons'.

import { useState } from "react";
import { PickSheet } from "../common/PickSheet";
import { Tune } from "./WeaponModes";
import type { ModeOffers, Offer } from "./weaponsApi";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

export function ModesTab({ modes, weapons, changed, onChange }: { /** as they'll be once it's saved, with the names people see */ modes: ModeOffers[]; weapons: { name: string; display: string; cost: number }[]; /** the ones with unsaved changes */ changed: string[]; onChange: (mode: string, offers: Offer[]) => void }) {
  const [mode, setMode] = useState("");
  const [adding, setAdding] = useState(false);
  const m = modes.find((x) => x.id === mode) ?? modes[0];
  if (!m) return <p className="muted">{tx("modes.none")}</p>;
  const offers = m.offers, pending = changed.includes(m.id);
  const setOffers = (o: Offer[]) => onChange(m.id, o);
  const offerOf = (name: string) => offers.find((o) => o.weapon === name);
  // what's really on
  const rows = weapons.filter((w) => offerOf(w.name) && offerOf(w.name)!.give !== "off");
  return (
    <div className="ws-modes">
      <aside className="panel cs-list" aria-label={tx("modes.list")}>
        <ul role="listbox" aria-label={tx("modes.list")}>
          {modes.map((x) => (
            <li key={x.id}>
              <button type="button" role="option" aria-selected={x.id === m.id} className={`cs-item${x.id === m.id ? " on" : ""}`} onClick={() => setMode(x.id)}>
                <span className="cs-item-name">
                  <strong>{x.name}</strong>
                  <span className="muted">{x.offers.some((o) => o.give !== "off") ? tx("modes.offers", { count: x.offers.filter((o) => o.give !== "off").length }) : tx("modes.offersNone")}</span>
                </span>
              </button>
            </li>
          ))}
        </ul>
      </aside>
      <section className="panel ws-modes-main" aria-label={m.name}>
        <h3>{m.name}</h3>
        <p className="cs-note">{!weapons.length ? tx("modes.noWeapons") : rows.length ? tx("modes.how") : tx("modes.nothing")} {pending && <em className="sk-soon">{tr("classes:where.onceSaved")}</em>}</p>
        {rows.length > 0 && (
          <div className="ws-offers-wrap">
            <table className="ws-offers">
              <tbody>
                {rows.map((w) => (
                  <tr key={w.name}>
                    <td>
                      <strong>{w.display}</strong>
                    </td>
                    <td>
                      <Tune o={offerOf(w.name)!} cost={w.cost} name={w.display} onChange={(o) => setOffers(offers.map((x) => (x.weapon === w.name ? o : x)))} />
                    </td>
                    <td>
                      <button type="button" className="btn small" aria-label={tx("modes.takeOut", { name: w.display })} title={tx("modes.takeOut", { name: w.display })} onClick={() => setOffers(offers.filter((x) => x.weapon !== w.name))}>
                        ×
                      </button>
                    </td>
                  </tr>
                ))}
              </tbody>
            </table>
          </div>
        )}
        {weapons.length > 0 && (
          <button type="button" className={`btn${rows.length ? "" : " primary"} ws-add`} onClick={() => setAdding(true)}>
            {tx("modes.add")}
          </button>
        )}
        {adding && (
          <PickSheet
            title={tx("modes.addTo", { mode: m.name })}
            items={weapons.map((w) => ({ id: w.name, name: w.display, note: `$${w.cost}` }))}
            start={rows.map((w) => w.name)}
            empty={tx("modes.noWeapons")}
            busyLabel={tx("busy.saving")}
            saveLabel={tx("modes.addOk")}
            onSave={async (picked) => {
              // (into the list being edited: Save keeps it)
              setOffers([...offers.filter((o) => picked.includes(o.weapon) && o.give !== "off"), ...picked.filter((n) => !rows.some((w) => w.name === n)).map((n) => ({ weapon: n, price: null, team: null, give: "buy" }))]);
              return true;
            }}
            onClose={() => setAdding(false)}
          />
        )}
      </section>
    </div>
  );
}
