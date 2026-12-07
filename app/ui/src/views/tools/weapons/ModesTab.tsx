// Which custom weapons each mode offers, at what price, to which side, and how (bought from the
// weapons menu, given at every spawn, or not at all): <mode>.weapons.ini beside the mode's other
// files. A weapon is on only in the modes that list it: the tab shows what's on, and Add weapons… picks
// from the rest. Its changes wait for the studio's Save, like the weapons'.

import { ModesPage } from "../common/ModesPage";
import { Tune } from "./WeaponModes";
import type { ModeOffers, Offer } from "./weaponsApi";
import { tr, type Vars } from "../../../i18n";
const tx = (k: string, v?: Vars) => tr(k, v, "weapons");

export function ModesTab({ modes, weapons, changed, onChange }: { /** as they'll be once it's saved, with the names people see */ modes: ModeOffers[]; weapons: { name: string; display: string; cost: number }[]; /** the ones with unsaved changes */ changed: string[]; onChange: (mode: string, offers: Offer[]) => void }) {
  const offersOf = (id: string) => modes.find((m) => m.id === id)?.offers ?? [];
  // what's really on
  const has = (o: Offer[]) => o.filter((x) => x.give !== "off").map((x) => x.weapon);
  return (
    <ModesPage
      modes={modes.map((m) => ({ id: m.id, name: m.name, has: has(m.offers) }))}
      things={weapons.map((w) => ({ id: w.name, name: w.display, note: `$${w.cost}` }))}
      changed={changed}
      words={{ list: tx("modes.list"), none: tx("modes.none"), nothingYet: tx("modes.nothing"), noThings: tx("modes.noWeapons"), empty: tx("modes.offersNone"), count: (count) => tx("modes.offers", { count }), add: tx("modes.add"), addTo: (mode) => tx("modes.addTo", { mode }), done: tx("modes.addOk"), saving: tx("busy.saving"), takeOut: (name) => tx("modes.takeOut", { name }) }}
      how={(id) => tx(offersOf(id).some((o) => o.give === "buy") ? "modes.how" : "modes.howSpawn")}
      row={(id, t) => <Tune o={offersOf(id).find((o) => o.weapon === t.id)!} cost={weapons.find((w) => w.name === t.id)!.cost} name={t.name} onChange={(o) => onChange(id, offersOf(id).map((x) => (x.weapon === t.id ? o : x)))} />}
      onSet={(id, ids) => {
        const now = offersOf(id), was = has(now);
        onChange(id, [...now.filter((o) => ids.includes(o.weapon) && o.give !== "off"), ...ids.filter((n) => !was.includes(n)).map((n) => ({ weapon: n, price: null, team: null, give: "buy" }))]);
      }}
    />
  );
}
